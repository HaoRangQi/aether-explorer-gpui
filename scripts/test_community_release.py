"""Regression tests for the ad-hoc community release path."""

import base64
import importlib.util
import json
from pathlib import Path
import plistlib
import tempfile
import unittest
import xml.etree.ElementTree as ET
from urllib.parse import quote

ROOT = Path(__file__).resolve().parents[1]
LIBRARY = ROOT / "scripts/community_release.py"
spec = importlib.util.spec_from_file_location("aether_community_release", LIBRARY)
release = importlib.util.module_from_spec(spec)
assert spec.loader is not None
spec.loader.exec_module(release)


class FakeTools:
    def __init__(self, key):
        self.key = key
        self.calls = []

    def __call__(self, command):
        command = [str(value) for value in command]
        self.calls.append(command)
        name = Path(command[0]).name
        if name == "codesign":
            if "--verify" in command:
                return ""
            if "--display" in command:
                return "Signature=adhoc\n"
            raise AssertionError(f"unexpected codesign: {command}")
        if name == "generate_keys":
            return self.key + "\n"
        if name == "ditto":
            import subprocess
            subprocess.run(command, check=True, capture_output=True)
            return ""
        if name == "hdiutil":
            Path(command[-1]).write_bytes(b"DMG")
            return ""
        if name == "generate_appcast":
            stage = Path(command[-1])
            archive = next(stage.glob("*.zip"))
            app = stage / "Aether Explorer GPUI.app"
            info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
            version = info["CFBundleShortVersionString"]
            build = info["CFBundleVersion"]
            minimum = info["LSMinimumSystemVersion"]
            prefix = command[command.index("--download-url-prefix") + 1]
            url = prefix + quote(archive.name)
            (stage / "appcast.xml").write_text(
                '<?xml version="1.0" encoding="utf-8"?>\n'
                '<rss xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle">'
                '<channel><item><title>Aether</title>'
                f'<sparkle:version>{build}</sparkle:version>'
                f'<sparkle:shortVersionString>{version}</sparkle:shortVersionString>'
                f'<sparkle:minimumSystemVersion>{minimum}</sparkle:minimumSystemVersion>'
                f'<enclosure url="{url}" length="{archive.stat().st_size}" '
                'sparkle:edSignature="synthetic"/>'
                '</item></channel></rss>\n',
                encoding="utf-8",
            )
            return ""
        if name == "sign_update":
            return ""
        raise AssertionError(f"unexpected tool: {command}")


class CommunityReleaseTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="aether-community-test-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.config = json.loads((ROOT / "packaging/macos/community-release.json").read_text())
        self.config_path = self.root / "community.json"
        self.config_path.write_text(json.dumps(self.config), encoding="utf-8")
        self.tools = FakeTools(self.config["publicKey"])
        self.app = self.make_app("0.0.1", "1")

    def make_app(self, version, build):
        app = self.root / "fixture" / "Aether Explorer GPUI.app"
        (app / "Contents/MacOS").mkdir(parents=True, exist_ok=True)
        (app / "Contents/MacOS/aether-gpui").write_text("fixture")
        info = {
            "CFBundleIdentifier": self.config["bundleId"],
            "CFBundleExecutable": "aether-gpui",
            "CFBundleName": "Aether Explorer GPUI",
            "CFBundlePackageType": "APPL",
            "CFBundleShortVersionString": version,
            "CFBundleVersion": build,
            "LSMinimumSystemVersion": "12.0",
            "SUFeedURL": self.config["feedUrl"],
            "SUPublicEDKey": self.config["publicKey"],
            "SUAutomaticallyUpdate": False,
            "SURequireSignedFeed": True,
            "SUVerifyUpdateBeforeExtraction": True,
        }
        (app / "Contents/Info.plist").write_bytes(plistlib.dumps(info))
        return app

    def test_valid_config_and_app(self):
        config = release.load_config(self.config_path)
        candidate = release.inspect_community_app(self.app, config, self.tools)
        self.assertEqual(candidate["version"], "0.0.1")
        self.assertEqual(candidate["signature"], "adhoc")
        self.assertTrue(any("--verify" in call for call in self.tools.calls
                            if Path(call[0]).name == "codesign"))

    def test_rejects_developer_id_signature(self):
        original = self.tools

        def developer_id(command):
            if Path(command[0]).name == "codesign" and "--display" in command:
                return "Signature=Developer ID Application\n"
            return original(command)

        with self.assertRaisesRegex(release.ReleaseError, "ad-hoc"):
            release.inspect_community_app(self.app, release.load_config(self.config_path),
                                          developer_id)

    def test_rejects_example_feed_and_bad_public_key(self):
        invalid = dict(self.config, feedUrl="https://example.com/appcast.xml")
        self.config_path.write_text(json.dumps(invalid), encoding="utf-8")
        with self.assertRaisesRegex(release.ReleaseError, "feedUrl"):
            release.load_config(self.config_path)
        invalid = dict(self.config, publicKey="not-a-32-byte-key")
        self.config_path.write_text(json.dumps(invalid), encoding="utf-8")
        with self.assertRaisesRegex(release.ReleaseError, "public key"):
            release.load_config(self.config_path)

    def test_packages_zip_dmg_sha_and_signed_feed(self):
        output = self.root / "release"
        receipt = release.package(self.app, output, self.config_path, run=self.tools)
        self.assertEqual(receipt["status"], "local-ad-hoc-community-release-prepared")
        for name in (
            "Aether-Explorer-GPUI-0.0.1-build1.zip",
            "Aether-Explorer-GPUI-0.0.1-build1.zip.sha256",
            "Aether-Explorer-GPUI-0.0.1-build1.dmg",
            "Aether-Explorer-GPUI-0.0.1-build1.dmg.sha256",
            "Aether-Explorer-GPUI.zip",
            "Aether-Explorer-GPUI.zip.sha256",
            "Aether-Explorer-GPUI.dmg",
            "Aether-Explorer-GPUI.dmg.sha256",
            "appcast.xml",
            "release.json",
        ):
            self.assertTrue((output / name).is_file(), name)
        feed = ET.parse(output / "appcast.xml")
        item = feed.find("./channel/item")
        self.assertIsNotNone(item)
        sparkle = f"{{{release.SPARKLE}}}"
        self.assertEqual(item.findtext(f"{sparkle}version"), "1")
        self.assertEqual(item.findtext(f"{sparkle}shortVersionString"), "0.0.1")
        enclosure = item.find("enclosure")
        self.assertIsNotNone(enclosure)
        self.assertEqual(enclosure.get("url"),
                         release.download_url(release.load_config(self.config_path),
                                              "0.0.1", "Aether-Explorer-GPUI-0.0.1-build1.zip"))
        self.assertEqual(enclosure.get(f"{sparkle}edSignature"), "synthetic")
        self.assertFalse(any("notarytool" in call or "stapler" in call or "spctl" in call
                             for call in self.tools.calls))

    def test_rejects_plain_build_without_update_identity(self):
        info_path = self.app / "Contents/Info.plist"
        info = plistlib.loads(info_path.read_bytes())
        info["SUPublicEDKey"] = base64.b64encode(b"x" * 32).decode()
        info_path.write_bytes(plistlib.dumps(info))
        with self.assertRaisesRegex(release.ReleaseError, "SUPublicEDKey"):
            release.inspect_community_app(self.app, release.load_config(self.config_path), self.tools)

    def test_rejects_tampered_appcast_url(self):
        config = release.load_config(self.config_path)
        candidate = release.inspect_community_app(self.app, config, self.tools)
        archive = self.root / "archive.zip"
        archive.write_bytes(b"archive")
        feed = self.root / "appcast.xml"
        feed.write_text(
            '<?xml version="1.0"?><rss xmlns:sparkle="'
            + release.SPARKLE
            + '"><channel><item><sparkle:version>1</sparkle:version>'
            '<sparkle:shortVersionString>0.0.1</sparkle:shortVersionString>'
            '<sparkle:minimumSystemVersion>12.0</sparkle:minimumSystemVersion>'
            '<enclosure url="https://wrong.invalid/archive.zip" length="7" '
            'sparkle:edSignature="synthetic"/></item></channel></rss>',
            encoding="utf-8",
        )
        with self.assertRaisesRegex(release.ReleaseError, "enclosure"):
            release.verify_feed(feed, archive, candidate, config, self.tools)


if __name__ == "__main__":
    unittest.main()
