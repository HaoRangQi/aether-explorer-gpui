"""官方插件清单与分发输入合同。"""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("build_plugins", Path(__file__).with_name("build-plugins.py"))
build_plugins = importlib.util.module_from_spec(spec)
spec.loader.exec_module(build_plugins)


class OfficialPluginInputs(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="aether-plugin-build-inputs-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / "plugins").mkdir()
        self.catalog = {"schemaVersion": 1, "packages": [{"project": "plugin-report", "file": "report.aether-plugin"}]}
        project = self.root / "examples/plugin-report"
        project.mkdir(parents=True)
        (project / "Cargo.toml").write_text('[package]\nname="report-component"\nversion="0.1.0"\n', encoding="utf-8")
        (project / "aether-plugin.json").write_text(json.dumps({"id": "example.report", "version": "0.1.0"}), encoding="utf-8")

    def load(self):
        (self.root / "plugins/official.json").write_text(json.dumps(self.catalog), encoding="utf-8")
        return build_plugins.load_projects(self.root)

    def test_component_artifact_name_comes_from_cargo_package_not_directory(self):
        projects = self.load()
        self.assertEqual(projects[0]["component"], "report_component.wasm")
        self.assertEqual(projects[0]["file"], "report.aether-plugin")

    def test_only_supported_browser_assets_are_distributed(self):
        project = self.load()[0]["project"]
        assets = project / "assets"
        assets.mkdir()
        expected = {"aether-selection.json", "aether-file-view.json", "aether-directory.json"}
        for name in expected | {"notes.txt"}:
            (assets / name).write_text(name)
        stage = self.root / "stage"
        stage.mkdir()
        build_plugins.copy_assets(project, stage)
        self.assertEqual({p.read_text() for p in (stage / "assets").iterdir()}, expected)

    def test_missing_manifest_and_unsafe_paths_fail_before_building(self):
        for project in ["../report", "/report", "plugin/missing", "missing"]:
            self.catalog["packages"][0]["project"] = project
            with self.assertRaises(ValueError):
                self.load()
        self.catalog["packages"][0]["project"] = "plugin-report"
        for name in ["../report.aether-plugin", "report.zip", ".aether-plugin", "C:report.aether-plugin"]:
            self.catalog["packages"][0]["file"] = name
            with self.assertRaises(ValueError):
                self.load()

    def test_duplicate_package_id_or_filename_is_rejected(self):
        self.catalog["packages"].append(dict(self.catalog["packages"][0]))
        with self.assertRaises(ValueError):
            self.load()

    def test_output_catalog_is_generated_only_from_explicit_current_inputs(self):
        projects = self.load()
        output = self.root / "plugins/code"
        output.mkdir()
        (output / "stale.aether-plugin").write_bytes(b"stale")
        with self.assertRaises(ValueError):
            build_plugins.write_catalog(projects, output)
        (output / "report.aether-plugin").write_bytes(b"current")
        build_plugins.write_catalog(projects, output)
        catalog = json.loads((output / "catalog.json").read_text(encoding="utf-8"))
        self.assertEqual([item["file"] for item in catalog["packages"]], ["report.aether-plugin"])
        self.assertEqual(catalog["packages"][0]["manifest"]["id"], "example.report")

    def test_component_build_and_copy_share_one_explicit_target_directory(self):
        entry = self.load()[0]
        target = self.root / "target/plugin-guests"
        with patch.object(build_plugins, "run") as run:
            component = build_plugins.build_component(entry, target)
        self.assertEqual(component, target / "wasm32-wasip1/release/report_component.wasm")
        self.assertEqual(run.call_args.kwargs["env"]["CARGO_TARGET_DIR"], str(target))

    def test_switching_versions_isolates_intermediates_but_keeps_the_ci_component_path(self):
        entry = self.load()[0]
        target = self.root / "target/plugin-guests"
        outputs, caches = [], []
        with patch.object(build_plugins, "run") as run:
            for version in ("0.1.2", "0.1.0", "0.1.2"):
                entry["manifest"]["version"] = version
                outputs.append(build_plugins.build_component(entry, target))
                caches.append(run.call_args.kwargs["env"].get("CARGO_BUILD_BUILD_DIR"))
        self.assertEqual(len(set(outputs)), 1)
        self.assertNotEqual(caches[0], caches[1])
        self.assertEqual(caches[0], caches[2])

    def test_official_version_must_match_cargo_before_selecting_a_cache(self):
        project = self.root / "examples/plugin-report"
        for version in ("0.1.2", "../other", None):
            (project / "aether-plugin.json").write_text(json.dumps({"id": "example.report", "version": version}))
            with self.assertRaisesRegex(ValueError, "version"):
                self.load()


if __name__ == "__main__":
    unittest.main()
