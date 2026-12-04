"""Windows 构建入口的跨平台约束与原生 PowerShell 行为回归。"""

from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/build-windows.ps1"
WORKFLOW = ROOT / ".github/workflows/windows.yml"
POWERSHELL = shutil.which("pwsh") or shutil.which("powershell")


class WindowsBuildContract(unittest.TestCase):
    def test_release_entry_uses_the_windows_gui_subsystem(self):
        entry = (ROOT / "crates/aether-gpui/src/main.rs").read_text(encoding="utf-8")
        self.assertIn('cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")', entry)

    def test_build_entry_is_present(self):
        self.assertTrue(SCRIPT.is_file(), "Windows native build entry is missing")

    def test_build_is_locked_release_msvc(self):
        self.assertTrue(SCRIPT.is_file(), "Windows native build entry is missing")
        script = SCRIPT.read_text(encoding="utf-8")
        for argument in ["--release", "--locked", "--target", "--target-dir",
                         "aether-gpui", "x86_64-pc-windows-msvc"]:
            self.assertIn(argument, script)
        self.assertNotIn("cargo clean", script)
        self.assertNotIn("build-app.sh", script)
        self.assertNotIn("packaging/macos", script)

    def test_cleanup_checks_owned_tree_before_removal(self):
        script = SCRIPT.read_text(encoding="utf-8")
        cleanup = script.split("function Remove-OwnedDirectory", 1)[1].split("\nforeach", 1)[0]
        self.assertIn("Assert-PlainDirectory $Path -Recurse", cleanup)
        self.assertLess(cleanup.index("Assert-PlainDirectory $Path -Recurse"),
                        cleanup.index("Remove-Item"))

    def test_ci_runs_windows_native_checks(self):
        self.assertTrue(WORKFLOW.is_file(), "Windows native CI is missing")
        workflow = WORKFLOW.read_text(encoding="utf-8")
        for command in ["runs-on: windows-latest", "toolchain: 1.99.1",
                        "cargo test --workspace --exclude aether-platform-macos --locked",
                        "cargo clippy --workspace --exclude aether-platform-macos --all-targets --locked -- -D warnings",
                        "test_platform_boundaries.py", "test_windows_build.py",
                        "./scripts/build-windows.ps1"]:
            self.assertIn(command, workflow)
        self.assertNotIn("scripts/check.sh", workflow)
        self.assertNotIn("scripts/build-app.sh", workflow)

    def test_docs_distinguish_native_checks_from_gui_acceptance(self):
        path = ROOT / "docs/windows.md"
        self.assertTrue(path.is_file(), "Windows development instructions are missing")
        instructions = path.read_text(encoding="utf-8")
        for value in ["dist/windows", "GPUI_FXC_PATH", "Visual C++",
                      "build-windows.ps1", "GUI", "Direct3D"]:
            self.assertIn(value, instructions)


