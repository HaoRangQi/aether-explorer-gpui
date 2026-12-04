"""平台边界回归，防止共享 UI 再次依赖某个系统。"""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]


class PlatformBoundaries(unittest.TestCase):
    def test_ui_uses_platform_facade(self):
        manifest = (ROOT / "crates/aether-gpui/Cargo.toml").read_text()
        self.assertIn('aether-platform =', manifest)
        self.assertNotIn('aether-platform-macos =', manifest)
        for source in (ROOT / "crates/aether-gpui/src").rglob("*.rs"):
            self.assertNotIn("aether_platform_macos::", source.read_text(), str(source))
            self.assertNotIn("aether_platform_windows::", source.read_text(), str(source))

    def test_platform_dependencies_are_target_specific(self):
        manifest = (ROOT / "crates/aether-platform/Cargo.toml").read_text()
        self.assertIn('cfg(target_os = "macos")', manifest)
        self.assertIn('cfg(windows)', manifest)
        self.assertTrue((ROOT / "crates/aether-platform-windows/src/lib.rs").is_file())

    def test_native_handle_bridge_is_shared(self):
        bridge = ROOT / "crates/aether-gpui/src/views/native_handle.rs"
        self.assertTrue(bridge.is_file())
        self.assertIn("RawWindowHandle::Win32", bridge.read_text())
        for name in ["contextmenu.rs", "appearance.rs", "tabs/mod.rs"]:
            source = ROOT / "crates/aether-gpui/src/views" / name
            self.assertNotIn("RawWindowHandle::AppKit", source.read_text())


if __name__ == "__main__":
    unittest.main()
