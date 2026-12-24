"""Ad-hoc community release packaging for Aether Explorer.

This is deliberately separate from release-macos.py: this path requires an
ad-hoc signed app and never invokes Apple notarization. Sparkle's Ed25519
signature protects updates; it does not make the app trusted by Gatekeeper.
"""

import argparse
import base64
import binascii
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile
from urllib.parse import quote, urlsplit
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
TOOLS = ROOT / "vendor/Sparkle/bin"
CONFIG = ROOT / "packaging/macos/community-release.json"
SPARKLE = "http://www.andymatuschak.org/xml-namespaces/sparkle"
BUNDLE_ID = "com.aether.explorer.gpui"


class ReleaseError(ValueError):
    pass


def run_tool(command):
    result = subprocess.run([str(value) for value in command], text=True,
                            capture_output=True, check=False)
    if result.returncode:
        raise ReleaseError(f"{Path(command[0]).name} failed (exit {result.returncode})")
    return (result.stdout or "") + (result.stderr or "")


def https_url(raw, label):
    url = urlsplit(raw)
    host = (url.hostname or "").lower()
    examples = ("example.com", "example.net", "example.org")
    if (url.scheme != "https" or not host or url.username is not None
            or url.password is not None or url.fragment
            or any(c.isspace() for c in raw)
            or host in ("localhost", "127.0.0.1", "::1")
            or host.endswith(".invalid")
            or any(host == name or host.endswith("." + name) for name in examples)
            or url.path.rstrip("/").endswith("/latest.json")):
        raise ReleaseError(f"{label} must be a public HTTPS URL without credentials or fragments")
    return raw


def load_config(path=CONFIG):
    path = Path(path)
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ReleaseError(f"Could not read community release config: {error}") from error
    if document.get("schemaVersion") != 1:
        raise ReleaseError("community-release.json schemaVersion must be 1")
    required = ("bundleId", "repository", "feedUrl", "sparkleAccount",
                "publicKey", "downloadPrefix", "assetBaseName", "stableZip", "stableDmg")
    missing = [key for key in required if not isinstance(document.get(key), str)
               or not document[key].strip()]
    if missing:
        raise ReleaseError(f"community release config is missing: {', '.join(missing)}")
    if document["bundleId"] != BUNDLE_ID:
        raise ReleaseError(f"community release config must use bundle id {BUNDLE_ID}")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", document["repository"]):
        raise ReleaseError("repository must be owner/name")
    https_url(document["feedUrl"], "feedUrl")
    https_url(document["downloadPrefix"].rstrip("/") + "/", "downloadPrefix")
    if document["downloadPrefix"].rstrip("/").endswith("/latest/download"):
        raise ReleaseError("downloadPrefix must point to immutable version assets, not latest")
    try:
        key = base64.b64decode(document["publicKey"], validate=True)
    except (ValueError, binascii.Error) as error:
        raise ReleaseError("Sparkle public key must encode exactly 32 bytes") from error
    if len(key) != 32:
        raise ReleaseError("Sparkle public key must encode exactly 32 bytes")
    if not re.fullmatch(r"[A-Za-z0-9._-]+", document["assetBaseName"]):
        raise ReleaseError("assetBaseName contains unsafe characters")
    if not document["stableZip"].endswith(".zip") or not document["stableDmg"].endswith(".dmg"):
        raise ReleaseError("stable aliases must end in .zip and .dmg")
    return document


def read_app_info(app, config):
    app = Path(app)
    try:
        with (app / "Contents/Info.plist").open("rb") as stream:
            info = plistlib.load(stream)
    except OSError as error:
        raise ReleaseError(f"Could not read app Info.plist: {error}") from error
    version = str(info.get("CFBundleShortVersionString", ""))
    build = str(info.get("CFBundleVersion", ""))
    if (info.get("CFBundleIdentifier") != config["bundleId"]
            or not re.fullmatch(r"[1-9][0-9]*", build)
            or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.-]+)?", version)):
        raise ReleaseError("Community app must have the configured bundle id, semver and positive build")
    return info, version, build


