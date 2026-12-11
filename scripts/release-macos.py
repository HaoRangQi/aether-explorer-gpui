#!/usr/bin/env python3
"""公证已有 Developer ID 候选，并从最终归档生成本地 Sparkle 发布目录。"""

import argparse
import base64
import binascii
from datetime import datetime, timezone
import json
from pathlib import Path
import plistlib
import re
import subprocess
import sys
import tempfile
from urllib.parse import quote, urlsplit
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
TOOLS = ROOT / "vendor/Sparkle/bin"
SPARKLE = "http://www.andymatuschak.org/xml-namespaces/sparkle"
BUNDLE_ID = "com.aether.explorer.gpui"


class ReleaseError(ValueError):
    pass


def run_tool(command):
    result = subprocess.run([str(value) for value in command], text=True,
                            capture_output=True, check=False)
    if result.returncode:
        # 凭据始终由官方工具读取；错误不回显参数或潜在认证输出。
        raise ReleaseError(f"{Path(command[0]).name} failed (exit {result.returncode})")
    return result.stdout or result.stderr


def https_url(raw):
    url = urlsplit(raw)
    host = (url.hostname or "").lower()
    examples = ("example.com", "example.net", "example.org")
    if (url.scheme != "https" or not host or url.username is not None
            or url.password is not None or url.fragment or any(c.isspace() for c in raw)
            or host in ("localhost", "127.0.0.1", "::1") or host.endswith(".invalid")
            or any(host == name or host.endswith("." + name) for name in examples)
            or url.path.rstrip("/").endswith("/latest.json")):
        raise ReleaseError("Use a real independent HTTPS URL without credentials or fragments")
    return raw


def inspect_app(app, run=run_tool, check_update_policy=True):
    app = Path(app)
    with (app / "Contents/Info.plist").open("rb") as stream:
        info = plistlib.load(stream)
    build = str(info.get("CFBundleVersion", ""))
    version = info.get("CFBundleShortVersionString", "")
    if (info.get("CFBundleIdentifier") != BUNDLE_ID
            or not re.fullmatch(r"[1-9][0-9]*", build)
            or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.-]+)?", version)):
        raise ReleaseError("Candidate must have the Aether bundle ID, version and positive build")
    run(["codesign", "--verify", "--deep", "--strict", app])
    signing = run(["codesign", "--display", "--verbose=4", "--requirements", "-", app])
    fields = dict(line.split("=", 1) for line in signing.splitlines() if "=" in line)
    authority = [line for line in signing.splitlines()
                 if line.startswith("Authority=Developer ID Application:")]
    requirement = next((line.split("designated => ", 1)[1] for line in signing.splitlines()
                        if line.startswith("designated => ")), "")
    team = fields.get("TeamIdentifier", "")
    if (not authority or not re.fullmatch(r"[A-Z0-9]{10}", team)
            or "(runtime)" not in signing or not fields.get("Timestamp") or not requirement):
        raise ReleaseError("A timestamped Developer ID Application signature with hardened runtime is required")
    feed, key = info.get("SUFeedURL", ""), info.get("SUPublicEDKey", "")
    if check_update_policy:
        https_url(feed)
        try:
            decoded_key = base64.b64decode(key, validate=True)
        except (ValueError, binascii.Error) as error:
            raise ReleaseError("Sparkle public key must encode exactly 32 bytes") from error
        if len(decoded_key) != 32:
            raise ReleaseError("Sparkle public key must encode exactly 32 bytes")
        if (info.get("SUAutomaticallyUpdate") is not False
                or info.get("SURequireSignedFeed") is not True
                or info.get("SUVerifyUpdateBeforeExtraction") is not True):
            raise ReleaseError("Require signed feed, verification before extraction and user-approved installation")
    return {"bundleId": BUNDLE_ID, "version": version, "build": build,
            "minimumSystemVersion": info.get("LSMinimumSystemVersion", ""),
            "feedUrl": feed, "publicKey": key, "teamId": team,
            "designatedRequirement": requirement}


def check_previous(previous_app, candidate, run):
    if previous_app is None:
        return None
    previous = inspect_app(previous_app, run, check_update_policy=False)
    for field in ("bundleId", "teamId", "designatedRequirement", "publicKey"):
        if previous[field] != candidate[field]:
            raise ReleaseError(f"Previous and candidate {field} differ; review identity continuity first")
    if int(candidate["build"]) <= int(previous["build"]):
        raise ReleaseError("Candidate build must be greater than the previous build")
    return previous["build"]


