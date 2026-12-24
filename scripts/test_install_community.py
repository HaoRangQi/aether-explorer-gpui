"""Community installer regression tests using local file:// release fixtures."""

import hashlib
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/install-community.sh"
BUNDLE_ID = "com.aether.explorer.gpui"
APP_NAME = "Aether Explorer GPUI"
ZIP_NAME = "Aether-Explorer-GPUI.zip"


def run(command, *, check=True):
    return subprocess.run(
        [str(value) for value in command],
        check=check,
        capture_output=True,
        text=True,
    )


@unittest.skipUnless(sys.platform == "darwin", "requires macOS codesign and ditto")
class CommunityInstallerTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="aether community installer ")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.release = self.root / "release"
        self.release.mkdir()
        self.install = self.root / "Applications"
        self.install.mkdir()

    def make_app(self, version, bundle_id=BUNDLE_ID, executable="#!/bin/sh\nexit 0\n"):
        staging = self.root / "staging"
        shutil.rmtree(staging, ignore_errors=True)
        app = staging / f"{APP_NAME}.app"
        binary_dir = app / "Contents/MacOS"
        binary_dir.mkdir(parents=True)
        binary = binary_dir / "aether-gpui"
        binary.write_text(executable, encoding="utf-8")
        binary.chmod(0o755)
        info = {
            "CFBundleIdentifier": bundle_id,
            "CFBundleExecutable": "aether-gpui",
            "CFBundleName": APP_NAME,
            "CFBundlePackageType": "APPL",
            "CFBundleShortVersionString": version,
            "CFBundleVersion": "1",
        }
        (app / "Contents/Info.plist").write_bytes(plistlib.dumps(info))
        run(["/usr/bin/codesign", "--force", "--sign", "-", app])
        return app

    def publish(self, app):
        archive = self.release / ZIP_NAME
        run(["/usr/bin/ditto", "-c", "-k", "--keepParent", app, archive])
        digest = hashlib.sha256(archive.read_bytes()).hexdigest()
        (self.release / f"{ZIP_NAME}.sha256").write_text(
            f"{digest}  {ZIP_NAME}\n", encoding="utf-8"
        )
        return archive

    def installer(self, *extra, fail_after_backup=False):
        env = os.environ.copy()
        env["AETHER_INSTALL_TESTING"] = "1"
        env["AETHER_INSTALL_BASE_URL"] = self.release.as_uri()
        if fail_after_backup:
            env["AETHER_INSTALL_TEST_FAIL_AFTER_BACKUP"] = "1"
        return subprocess.run(
            ["/bin/bash", str(SCRIPT), "--dir", str(self.install), "--no-open", *extra],
            cwd=ROOT,
            env=env,
            capture_output=True,
            text=True,
        )

    def installed_version(self):
        app = self.install / f"{APP_NAME}.app"
        return run(
            [
                "/usr/libexec/PlistBuddy",
                "-c",
                "Print :CFBundleShortVersionString",
                app / "Contents/Info.plist",
            ]
        ).stdout.strip()

    def test_installs_verified_community_build(self):
        self.publish(self.make_app("0.0.1"))
        result = self.installer()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.install / f"{APP_NAME}.app").is_dir())
        self.assertEqual(self.installed_version(), "0.0.1")
        run(["/usr/bin/codesign", "--verify", "--deep", "--strict",
             self.install / f"{APP_NAME}.app"])

    def test_upgrade_keeps_previous_bundle(self):
        self.publish(self.make_app("0.0.1"))
        self.assertEqual(self.installer().returncode, 0)
        self.publish(self.make_app("0.0.2"))
        result = self.installer()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.installed_version(), "0.0.2")
        backups = list((self.install / ".Aether-backups").glob(f"{APP_NAME}-*.app"))
        self.assertEqual(len(backups), 1)
        self.assertTrue(backups[0].is_dir())

    def test_bad_checksum_does_not_replace_existing_app(self):
        self.publish(self.make_app("0.0.1"))
        self.assertEqual(self.installer().returncode, 0)
        self.publish(self.make_app("0.0.2"))
        checksum = self.release / f"{ZIP_NAME}.sha256"
        checksum.write_text("0" * 64 + f"  {ZIP_NAME}\n", encoding="utf-8")
        result = self.installer()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("SHA-256", result.stderr)
        self.assertEqual(self.installed_version(), "0.0.1")

    def test_wrong_bundle_id_is_rejected(self):
        self.publish(self.make_app("0.0.1"))
        self.assertEqual(self.installer().returncode, 0)
        self.publish(self.make_app("0.0.2", bundle_id="com.example.not-aether"))
        result = self.installer()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("bundle identifier", result.stderr)
        self.assertEqual(self.installed_version(), "0.0.1")

    def test_failure_after_backup_restores_previous_app(self):
        self.publish(self.make_app("0.0.1"))
        self.assertEqual(self.installer().returncode, 0)
        self.publish(self.make_app("0.0.2"))
        result = self.installer(fail_after_backup=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.installed_version(), "0.0.1")
        self.assertTrue((self.install / f"{APP_NAME}.app").is_dir())

    def test_failure_on_first_install_does_not_leave_partial_app(self):
        self.publish(self.make_app("0.0.1"))
        result = self.installer(fail_after_backup=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse((self.install / f"{APP_NAME}.app").exists())
        self.assertFalse((self.install / ".Aether-backups").exists())

    def test_refuses_symlink_application_target(self):
        real = self.root / "real app"
        real.mkdir()
        target = self.install / f"{APP_NAME}.app"
        target.symlink_to(real)
        self.publish(self.make_app("0.0.1"))
        result = self.installer()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("symbolic-link", result.stderr)

    def test_refuses_running_installed_app(self):
        # Keep the bundle path in the interpreter's argv so pgrep -f can see it.
        self.publish(self.make_app("0.0.1", executable="#!/bin/sh\nsleep 30\n"))
        self.assertEqual(self.installer().returncode, 0)
        # The installer canonicalizes the install directory before pgrep.
        executable = (
            self.install / f"{APP_NAME}.app/Contents/MacOS/aether-gpui"
        ).resolve()
        process = subprocess.Popen([str(executable)])
        self.addCleanup(lambda: subprocess.run(
            ["/usr/bin/pkill", "-f", str(executable)], check=False
        ))
        time.sleep(0.2)
        self.publish(self.make_app("0.0.2"))
        result = self.installer()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("quit", result.stderr)
        process.terminate()
        process.wait(timeout=5)


if __name__ == "__main__":
    unittest.main()
