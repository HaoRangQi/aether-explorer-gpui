"""正式发布入口回归；Apple／Keychain／Sparkle 调用使用隔离夹具。"""

import argparse
import base64
import importlib.util
import json
import os
from pathlib import Path
import plistlib
import secrets
import shutil
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
import zipfile

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/release-macos.py"
PUBLIC_KEY = base64.b64encode(b"synthetic-public-key".ljust(32, b"0")).decode()
SPARKLE = "http://www.andymatuschak.org/xml-namespaces/sparkle"


class MacOSRelease(unittest.TestCase):
    def setUp(self):
        self.assertTrue(SCRIPT.is_file(), "Missing executable notarization and appcast release entry")
        spec = importlib.util.spec_from_file_location("release_macos", SCRIPT)
        self.release = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.release)
        self.temp = tempfile.TemporaryDirectory(prefix="aether release regression ")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.app = self.root / "Aether Explorer GPUI.app"
        self.info = {
            "CFBundleIdentifier": "com.aether.explorer.gpui",
            "CFBundleExecutable": "aether-gpui",
            "CFBundleShortVersionString": "0.1.0",
            "CFBundleVersion": "56",
            "LSMinimumSystemVersion": "12.0",
            "SUFeedURL": "https://updates.aether.test/candidate/appcast.xml",
            "SUPublicEDKey": PUBLIC_KEY,
            "SUEnableAutomaticChecks": False,
            "SUAutomaticallyUpdate": False,
            "SURequireSignedFeed": True,
            "SUVerifyUpdateBeforeExtraction": True,
        }
        (self.app / "Contents/MacOS").mkdir(parents=True)
        (self.app / "Contents/MacOS/aether-gpui").write_bytes(b"synthetic executable")
        self.save_info()
        self.calls = []
        self.notary_status = "Accepted"
        self.key = PUBLIC_KEY
        self.signature = "Developer ID Application: Synthetic (TESTTEAM01)"
        self.team = "TESTTEAM01"
        self.other_team = self.team
        self.feed_change = None
        self.fail_verification = False
        self.failed_tool = None
        self.args = argparse.Namespace(
            app=self.app, previous_app=None, output=self.root / "release",
            notary_profile="synthetic-notary", sparkle_account="synthetic-updates",
            download_url_prefix="https://downloads.aether.test/releases/",
        )

    def save_info(self):
        with (self.app / "Contents/Info.plist").open("wb") as stream:
            plistlib.dump(self.info, stream)

    def tool(self, command):
        command = [str(item) for item in command]
        self.calls.append(command)
        name = Path(command[0]).name
        if self.failed_tool == (name, tuple(command[1:3])):
            raise self.release.ReleaseError("synthetic tool failure")
        if name == "codesign" and "--display" in command:
            team = self.other_team if "previous.app" in command[-1] else self.team
            return (f"Authority={self.signature}\nTeamIdentifier={team}\n"
                    "CodeDirectory flags=0x10000(runtime)\nTimestamp=synthetic\n"
                    f"designated => identifier com.aether.explorer.gpui and team {team}\n")
        if name == "generate_keys":
            self.assertEqual(command[-1], "-p", "must only look up the public key")
            return self.key + "\n"
        if name == "ditto" and "--keepParent" in command:
            source, archive = Path(command[-2]), Path(command[-1])
            with zipfile.ZipFile(archive, "w") as output:
                for item in source.rglob("*"):
                    if item.is_file():
                        output.write(item, item.relative_to(source.parent))
        elif name == "ditto":
            import shutil
            shutil.copytree(command[-2], command[-1], symlinks=True)
        elif name == "xcrun" and command[1:3] == ["notarytool", "submit"]:
            return json.dumps({"id": "synthetic-request", "status": self.notary_status})
        elif name == "xcrun" and command[1:3] == ["stapler", "staple"]:
            (Path(command[-1]) / "Contents/stapled-ticket").write_bytes(b"synthetic ticket")
        elif name == "generate_appcast":
            directory = Path(command[-1])
            archive = next(directory.glob("*.zip"))
            rss = ET.Element("rss")
            item = ET.SubElement(ET.SubElement(rss, "channel"), "item")
            for key, value in [("version", self.info["CFBundleVersion"]),
                               ("shortVersionString", self.info["CFBundleShortVersionString"]),
                               ("minimumSystemVersion", self.info["LSMinimumSystemVersion"])]:
                ET.SubElement(item, f"{{{SPARKLE}}}{key}").text = value
            ET.SubElement(item, "enclosure", {
                "url": self.args.download_url_prefix + archive.name,
                "length": str(archive.stat().st_size),
                f"{{{SPARKLE}}}edSignature": "synthetic signature",
            })
            if self.feed_change:
                self.feed_change(item)
            ET.ElementTree(rss).write(directory / "appcast.xml", encoding="utf-8")
        elif name == "sign_update" and self.fail_verification:
            raise self.release.ReleaseError("synthetic signature rejected")
        return ""

    def test_ad_hoc_candidate_is_rejected(self):
        self.signature = "adhoc"
        with self.assertRaisesRegex(self.release.ReleaseError, "Developer ID"):
            self.release.inspect_app(self.app, self.tool)

    def test_unsigned_feed_and_automatic_install_are_rejected(self):
        for key, value in [("SURequireSignedFeed", False), ("SUAutomaticallyUpdate", True),
                           ("SUVerifyUpdateBeforeExtraction", False)]:
            with self.subTest(key=key):
                original = self.info[key]
                self.info[key] = value
                self.save_info()
                with self.assertRaises(self.release.ReleaseError):
                    self.release.inspect_app(self.app, self.tool)
                self.info[key] = original

    def test_real_https_configuration_and_exact_public_key_are_required(self):
        for url in ["http://updates.aether.test/feed.xml", "https://example.com/feed.xml",
                    "https://name:password@updates.aether.test/feed.xml",
                    "https://updates.aether.test/latest.json", "https://updates.aether.test/feed.xml#other"]:
            with self.subTest(url=url), self.assertRaises(self.release.ReleaseError):
                self.release.https_url(url)
        self.info["SUPublicEDKey"] = "a" * 44
        self.save_info()
        with self.assertRaises(self.release.ReleaseError):
            self.release.inspect_app(self.app, self.tool)

    def test_key_mismatch_fails_before_notarization_or_output(self):
        self.key = base64.b64encode(b"different".ljust(32, b"0")).decode()
        with self.assertRaisesRegex(self.release.ReleaseError, "public key"):
            self.release.package(self.args, self.tool)
        self.assertFalse(self.args.output.exists())
        self.assertFalse(any("notarytool" in command for command in self.calls))

    def test_existing_output_is_preserved(self):
        self.args.output.mkdir()
        sentinel = self.args.output / "keep.txt"
        sentinel.write_text("previous release")
        with self.assertRaisesRegex(self.release.ReleaseError, "exists"):
            self.release.package(self.args, self.tool)
        self.assertEqual(sentinel.read_text(), "previous release")
        self.assertEqual(self.calls, [])

    def test_output_cannot_be_inside_candidate_app(self):
        self.args.output = self.app / "Contents/release"
        with self.assertRaises(self.release.ReleaseError):
            self.release.package(self.args, self.tool)
        self.assertFalse(self.args.output.exists())

    def test_failed_notarization_leaves_source_and_output_untouched(self):
        self.notary_status = "Invalid"
        with self.assertRaisesRegex(self.release.ReleaseError, "notarization"):
            self.release.package(self.args, self.tool)
        self.assertFalse(self.args.output.exists())
        self.assertFalse((self.app / "Contents/stapled-ticket").exists())
        self.assertFalse(any(Path(command[0]).name == "generate_appcast" for command in self.calls))
        self.assertFalse(list(self.root.glob(".aether-release-*")))

    def test_final_archive_contains_ticket_and_is_the_signed_feed_input(self):
        receipt = self.release.package(self.args, self.tool)
        archive = next(self.args.output.glob("*.zip"))
        with zipfile.ZipFile(archive) as source:
            self.assertIn("Aether Explorer GPUI.app/Contents/stapled-ticket", source.namelist())
        self.assertFalse((self.app / "Contents/stapled-ticket").exists())
        self.assertEqual(receipt["notarizationRequestId"], "synthetic-request")
        self.assertEqual(receipt["manualAcceptance"]["tccContinuity"], "pending")
        self.assertEqual(receipt["manualAcceptance"]["upgradeNtoNPlus1"], "pending")
        self.assertEqual(receipt["build"], "56")
        verify_calls = [command for command in self.calls if Path(command[0]).name == "sign_update"]
        self.assertEqual(len(verify_calls), 2)
        self.assertTrue(all("--verify" in command for command in verify_calls))
        self.assertTrue(all("synthetic-updates" in command for command in verify_calls))
        self.assertTrue((self.args.output / "release.json").is_file())
        self.assertFalse((self.args.output / "notary-submission.zip").exists())

    def test_bad_feed_metadata_is_rejected_without_releasing(self):
        changes = [lambda item: item.find("enclosure").set("length", "1"),
                   lambda item: item.find("enclosure").set("url", "https://wrong.aether.test/update.zip"),
                   lambda item: setattr(item.find(f"{{{SPARKLE}}}version"), "text", "55"),
                   lambda item: setattr(item.find(f"{{{SPARKLE}}}minimumSystemVersion"), "text", "15.0")]
        for change in changes:
            with self.subTest(change=change):
                self.feed_change = change
                with self.assertRaises(self.release.ReleaseError):
                    self.release.package(self.args, self.tool)
                self.assertFalse(self.args.output.exists())

    def test_signature_rejection_does_not_leave_a_release(self):
        self.fail_verification = True
        with self.assertRaisesRegex(self.release.ReleaseError, "signature"):
            self.release.package(self.args, self.tool)
        self.assertFalse(self.args.output.exists())

    def test_stapler_gatekeeper_and_generator_failures_do_not_release(self):
        for failure in [("xcrun", ("stapler", "validate")),
                        ("spctl", ("--assess", "--type")),
                        ("generate_appcast", ("--account", "synthetic-updates"))]:
            with self.subTest(failure=failure):
                self.failed_tool = failure
                with self.assertRaisesRegex(self.release.ReleaseError, "tool failure"):
                    self.release.package(self.args, self.tool)
                self.assertFalse(self.args.output.exists())
                self.assertFalse((self.app / "Contents/stapled-ticket").exists())

    def test_external_failure_does_not_echo_sensitive_tool_output(self):
        with self.assertRaisesRegex(self.release.ReleaseError, "exit 7") as failure:
            self.release.run_tool([sys.executable, "-c", "import sys; print('synthetic-sensitive-output'); sys.exit(7)"])
        self.assertNotIn("synthetic-sensitive-output", str(failure.exception))
        # JSON 输出存在时忽略成功工具的 stderr 警告，不把它拼进公证 JSON。
        output = self.release.run_tool([sys.executable, "-c", "import sys; print('{}'); print('warning', file=sys.stderr)"])
        self.assertEqual(json.loads(output), {})

    def test_previous_identity_and_monotonic_build_are_checked(self):
        previous = self.root / "previous.app"
        (previous / "Contents").mkdir(parents=True)
        self.args.previous_app = previous
        for build, team in [("56", self.team), ("57", self.team), ("55", "OTHERTEAM1")]:
            self.other_team = team
            with (previous / "Contents/Info.plist").open("wb") as stream:
                plistlib.dump(dict(self.info, CFBundleVersion=build), stream)
            with self.subTest(build=build, team=team), self.assertRaises(self.release.ReleaseError):
                self.release.package(self.args, self.tool)
            self.assertFalse(self.args.output.exists())

    def test_same_identity_upgrade_is_recorded_without_claiming_tcc(self):
        previous = self.root / "previous.app"
        (previous / "Contents").mkdir(parents=True)
        self.args.previous_app = previous
        with (previous / "Contents/Info.plist").open("wb") as stream:
            plistlib.dump(dict(self.info, CFBundleVersion="55"), stream)
        receipt = self.release.package(self.args, self.tool)
        self.assertEqual(receipt["previousBuild"], "55")
        self.assertEqual(receipt["manualAcceptance"]["tccContinuity"], "pending")