def inspect_community_app(app, config, run=run_tool):
    app = Path(app)
    info, version, build = read_app_info(app, config)
    run(["codesign", "--verify", "--deep", "--strict", app])
    signing = run(["codesign", "--display", "--verbose=4", "--requirements", "-", app])
    if "Signature=adhoc" not in signing:
        raise ReleaseError("Community releases require an ad-hoc signature; use release-macos.py for Developer ID")
    if info.get("SUFeedURL") != config["feedUrl"]:
        raise ReleaseError("App SUFeedURL does not match community-release.json")
    if info.get("SUPublicEDKey") != config["publicKey"]:
        raise ReleaseError("App SUPublicEDKey does not match community-release.json")
    if (info.get("SUAutomaticallyUpdate") is not False
            or info.get("SURequireSignedFeed") is not True
            or info.get("SUVerifyUpdateBeforeExtraction") is not True):
        raise ReleaseError("Community app must require signed feeds and verification before extraction")
    return {
        "app": str(app),
        "bundleId": config["bundleId"],
        "version": version,
        "build": build,
        "minimumSystemVersion": info.get("LSMinimumSystemVersion", ""),
        "feedUrl": info.get("SUFeedURL", ""),
        "publicKey": info.get("SUPublicEDKey", ""),
        "signature": "adhoc",
    }


def check_key(config, run=run_tool):
    if not (TOOLS / "generate_keys").is_file():
        raise ReleaseError("Sparkle generate_keys tool is missing")
    actual = run([TOOLS / "generate_keys", "--account", config["sparkleAccount"], "-p"]).strip()
    if actual != config["publicKey"]:
        raise ReleaseError("Keychain Sparkle public key does not match community-release.json")


def archive_names(config, version, build):
    base = f"{config['assetBaseName']}-{version}-build{build}"
    return base + ".zip", base + ".dmg"


def download_url(config, version, asset):
    return f"{config['downloadPrefix'].rstrip('/')}/v{version}/{quote(asset)}"


def sha256(path):
    digest = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def write_sha(path):
    path = Path(path)
    path.with_name(path.name + ".sha256").write_text(
        f"{sha256(path)}  {path.name}\n", encoding="utf-8"
    )


def make_zip(app, archive, run=run_tool):
    run([
        "ditto", "-c", "-k", "--keepParent", "--noextattr", "--norsrc",
        str(app), str(archive),
    ])


def make_dmg(app, dmg, run=run_tool):
    stage = Path(tempfile.mkdtemp(prefix="aether-community-dmg."))
    try:
        shutil.copytree(app, stage / "Aether Explorer GPUI.app", symlinks=True)
        (stage / "Applications").symlink_to("/Applications")
        run([
            "hdiutil", "create", "-volname", "Aether Explorer GPUI",
            "-srcfolder", str(stage), "-ov", "-format", "UDZO", str(dmg),
        ])
    finally:
        shutil.rmtree(stage, ignore_errors=True)


def verify_feed(feed, archive, candidate, config, run=run_tool):
    items = ET.parse(feed).findall("./channel/item")
    if len(items) != 1:
        raise ReleaseError("Expected exactly one candidate in the generated appcast")
    item = items[0]
    if item.findtext(f"{{{SPARKLE}}}version") != candidate["build"]:
        raise ReleaseError("Appcast build does not match the candidate")
    if item.findtext(f"{{{SPARKLE}}}shortVersionString") != candidate["version"]:
        raise ReleaseError("Appcast version does not match the candidate")
    minimum = item.findtext(f"{{{SPARKLE}}}minimumSystemVersion", "")
    if not minimum or tuple((minimum.split(".") + ["0", "0"])[:3]) != tuple(
            (candidate["minimumSystemVersion"].split(".") + ["0", "0"])[:3]):
        raise ReleaseError("Appcast minimum system version does not match the candidate")
    enclosure = item.find("enclosure")
    expected = download_url(config, candidate["version"], Path(archive).name)
    if (enclosure is None or enclosure.get("url") != expected
            or enclosure.get("length") != str(Path(archive).stat().st_size)):
        raise ReleaseError("Appcast enclosure URL or length does not match the final archive")
    signature = enclosure.get(f"{{{SPARKLE}}}edSignature")
    if not signature:
        raise ReleaseError("Appcast archive signature is missing")
    run([TOOLS / "sign_update", "--account", config["sparkleAccount"],
         "--verify", archive, signature])
    run([TOOLS / "sign_update", "--account", config["sparkleAccount"],
         "--verify", feed])