def verify_feed(feed, archive, candidate, prefix, account, run):
    items = ET.parse(feed).findall("./channel/item")
    if len(items) != 1:
        raise ReleaseError("Expected exactly one candidate in the generated appcast")
    item = items[0]
    for tag, field in (("version", "build"), ("shortVersionString", "version")):
        if item.findtext(f"{{{SPARKLE}}}{tag}") != candidate[field]:
            raise ReleaseError(f"Appcast {tag} does not match the candidate")
    minimum = item.findtext(f"{{{SPARKLE}}}minimumSystemVersion", "")
    def os_version(value):
        return tuple((value.split(".") + ["0", "0"])[:3])
    if not minimum or os_version(minimum) != os_version(candidate["minimumSystemVersion"]):
        raise ReleaseError("Appcast minimum system version does not match the candidate")
    enclosure = item.find("enclosure")
    if (enclosure is None
            or enclosure.get("url") != prefix + quote(archive.name)
            or enclosure.get("length") != str(archive.stat().st_size)):
        raise ReleaseError("Appcast enclosure URL or length does not match the final archive")
    signature = enclosure.get(f"{{{SPARKLE}}}edSignature")
    if not signature:
        raise ReleaseError("Appcast archive signature is missing")
    run([TOOLS / "sign_update", "--account", account, "--verify", archive, signature])
    run([TOOLS / "sign_update", "--account", account, "--verify", feed])


def notarize(app, submission, profile, run):
    run(["ditto", "-c", "-k", "--sequesterRsrc", "--keepParent", app, submission])
    notary = json.loads(run(["xcrun", "notarytool", "submit", submission,
                            "--keychain-profile", profile, "--wait",
                            "--timeout", "30m", "--output-format", "json"]))
    if not notary.get("id") or notary.get("status") != "Accepted":
        raise ReleaseError("Apple notarization was not Accepted; no release was produced")
    run(["xcrun", "stapler", "staple", app])
    run(["xcrun", "stapler", "validate", app])
    run(["codesign", "--verify", "--deep", "--strict", app])
    run(["spctl", "--assess", "--type", "execute", app])
    submission.unlink()
    return notary["id"]


def package(args, run=run_tool):
    app, output = args.app.resolve(), args.output.absolute()
    if output.exists() or output.is_symlink():
        raise ReleaseError("Output already exists; choose a new release directory")
    if output.resolve().is_relative_to(app):
        raise ReleaseError("Release output cannot be inside the signed application")
    prefix = https_url(args.download_url_prefix).rstrip("/") + "/"
    if urlsplit(prefix).query:
        raise ReleaseError("Download URL prefix must not contain a query")
    if not args.notary_profile.strip() or not args.sparkle_account.strip():
        raise ReleaseError("Provide the notarytool profile and independent Sparkle Keychain account")
    candidate = inspect_app(app, run)
    previous_build = check_previous(args.previous_app, candidate, run)
    key = run([TOOLS / "generate_keys", "--account", args.sparkle_account, "-p"]).strip()
    if key != candidate["publicKey"]:
        raise ReleaseError("Sparkle Keychain public key does not match the signed candidate public key")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".aether-release-", dir=output.parent) as temporary:
        stage = Path(temporary)
        staged_app = stage / "Aether Explorer GPUI.app"
        run(["ditto", app, staged_app])
        run(["codesign", "--verify", "--deep", "--strict", staged_app])
        submission = stage / "notary-submission.zip"
        request_id = notarize(staged_app, submission, args.notary_profile, run)
        # 最终 ZIP 在票据装订后生成，后续签名与 feed 只消费这一份归档。
        archive = stage / f"Aether-Explorer-GPUI-{candidate['version']}-build{candidate['build']}.zip"
        run(["ditto", "-c", "-k", "--sequesterRsrc", "--keepParent", staged_app, archive])
        run([TOOLS / "generate_appcast", "--account", args.sparkle_account,
             "--download-url-prefix", prefix, "--maximum-deltas", "0", stage])
        verify_feed(stage / "appcast.xml", archive, candidate, prefix, args.sparkle_account, run)
        receipt = {"schemaVersion": 1, "status": "local-notarized-release-prepared",
                   "createdAt": datetime.now(timezone.utc).isoformat(), **candidate,
                   "previousBuild": previous_build, "notarizationRequestId": request_id,
                   "archive": archive.name, "archiveBytes": archive.stat().st_size,
                   "downloadUrl": prefix + quote(archive.name),
                   "checks": ["codesign-deep-strict", "notarization-Accepted", "stapler-validate",
                              "Gatekeeper", "archive-signature", "feed-signature", "feed-metadata"],
                   "manualAcceptance": {"tccContinuity": "pending", "upgradeNtoNPlus1": "pending"},
                   "published": False}
        (stage / "release.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
        if output.exists() or output.is_symlink():
            raise ReleaseError("Output already exists; no existing release was replaced")
        stage.rename(output)
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    check = commands.add_parser("check", help="Read-only signed candidate and identity check")
    prepare = commands.add_parser("package", help="Notarize and prepare local artifacts; never upload feed")
    for command in (check, prepare):
        command.add_argument("--app", type=Path, required=True)
        command.add_argument("--previous-app", type=Path)
    prepare.add_argument("--output", type=Path, required=True)
    prepare.add_argument("--notary-profile", required=True)
    prepare.add_argument("--download-url-prefix", required=True)
    prepare.add_argument("--sparkle-account", default=BUNDLE_ID)
    args = parser.parse_args()
    try:
        if args.command == "package":
            result = package(args)
        else:
            result = inspect_app(args.app)
            result["previousBuild"] = check_previous(args.previous_app, result, run_tool)
        print(json.dumps(result, indent=2))
        return 0
    except (OSError, ValueError, ET.ParseError) as error:
        print(f"Release blocked: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
