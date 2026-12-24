"""Regression checks for the shared App, window and website icon."""

from pathlib import Path
import plistlib
import struct
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
GENERATOR = ROOT / "packaging/macos/generate-icon.swift"


class AppIconTests(unittest.TestCase):
    def test_native_and_website_use_the_same_master(self):
        master = (ROOT / "packaging/macos/icon.png").read_bytes()
        self.assertEqual(master, (ROOT / "site/assets/icon.png").read_bytes())
        self.assertEqual(master[:8], b"\x89PNG\r\n\x1a\n")
        self.assertEqual(struct.unpack_from(">II", master, 16), (1024, 1024))

    def test_icns_contains_all_retina_and_standard_representations(self):
        icon = (ROOT / "packaging/macos/icon.icns").read_bytes()
        self.assertEqual(icon[:4], b"icns")
        self.assertEqual(struct.unpack_from(">I", icon, 4)[0], len(icon))
        types = set()
        offset = 8
        while offset < len(icon):
            kind, length = struct.unpack_from(">4sI", icon, offset)
            self.assertGreater(length, 8)
            types.add(kind)
            offset += length
        self.assertEqual(offset, len(icon))
        self.assertTrue({b"ic04", b"ic05", b"ic07", b"ic08", b"ic09", b"ic10",
                         b"ic11", b"ic12", b"ic13", b"ic14"} <= types)

    def test_bundle_keeps_the_existing_icon_entry_point(self):
        info = plistlib.loads((ROOT / "packaging/macos/Info.plist").read_bytes())
        self.assertEqual(info["CFBundleIconFile"], "icon.icns")

    @unittest.skipUnless(sys.platform == "darwin", "AppKit renderer requires macOS")
    def test_generator_produces_ten_correctly_sized_icons(self):
        with tempfile.TemporaryDirectory(prefix="aether-icon-test-") as temporary:
            output = Path(temporary) / "Aether.iconset"
            result = subprocess.run(["swift", str(GENERATOR), str(output)],
                                    check=True, capture_output=True, text=True)
            self.assertIn("Rendered ten", result.stdout)
            self.assertEqual(len(list(output.glob("*.png"))), 10)
            for base in [16, 32, 128, 256, 512]:
                for scale in [1, 2]:
                    suffix = "@2x" if scale == 2 else ""
                    data = (output / f"icon_{base}x{base}{suffix}.png").read_bytes()
                    self.assertEqual(struct.unpack_from(">II", data, 16),
                                     (base * scale, base * scale))
            self.assertEqual((output / "icon_512x512@2x.png").read_bytes(),
                             (ROOT / "packaging/macos/icon.png").read_bytes())

    @unittest.skipUnless(sys.platform == "darwin", "AppKit renderer requires macOS")
    def test_generator_reports_missing_argument(self):
        result = subprocess.run(["swift", str(GENERATOR)],
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 1)
        self.assertIn("Usage:", result.stderr)

    @unittest.skipUnless(sys.platform == "darwin", "AppKit renderer requires macOS")
    def test_generator_reports_unwritable_destination_without_crashing(self):
        with tempfile.TemporaryDirectory(prefix="aether-icon-test-") as temporary:
            output = Path(temporary) / "existing-file"
            output.write_text("keep", encoding="utf-8")
            result = subprocess.run(["swift", str(GENERATOR), str(output)],
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 1)
            self.assertIn("Could not write app icons:", result.stderr)
            self.assertEqual(output.read_text(encoding="utf-8"), "keep")


if __name__ == "__main__":
    unittest.main()