def generate_feed(stage, archive, candidate, config, run=run_tool):
    prefix = f"{config['downloadPrefix'].rstrip('/')}/v{candidate['version']}/"
    run([TOOLS / "generate_appcast", "--account", config["sparkleAccount"],
         "--download-url-prefix", prefix, "--maximum-deltas", "0",
         "--maximum-versions", "1", stage])
    feed = Path(stage) / "appcast.xml"
    if not feed.is_file():
        raise ReleaseError("Sparkle did not generate appcast.xml")
    verify_feed(feed, archive, candidate, config, run)
    return feed


def stage_app(app, stage):
    staged = Path(stage) / "Aether Explorer GPUI.app"
    shutil.copytree(app, staged, symlinks=True)
    return staged


def package(app, output, config_path=CONFIG, previous_app=None, run=run_tool):
    config = load_config(config_path)
    app = Path(app).resolve()
    output = Path(output).absolute()
    if output.exists() or output.is_symlink():
        raise ReleaseError("Output already exists; choose a new release directory")
    if output.resolve().is_relative_to(app):
        raise ReleaseError("Release output cannot be inside the application")
    candidate = inspect_community_app(app, config, run)
    check_key(config, run)
    previous = None
    if previous_app is not None:
        previous = inspect_community_app(Path(previous_app), config, run)
        if previous["bundleId"] != candidate["bundleId"] or previous["publicKey"] != candidate["publicKey"]:
            raise ReleaseError("Previous and candidate update identity differ")
        if int(candidate["build"]) <= int(previous["build"]):
            raise ReleaseError("Candidate build must be greater than the previous community build")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".aether-community-", dir=output.parent) as temporary:
        stage = Path(temporary)
        staged = stage_app(app, stage)
        candidate = inspect_community_app(staged, config, run)
        archive_name, dmg_name = archive_names(config, candidate["version"], candidate["build"])
        archive, dmg = stage / archive_name, stage / dmg_name
        make_zip(staged, archive, run)
        feed = generate_feed(stage, archive, candidate, config, run)
        make_dmg(staged, dmg, run)
        write_sha(archive)
        write_sha(dmg)
        shutil.copy2(archive, stage / config["stableZip"])
        shutil.copy2(dmg, stage / config["stableDmg"])
        write_sha(stage / config["stableZip"])
        write_sha(stage / config["stableDmg"])
        candidate["app"] = str(output / "Aether Explorer GPUI.app")
        receipt = {
            "schemaVersion": 1,
            "status": "local-ad-hoc-community-release-prepared",
            "createdAt": datetime.now(timezone.utc).isoformat(),
            **candidate,
            "previousBuild": previous["build"] if previous else None,
            "archive": archive.name,
            "archiveBytes": archive.stat().st_size,
            "dmg": dmg.name,
            "dmgBytes": dmg.stat().st_size,
            "downloadUrl": download_url(config, candidate["version"], archive.name),
            "checks": ["codesign-deep-strict", "ad-hoc-signature", "sha256",
                       "archive-signature", "feed-signature", "feed-metadata"],
            "notarized": False,
            "gatekeeper": "not-applicable",
            "published": False,
        }
        (stage / "release.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
        if output.exists() or output.is_symlink():
            raise ReleaseError("Output already exists; no existing release was replaced")
        stage.rename(output)
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    config_cmd = commands.add_parser("config", help="Read one validated public config field")
    config_cmd.add_argument("--config", type=Path, default=CONFIG)
    config_cmd.add_argument("--field", required=True)
    check_cmd = commands.add_parser("check", help="Read-only ad-hoc community candidate check")
    check_cmd.add_argument("--app", type=Path, required=True)
    check_cmd.add_argument("--config", type=Path, default=CONFIG)
    package_cmd = commands.add_parser("package", help="Create local ad-hoc community release assets")
    package_cmd.add_argument("--app", type=Path, required=True)
    package_cmd.add_argument("--output", type=Path, required=True)
    package_cmd.add_argument("--config", type=Path, default=CONFIG)
    package_cmd.add_argument("--previous-app", type=Path)
    args = parser.parse_args()
    try:
        if args.command == "config":
            config = load_config(args.config)
            if args.field not in config:
                raise ReleaseError(f"Unknown config field: {args.field}")
            print(config[args.field])
        elif args.command == "check":
            config = load_config(args.config)
            print(json.dumps(inspect_community_app(args.app, config), indent=2))
        else:
            print(json.dumps(package(args.app, args.output, args.config,
                                     args.previous_app), indent=2))
        return 0
    except (OSError, ReleaseError, subprocess.CalledProcessError, ET.ParseError) as error:
        print(f"Release blocked: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