@unittest.skipUnless(os.name == "nt" and POWERSHELL, "requires native Windows PowerShell")
class WindowsBuildExecution(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="aether windows build ")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / "scripts").mkdir()
        shutil.copy2(SCRIPT, self.root / "scripts/build-windows.ps1")
        (self.root / "Cargo.toml").write_text("[workspace]\n", encoding="utf-8")
        for name in ["LICENSE", "THIRD_PARTY_NOTICES.md"]:
            (self.root / name).write_text(name, encoding="utf-8")
        self.bin = self.root / "fake tools"
        self.bin.mkdir()
        (self.bin / "rustc.cmd").write_text(
            "@echo off\necho host: %AETHER_TEST_HOST%\n", encoding="ascii")
        (self.bin / "cargo.cmd").write_text(
            f'@echo off\n"{sys.executable}" "%~dp0fake_cargo.py" %*\n',
            encoding="utf-8")
        (self.bin / "fake_cargo.py").write_text(
            "from pathlib import Path\n"
            "import os, sys\n"
            "if os.environ.get('AETHER_TEST_BUILD_FAIL'):\n"
            "    raise SystemExit(17)\n"
            "args = sys.argv[1:]\n"
            "assert args[:1] == ['build'], args\n"
            "target = args[args.index('--target') + 1]\n"
            "build = Path(args[args.index('--target-dir') + 1])\n"
            "output = build / target / 'release'\n"
            "output.mkdir(parents=True, exist_ok=True)\n"
            "if not os.environ.get('AETHER_TEST_MISSING_EXE'):\n"
            "    (output / 'aether-gpui.exe').write_bytes(b'fresh executable')\n"
            "(output / 'support.dll').write_bytes(b'fresh runtime')\n",
            encoding="utf-8")
        self.env = dict(os.environ,
                        PATH=str(self.bin) + os.pathsep + os.environ["PATH"],
                        AETHER_TEST_HOST="x86_64-pc-windows-msvc")
        self.output = self.root / "dist/windows"
        self.build = self.root / "target/windows-package"

    def run_build(self, **environment):
        return subprocess.run(
            [POWERSHELL, "-NoLogo", "-NoProfile", "-NonInteractive",
             "-ExecutionPolicy", "Bypass", "-File",
             str(self.root / "scripts/build-windows.ps1")],
            cwd=self.temp.name, env=dict(self.env, **environment),
            text=True, encoding="utf-8", errors="replace",
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)

    def seed_old_artifacts(self):
        for path in [self.output, self.build]:
            path.mkdir(parents=True)
            (path / "stale.txt").write_text("old", encoding="utf-8")
        unrelated = self.root / "dist/Aether Explorer GPUI.app/keep.txt"
        unrelated.parent.mkdir(parents=True)
        unrelated.write_text("macOS", encoding="utf-8")
        return unrelated

    def test_latest_package_replaces_only_owned_artifacts(self):
        unrelated = self.seed_old_artifacts()
        result = self.run_build()
        self.assertEqual(result.returncode, 0, result.stdout)
        package = self.output / "Aether Explorer GPUI"
        for name in ["aether-gpui.exe", "support.dll", "LICENSE", "THIRD_PARTY_NOTICES.md"]:
            self.assertTrue((package / name).is_file(), name)
        self.assertFalse(self.build.exists())
        self.assertFalse((self.output / "stale.txt").exists())
        self.assertEqual(unrelated.read_text(), "macOS")
        archives = list(self.output.glob("*.zip"))
        self.assertEqual(len(archives), 1)
        with zipfile.ZipFile(archives[0]) as archive:
            self.assertTrue(any(name.endswith("aether-gpui.exe") for name in archive.namelist()))
        self.assertEqual(len(list(self.output.iterdir())), 2)

    def test_failed_compile_removes_partial_and_old_windows_artifacts(self):
        unrelated = self.seed_old_artifacts()
        result = self.run_build(AETHER_TEST_BUILD_FAIL="1")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("Cargo build failed", result.stdout)
        self.assertFalse(self.build.exists())
        self.assertFalse(self.output.exists())
        self.assertTrue(unrelated.is_file())

    def test_missing_executable_does_not_publish_a_package(self):
        result = self.run_build(AETHER_TEST_MISSING_EXE="1")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("Built executable not found", result.stdout)
        self.assertFalse(self.build.exists())
        self.assertFalse(self.output.exists())

    def test_non_native_toolchain_is_rejected_before_cleanup(self):
        self.seed_old_artifacts()
        result = self.run_build(AETHER_TEST_HOST="aarch64-apple-darwin")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("native x86_64-pc-windows-msvc", result.stdout)
        self.assertTrue((self.output / "stale.txt").is_file())

    def test_junction_output_parent_is_rejected_without_deleting_target(self):
        external = self.root / "user data"
        external.mkdir()
        sentinel = external / "keep.txt"
        sentinel.write_text("user data", encoding="utf-8")
        result = subprocess.run(
            ["cmd.exe", "/d", "/c", "mklink", "/J", str(self.root / "dist"), str(external)],
            text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)
        self.assertEqual(result.returncode, 0, result.stdout)
        self.addCleanup(lambda: os.rmdir(self.root / "dist"))
        result = self.run_build()
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("reparse point", result.stdout)
        self.assertEqual(sentinel.read_text(), "user data")

    def test_nested_junction_in_old_output_is_not_traversed(self):
        self.output.mkdir(parents=True)
        external = self.root / "user data"
        external.mkdir()
        sentinel = external / "keep.txt"
        sentinel.write_text("user data", encoding="utf-8")
        junction = self.output / "old package"
        result = subprocess.run(
            ["cmd.exe", "/d", "/c", "mklink", "/J", str(junction), str(external)],
            text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)
        self.assertEqual(result.returncode, 0, result.stdout)
        self.addCleanup(lambda: os.rmdir(junction))
        result = self.run_build()
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("reparse point", result.stdout)
        self.assertEqual(sentinel.read_text(), "user data")


if __name__ == "__main__":
    unittest.main()