@unittest.skipUnless(sys.platform == "darwin" and shutil.which("openssl") and shutil.which("xcrun"),
                     "requires native macOS, OpenSSL and Xcode command-line tools")
class SparkleToolsIntegration(unittest.TestCase):
    def test_real_archives_signed_feed_and_tamper_rejection(self):
        spec = importlib.util.spec_from_file_location("release_macos", SCRIPT)
        release = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(release)
        temporary = tempfile.TemporaryDirectory(prefix="aether-sparkle-real-")
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        tools = ROOT / "vendor/Sparkle/bin"

        def execute(command, **kwargs):
            result = subprocess.run([str(value) for value in command], capture_output=True, **kwargs)
            self.assertEqual(result.returncode, 0, f"{Path(command[0]).name} failed (exit {result.returncode})")
            return result.stdout

        # 一次性夹具密钥只保存在私有临时文件，不使用用户 Keychain。
        seed = secrets.token_bytes(32)
        public = execute(["openssl", "pkey", "-inform", "DER", "-pubout", "-outform", "DER"],
                         input=bytes.fromhex("302e020100300506032b657004220420") + seed)
        self.assertEqual(public[:12], bytes.fromhex("302a300506032b6570032100"))
        key = root / "ephemeral-key"
        with os.fdopen(os.open(key, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600), "wb") as stream:
            stream.write(base64.b64encode(seed))
        app = root / "Aether Sparkle Fixture.app"
        (app / "Contents/MacOS").mkdir(parents=True)
        execute(["xcrun", "clang", "-mmacosx-version-min=12.0", "-x", "c", "-o",
                 app / "Contents/MacOS/fixture", "-"], input=b"int main(void) { return 0; }\n")
        identity = "com.aether.explorer.gpui.fixture." + secrets.token_hex(8)
        info = {"CFBundleIdentifier": identity, "CFBundleExecutable": "fixture",
                "CFBundleName": "Aether Sparkle Fixture", "CFBundlePackageType": "APPL",
                "CFBundleShortVersionString": "0.1.0", "CFBundleVersion": "56",
                "LSMinimumSystemVersion": "12.0", "SUPublicEDKey": base64.b64encode(public[12:]).decode(),
                "SURequireSignedFeed": True, "SUVerifyUpdateBeforeExtraction": True}
        (app / "Contents/Info.plist").write_bytes(plistlib.dumps(info))
        execute(["codesign", "--force", "--sign", "-", app])
        archives = root / "archives"
        archives.mkdir()
        archive = archives / "Aether-Explorer-GPUI-0.1.0-build56.zip"
        execute(["ditto", "-c", "-k", "--sequesterRsrc", "--keepParent", app, archive])

        def cleanup_cache():
            cache = Path.home() / "Library/Caches/Sparkle_generate_appcast"
            if cache.exists():
                for entry in cache.iterdir():
                    metadata = entry / "Aether Sparkle Fixture.app/Contents/Info.plist"
                    if metadata.is_file() and plistlib.loads(metadata.read_bytes()).get("CFBundleIdentifier") == identity:
                        entry.rename(root / "owned-generator-cache")

        self.addCleanup(cleanup_cache)
        prefix = "https://updates.aether.test/builds/"
        execute([tools / "generate_appcast", "--ed-key-file", key, "--download-url-prefix", prefix,
                 "--maximum-deltas", "0", archives])
        feed = archives / "appcast.xml"
        original_feed = feed.read_bytes()
        original_archive = archive.read_bytes()

        def actual_tool(command):
            command = [str(value) for value in command]
            self.assertEqual(Path(command[0]).name, "sign_update")
            command[1:3] = ["--ed-key-file", str(key)]
            return release.run_tool(command)

        candidate = {"version": "0.1.0", "build": "56", "minimumSystemVersion": "12.0"}

        def verify():
            release.verify_feed(feed, archive, candidate, prefix, "ephemeral-test-account", actual_tool)

        verify()
        feed.write_bytes(original_feed.replace(b"<title>0.1.0</title>", b"<title>tampered</title>"))
        with self.assertRaisesRegex(release.ReleaseError, "sign_update failed"):
            verify()
        feed.write_bytes(original_feed)
        archive.write_bytes(original_archive + b"tampered")
        tree = ET.parse(feed)
        tree.find("./channel/item/enclosure").set("length", str(archive.stat().st_size))
        tree.write(feed, encoding="utf-8")
        with self.assertRaisesRegex(release.ReleaseError, "sign_update failed"):
            verify()
        archive.write_bytes(original_archive)
        feed.write_bytes(original_feed)
        key.write_bytes(base64.b64encode(secrets.token_bytes(32)))
        with self.assertRaisesRegex(release.ReleaseError, "sign_update failed"):
            verify()


