"""Windows 构建入口的跨平台约束与原生 PowerShell 行为回归。"""

from pathlib import Path
import os
import json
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
PLUGIN_PACKAGES = {
    "checksum.aether-plugin": b"fresh checksum plugin\x00",
    "data-preview.aether-plugin": b"fresh data preview plugin\x00",
    "refraction.aether-plugin": b"fresh surface plugin\x00",
    "ai-codec.aether-plugin": b"fresh AI codec plugin\x00",
    "remote-visibility.aether-plugin": b"fresh remote visibility plugin\x00",
}
PLUGIN_PACKAGES["catalog.json"] = json.dumps({"schemaVersion": 1, "packages": [{"file": name} for name in PLUGIN_PACKAGES]}).encode()
THEME_PACKAGES = {"chinese-elegance-v2.json": (ROOT / "plugins/themes/chinese-elegance-v2.json").read_bytes()}
DISCOVERY_SKIN = ROOT / "examples/skins/finder-classic.json"
SKIN_PACKAGES = {
    name: (ROOT / "plugins/skins" / name).read_bytes()
    for name in ("mulan.json", "qingyu.json", "yehang.json", "zhuxu.json")
}
MATERIAL_PACKAGES = {
    name: (ROOT / "plugins/materials" / name).read_bytes()
    for name in ("native-glass.json", "wallpaper-refraction.json", "toolbar-glass.json")
}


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

    def test_build_includes_plugin_helper_and_external_packages(self):
        script = SCRIPT.read_text(encoding="utf-8")
        self.assertIn("Get-Command python -ErrorAction Stop", script)
        self.assertIn("& python scripts/build-plugins.py", script)
        self.assertIn("--package aether-plugin-host", script)
        self.assertIn('"aether-plugin-host.exe"', script)
        self.assertIn('Copy-Item -LiteralPath $helper -Destination $stagingRoot', script)
        self.assertIn('Join-Path $repositoryRoot "plugins/code"', script)
        self.assertIn('Join-Path $stagingRoot "plugins"', script)
        self.assertLess(script.index("& python scripts/build-plugins.py"),
                        script.index("& cargo build"))

    def test_package_requires_current_catalog_and_its_packages(self):
        script = SCRIPT.read_text(encoding="utf-8")
        self.assertIn('"catalog.json"', script)
        self.assertIn('foreach ($entry in $catalog.packages)', script)
        self.assertIn("Built plugin package not found", script)
        self.assertNotIn('-Filter "*.aether-plugin"', script)

    def test_package_includes_only_the_supported_theme_package(self):
        script = SCRIPT.read_text(encoding="utf-8")
        self.assertIn('Join-Path $plugins "Themes"', script)
        self.assertNotIn('"chinese-elegance.json"', script)
        self.assertNotIn('"chinese-colors.json"', script)
        for name in THEME_PACKAGES:
            self.assertIn(f'"{name}"', script)

    def test_only_elegance_v2_is_shipped_on_macos(self):
        script = (ROOT / "scripts/build-app.sh").read_text(encoding="utf-8")
        self.assertIn("chinese-elegance-v2.json", script)
        self.assertNotIn("chinese-elegance.json", script)
        self.assertFalse((ROOT / "plugins/themes/chinese-elegance.json").exists())

    def test_both_desktop_packages_ship_the_material_catalog(self):
        for entry in [SCRIPT, ROOT / "scripts/build-app.sh"]:
            script = entry.read_text(encoding="utf-8")
            self.assertIn("Materials", script)
            for name in MATERIAL_PACKAGES:
                self.assertIn(name, script)

    def test_both_desktop_packages_ship_only_the_four_optional_skins(self):
        for entry in [SCRIPT, ROOT / "scripts/build-app.sh"]:
            script = entry.read_text(encoding="utf-8")
            self.assertIn("Skins", script)
            self.assertNotIn("default.json", script)
            for name in SKIN_PACKAGES:
                self.assertIn(name, script)

    def test_discovery_is_packaged_separately_from_preinstalled_skins(self):
        self.assertEqual(json.loads(DISCOVERY_SKIN.read_bytes())["id"], "indie.finder-classic")
        script = SCRIPT.read_text(encoding="utf-8")
        self.assertIn('Join-Path $plugins "Discover"', script)
        self.assertIn('"examples/skins/finder-classic.json"', script)
        self.assertIn('Copy-Item -LiteralPath $finderClassic -Destination $discover', script)
        self.assertNotIn("finder-classic.json", SKIN_PACKAGES)

    def test_ci_runs_windows_native_checks(self):
        self.assertTrue(WORKFLOW.is_file(), "Windows native CI is missing")
        workflow = WORKFLOW.read_text(encoding="utf-8")
        for command in ["runs-on: windows-latest", "toolchain: 1.99.1",
                        "cargo test --workspace --exclude aether-platform-macos --locked",
                        "cargo clippy --workspace --exclude aether-platform-macos --all-targets --locked -- -D warnings",
                        "test_platform_boundaries.py", "test_windows_build.py",
                        "cargo install cargo-component --version 0.21.1 --locked",
                        "rustup target add wasm32-wasip1", "python scripts/build-plugins.py",
                        "./scripts/build-windows.ps1"]:
            self.assertIn(command, workflow)
        self.assertNotIn("scripts/check.sh", workflow)
        self.assertNotIn("scripts/build-app.sh", workflow)

    def test_docs_distinguish_native_checks_from_gui_acceptance(self):
        path = ROOT / "docs/windows.md"
        self.assertTrue(path.is_file(), "Windows development instructions are missing")
        instructions = path.read_text(encoding="utf-8")
        for value in ["dist/windows", "GPUI_FXC_PATH", "Visual C++",
                      "build-windows.ps1", "GUI", "Direct3D", "cargo-component",
                      "aether-plugin-host.exe", *PLUGIN_PACKAGES]:
            self.assertIn(value, instructions)

    def test_manual_ci_retains_only_the_native_zip_for_draft_review(self):
        workflow = WORKFLOW.read_text(encoding="utf-8")
        self.assertIn("  workflow_dispatch:", workflow)
        build, artifact = workflow.split("      - name: Retain ZIP for draft review", 1)
        self.assertIn("run: ./scripts/build-windows.ps1", build)
        self.assertIn("cargo test --locked -p aether-core -p aether-platform-windows --lib", build)
        self.assertIn("directory_path_guard_blocks_relocation_only_during_path_operations", build)
        self.assertIn("if: github.event_name == 'workflow_dispatch'", artifact)
        self.assertIn("uses: actions/upload-artifact@v4", artifact)
        self.assertIn("path: dist/windows/aether-explorer-windows-x86_64.zip", artifact)
        self.assertIn("if-no-files-found: error", artifact)
        self.assertNotIn("contents: write", workflow)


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
        themes = self.root / "plugins/themes"
        themes.mkdir(parents=True)
        for name, data in THEME_PACKAGES.items():
            (themes / name).write_bytes(data)
        materials = self.root / "plugins/materials"
        materials.mkdir()
        for name, data in MATERIAL_PACKAGES.items():
            (materials / name).write_bytes(data)
        skins = self.root / "plugins/skins"
        skins.mkdir()
        for name, data in SKIN_PACKAGES.items():
            (skins / name).write_bytes(data)
        (skins / "default.json").write_bytes(b"embedded only")
        self.discovery = self.root / "examples/skins/finder-classic.json"
        self.discovery.parent.mkdir(parents=True)
        shutil.copy2(DISCOVERY_SKIN, self.discovery)
        self.bin = self.root / "fake tools"
        self.bin.mkdir()
        (self.bin / "rustc.cmd").write_text(
            "@echo off\necho host: %AETHER_TEST_HOST%\n", encoding="ascii")
        (self.bin / "cargo.cmd").write_text(
            f'@echo off\n"{sys.executable}" "%~dp0fake_cargo.py" %*\n',
            encoding="utf-8")
        (self.bin / "python.cmd").write_text(
            f'@echo off\n"{sys.executable}" %*\n', encoding="utf-8")
        (self.root / "scripts/build-plugins.py").write_text(
            "from pathlib import Path\n"
            "import os\n"
            "if os.environ.get('AETHER_TEST_PLUGIN_BUILD_FAIL'):\n"
            "    raise SystemExit(13)\n"
            "output = Path(__file__).resolve().parents[1] / 'plugins/code'\n"
            "output.mkdir(parents=True, exist_ok=True)\n"
            f"for name, data in {PLUGIN_PACKAGES!r}.items():\n"
            "    if os.environ.get('AETHER_TEST_MISSING_PLUGIN') == name:\n"
            "        continue\n"
            "    (output / name).write_bytes(data)\n"
            "(output / 'README.md').write_text('development only', encoding='utf-8')\n",
            encoding="utf-8")
        (self.bin / "fake_cargo.py").write_text(
            "from pathlib import Path\n"
            "import os, sys\n"
            "if os.environ.get('AETHER_TEST_BUILD_FAIL'):\n"
            "    raise SystemExit(17)\n"
            "args = sys.argv[1:]\n"
            "assert args[:1] == ['build'], args\n"
            "packages = [args[index + 1] for index, arg in enumerate(args) if arg == '--package']\n"
            "assert set(packages) == {'aether-gpui', 'aether-plugin-host'}, args\n"
            "target = args[args.index('--target') + 1]\n"
            "build = Path(args[args.index('--target-dir') + 1])\n"
            "output = build / target / 'release'\n"
            "output.mkdir(parents=True, exist_ok=True)\n"
            "if not os.environ.get('AETHER_TEST_MISSING_EXE'):\n"
            "    (output / 'aether-gpui.exe').write_bytes(b'fresh executable')\n"
            "if not os.environ.get('AETHER_TEST_MISSING_HELPER'):\n"
            "    (output / 'aether-plugin-host.exe').write_bytes(b'fresh plugin helper')\n"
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
        plugin_output = self.root / "plugins/code"
        plugin_output.mkdir(parents=True)
        for name in PLUGIN_PACKAGES:
            (plugin_output / name).write_bytes(b"stale plugin")
        (plugin_output / "retired.aether-plugin").write_bytes(b"retired plugin")
        return unrelated

    def test_latest_package_replaces_only_owned_artifacts(self):
        unrelated = self.seed_old_artifacts()
        result = self.run_build()
        self.assertEqual(result.returncode, 0, result.stdout)
        package = self.output / "Aether Explorer GPUI"
        expected = {
            "aether-gpui.exe": b"fresh executable",
            "aether-plugin-host.exe": b"fresh plugin helper",
            "support.dll": b"fresh runtime",
            "LICENSE": b"LICENSE",
            "THIRD_PARTY_NOTICES.md": b"THIRD_PARTY_NOTICES.md",
            **{f"plugins/{name}": data for name, data in PLUGIN_PACKAGES.items()},
            **{f"plugins/Themes/{name}": data for name, data in THEME_PACKAGES.items()},
            **{f"plugins/Materials/{name}": data for name, data in MATERIAL_PACKAGES.items()},
            **{f"plugins/Skins/{name}": data for name, data in SKIN_PACKAGES.items()},
            "plugins/Discover/finder-classic.json": DISCOVERY_SKIN.read_bytes(),
        }
        self.assertEqual({path.relative_to(package).as_posix()
                          for path in package.rglob("*") if path.is_file()}, set(expected))
        for name, data in expected.items():
            self.assertEqual((package / name).read_bytes(), data, name)
        for name, data in PLUGIN_PACKAGES.items():
            self.assertEqual((self.root / "plugins/code" / name).read_bytes(), data)
        self.assertFalse(self.build.exists())
        self.assertFalse((self.output / "stale.txt").exists())
        self.assertEqual(unrelated.read_text(), "macOS")
        archives = list(self.output.glob("*.zip"))
        self.assertEqual(len(archives), 1)
        with zipfile.ZipFile(archives[0]) as archive:
            entries = {info.filename.replace("\\", "/"): info
                       for info in archive.infolist() if not info.is_dir()}
            self.assertEqual(set(entries), {f"{package.name}/{name}" for name in expected})
            for name, data in expected.items():
                self.assertEqual(archive.read(entries[f"{package.name}/{name}"]), data, name)
        self.assertEqual(len(list(self.output.iterdir())), 2)

    def test_missing_discovery_skin_does_not_publish_a_partial_package(self):
        self.discovery.unlink()
        result = self.run_build()
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("finder-classic.json", result.stdout)
        self.assertFalse(self.build.exists())
        self.assertFalse(self.output.exists())

    def test_failed_plugin_build_does_not_publish_a_package(self):
        unrelated = self.seed_old_artifacts()
        result = self.run_build(AETHER_TEST_PLUGIN_BUILD_FAIL="1")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("Plugin package build failed", result.stdout)
        self.assertFalse(self.build.exists())
        self.assertFalse(self.output.exists())
        self.assertEqual(unrelated.read_text(), "macOS")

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

    def test_missing_plugin_helper_does_not_publish_a_package(self):
        unrelated = self.seed_old_artifacts()
        result = self.run_build(AETHER_TEST_MISSING_HELPER="1")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("Built plugin helper not found", result.stdout)
        self.assertFalse(self.build.exists())
        self.assertFalse(self.output.exists())
        self.assertEqual(unrelated.read_text(), "macOS")

    def test_missing_plugin_package_does_not_publish_a_package(self):
        for name in PLUGIN_PACKAGES:
            with self.subTest(package=name):
                result = self.run_build(AETHER_TEST_MISSING_PLUGIN=name)
                self.assertNotEqual(result.returncode, 0, result.stdout)
                self.assertIn("Built plugin package not found", result.stdout)
                self.assertIn(name, result.stdout)
                self.assertFalse(self.build.exists())
                self.assertFalse(self.output.exists())
                plugin_output = self.root / "plugins/code"
                for path in plugin_output.iterdir():
                    path.unlink()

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