class BundleUpdateConfiguration(unittest.TestCase):
    def test_build_producer_emits_the_required_sparkle_policy(self):
        script = (ROOT / "scripts/build-app.sh").read_text()
        builder = script.split('python3 - "$app/Contents/Info.plist" <<\'PY\'\n', 1)[1].split('\nPY', 1)[0]
        with tempfile.TemporaryDirectory(prefix="aether plist producer ") as directory:
            root = Path(directory)
            info = root / "Info.plist"
            info.write_bytes(plistlib.dumps({}))
            cargo = root / "cargo"
            cargo.write_text(f'#!{sys.executable}\nprint(\'{json.dumps({"packages": [{"name": "aether-gpui", "version": "0.1.0"}]})}\')\n')
            cargo.chmod(0o755)
            env = dict(os.environ, PATH=str(root) + os.pathsep + os.environ["PATH"],
                       AETHER_BUILD_NUMBER="56", AETHER_GPUI_FEED_URL="https://updates.aether.test/appcast.xml",
                       AETHER_GPUI_SPARKLE_PUBLIC_KEY=PUBLIC_KEY)
            result = subprocess.run([sys.executable, "-c", builder, str(info)], env=env,
                                    text=True, capture_output=True, check=False)
            self.assertEqual(result.returncode, 0, result.stderr)
            values = plistlib.loads(info.read_bytes())
            self.assertEqual(values["CFBundleVersion"], "56")
            self.assertIs(values.get("SUAutomaticallyUpdate"), False)
            self.assertIs(values.get("SURequireSignedFeed"), True)
            self.assertIs(values.get("SUVerifyUpdateBeforeExtraction"), True)
            self.assertIs(values.get("SUEnableAutomaticChecks"), False)


if __name__ == "__main__":
    unittest.main()
