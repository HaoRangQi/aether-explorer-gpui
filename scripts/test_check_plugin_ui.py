"""插件回归闸门不得把未创建窗口或无报告的退出判为成功。"""
from pathlib import Path
import importlib.util
import json
import shutil
import tempfile
import unittest
import zipfile
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("check_plugin_ui", Path(__file__).with_name("check_plugin_ui.py"))
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


class PluginUI(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.profile = self.root / "profile"
        self.profile.mkdir()

    def test_output_releases_only_test_binaries_even_on_failure(self):
        def smoke(root, profile, scenario):
            for name in ("aether-gpui", "aether-plugin-host"):
                self.assertEqual((root / "MacOS" / name).read_bytes(), b"binary")
            (root / "report.json").write_text("{}")
            (root / "capture.png").write_bytes(b"capture")
            if root.name == "failed":
                (root / "MacOS/diagnostics.txt").write_text("details")
                raise RuntimeError("scenario failed")

        artifacts = []
        for name in ("aether-gpui", "aether-plugin-host"):
            executable = self.root / name
            executable.write_bytes(b"binary")
            artifacts.append(json.dumps({"executable": str(executable), "target": {"name": name}}))
        with patch.object(gate.sys, "platform", "darwin"), patch.object(gate.subprocess, "run") as cargo, \
                patch.object(gate, "smoke", side_effect=smoke):
            cargo.return_value.stdout = "\n".join(artifacts)
            for name in ("passed", "failed"):
                output = self.root / name
                with patch.object(gate.sys, "argv", ["gate", "--mouse-history", "--output", str(output)]):
                    if name == "failed":
                        with self.assertRaisesRegex(RuntimeError, "scenario failed"):
                            gate.main()
                        self.assertEqual((output / "MacOS/diagnostics.txt").read_text(), "details")
                    else:
                        gate.main()
                        self.assertFalse((output / "MacOS").exists())
                    with self.assertRaises(FileExistsError):
                        gate.main()
                self.assertEqual((output / "report.json").read_text(), "{}")
                self.assertEqual((output / "capture.png").read_bytes(), b"capture")
                for binary in ("aether-gpui", "aether-plugin-host"):
                    self.assertFalse((output / "MacOS" / binary).exists())
                    self.assertEqual((self.root / binary).read_bytes(), b"binary")

    def test_cleanup_never_owns_existing_outputs_or_linked_directories(self):
        binary = self.profile / "aether-gpui"
        binary.write_bytes(b"original")
        with self.assertRaises(FileExistsError), gate.run_directory(self.profile):
            self.fail("existing output accepted")
        with gate.run_directory(self.root / "linked") as root:
            (root / "MacOS").symlink_to(self.profile, target_is_directory=True)
        self.assertEqual(binary.read_bytes(), b"original")
        with gate.run_directory(None) as temporary:
            (temporary / "report.json").write_text("{}")
        self.assertFalse(temporary.exists())

    def test_success_requires_hidden_display_and_actual_completed_checks(self):
        log = "AETHER_UI_DISPLAY builtin 1 show=false\n"
        good = {"passed": True, "completed": ["ok"], "nativeWindowActivationExercised": False}
        with patch.object(gate.subprocess, "run") as run, patch("builtins.print"):
            run.return_value.stderr = log
            with self.assertRaises(FileNotFoundError):
                gate.smoke(self.root, self.profile, "plugin-rows-reload")
            report = self.root / "plugin-rows-reload.json"
            for data in [{"passed": "false"}, {"passed": False}, {"completed": []},
                         {"nativeWindowActivationExercised": True}, {"error": "failed"}]:
                report.write_text(json.dumps(good | data))
                with self.assertRaises(RuntimeError):
                    gate.smoke(self.root, self.profile, "plugin-rows-reload")
            report.write_text(json.dumps(good))
            for stderr in ["", "No active, unmirrored built-in display", log.replace("false", "true")]:
                run.return_value.stderr = stderr
                with self.assertRaises(RuntimeError):
                    gate.smoke(self.root, self.profile, "plugin-rows-reload")
            run.return_value.stderr = log
            gate.smoke(self.root, self.profile, "plugin-rows-reload")
            env = run.call_args.kwargs["env"]
            self.assertEqual(env["AETHER_UI_DISPLAY"], "builtin")
            self.assertEqual(env["AETHER_UI_WINDOW_MODE"], "direct-dispatch")
            self.assertEqual(Path(env["AETHER_GPUI_DATA_DIR"]), self.profile)
            self.assertTrue(run.call_args.kwargs["check"])

    def test_mouse_history_requires_both_shells_boundaries_and_independent_panes(self):
        with patch.object(gate.subprocess, "run") as run, patch("builtins.print"):
            run.return_value.stderr = "AETHER_UI_DISPLAY builtin 1 show=false\n"
            report = self.root / "mouse-history.json"
            data = {"passed": True, "completed": ["classic-side-buttons-single-step-and-boundaries"],
                    "nativeWindowActivationExercised": False}
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "mouse history checks"):
                gate.smoke(self.root, self.profile, "mouse-history")
            data["completed"] = [f"{skin}-side-buttons-{check}"
                for skin in ("classic", "mulan")
                for check in ("single-step-and-boundaries", "share-history-truncate-forward-keep-tabs",
                              "respect-input-modal-and-page-boundaries", "only-navigate-active-pane")]
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "capture"):
                gate.smoke(self.root, self.profile, "mouse-history")
            captures = Path(run.call_args.kwargs["env"]["AETHER_UI_POLISH_CAPTURE_DIR"])
            captures.mkdir(parents=True)
            for skin in ("aether.default", "new.mulan"):
                (captures / f"mouse-history-{skin}.png").write_bytes(b"capture")
            gate.smoke(self.root, self.profile, "mouse-history")

    def test_both_toolbar_layouts_require_the_actual_file_menu_run(self):
        with patch.object(gate.subprocess, "run") as run, patch("builtins.print"):
            run.return_value.stderr = "AETHER_UI_DISPLAY builtin 1 show=false\n"
            for label in ("plugin-official", "legacy"):
                report = self.root / f"{label}.json"
                data = {"passed": True, "completed": ["catalog"], "nativeWindowActivationExercised": False}
                report.write_text(json.dumps(data))
                with self.assertRaisesRegex(RuntimeError, "file menu"):
                    gate.smoke(self.root, self.profile, "plugin-official", label)
                data["completed"].append("file-menu-runs-selection-report-only-on-click")
                report.write_text(json.dumps(data))
                gate.smoke(self.root, self.profile, "plugin-official", label)

    def test_composition_reuses_only_its_own_fresh_profile_across_processes(self):
        with patch.object(gate, "smoke") as run:
            gate.composition(self.root)
            first, second = run.call_args_list
            self.assertEqual(first.args, (self.root, self.root / "composition", "plugin-composition"))
            self.assertEqual(second.args, (self.root, first.args[1], "plugin-composition-reload"))
            with self.assertRaises(FileExistsError):
                gate.composition(self.root)
            self.assertEqual(run.call_count, 2)

    def test_composition_requires_rendered_menus_and_scenario_specific_checks(self):
        with patch.object(gate.subprocess, "run") as run, patch("builtins.print"):
            hidden = "AETHER_UI_DISPLAY builtin 1 show=false\n"
            for scenario, check in [("plugin-composition", "save-as-reorder-and-preview-three-states"),
                                    ("plugin-composition-reload", "restart-restores-both-workbenches")]:
                run.return_value.stderr = hidden * 2
                report = self.root / f"{scenario}.json"
                data = {"passed": True, "completed": ["shared-packages-distinct-menus-and-previews"],
                        "nativeWindowActivationExercised": False}
                report.write_text(json.dumps(data))
                with self.assertRaisesRegex(RuntimeError, "composition checks"):
                    gate.smoke(self.root, self.profile, scenario)
                data["completed"].append(check)
                report.write_text(json.dumps(data))
                with self.assertRaisesRegex(RuntimeError, "composition checks"):
                    gate.smoke(self.root, self.profile, scenario)
                data["completed"].append("second-window-rejects-stale-menu-and-save")
                report.write_text(json.dumps(data))
                with self.assertRaisesRegex(RuntimeError, "capture"):
                    gate.smoke(self.root, self.profile, scenario)
                env = run.call_args.kwargs["env"]
                captures = Path(env["AETHER_UI_POLISH_CAPTURE_DIR"])
                self.assertEqual(captures, self.root / "captures" / scenario)
                captures.mkdir(parents=True)
                for name in ("order", "analysis-menu", "audit-menu"):
                    (captures / f"{name}.png").write_bytes(b"capture")
                with self.assertRaisesRegex(RuntimeError, "stale-menu"):
                    gate.smoke(self.root, self.profile, scenario)
                (captures / "stale-menu.png").write_bytes(b"capture")
                gate.smoke(self.root, self.profile, scenario)
                for second in ("", hidden.replace("false", "true"), hidden.replace("1", "2")):
                    run.return_value.stderr = hidden + second
                    with self.assertRaisesRegex(RuntimeError, "hidden built-in display"):
                        gate.smoke(self.root, self.profile, scenario)

    def test_rename_requires_cancellation_edit_confirmation_and_undo(self):
        with patch.object(gate.subprocess, "run") as run, patch("builtins.print"):
            run.return_value.stderr = "AETHER_UI_DISPLAY builtin 1 show=false\n"
            report = self.root / "plugin-rename.json"
            data = {"passed": True, "completed": ["rename-guest-native-review-cancel-no-write"],
                    "nativeWindowActivationExercised": False}
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "rename checks"):
                gate.smoke(self.root, self.profile, "plugin-rename")
            env = run.call_args.kwargs["env"]
            self.assertEqual(Path(env["AETHER_RENAME_PACKAGE"]), self.root / "rename.aether-plugin")
            data["completed"].extend(["rename-edited-subset-confirmed-host-task",
                                      "rename-provenance-and-undo-after-revoke",
                                      "rename-revoked-during-review-no-host-task"])
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "capture"):
                gate.smoke(self.root, self.profile, "plugin-rename")
            captures = Path(env["AETHER_UI_POLISH_CAPTURE_DIR"])
            captures.mkdir(parents=True)
            for name in ("workbench", "review", "edited", "history", "revoked"):
                (captures / f"rename-{name}.png").write_bytes(b"capture")
            gate.smoke(self.root, self.profile, "plugin-rename")

    def test_file_view_requires_all_layouts_independence_and_disable_fallback(self):
        with patch.object(gate.subprocess, "run") as run, patch("builtins.print"):
            run.return_value.stderr = "AETHER_UI_DISPLAY builtin 1 show=false\n"
            scenario = "plugin-file-view"
            report = self.root / f"{scenario}.json"
            checks = ["view-order-selection-list-grid-columns", "view-same-directory-independent-browsers-no-task"]
            data = {"passed": True, "completed": checks, "nativeWindowActivationExercised": False}
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "file view checks"):
                gate.smoke(self.root, self.profile, scenario)
            checks.append("view-disabled-restores-order-keeps-selection")
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "file view checks"):
                gate.smoke(self.root, self.profile, scenario)
            checks.append("view-confirmed-rename-regroups-selected-source-only")
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "file view checks"):
                gate.smoke(self.root, self.profile, scenario)
            checks.append("view-cross-group-range-and-size-sort")
            report.write_text(json.dumps(data))
            env = run.call_args.kwargs["env"]
            self.assertEqual(Path(env["AETHER_VIEW_PACKAGE"]), self.root / "view.aether-plugin")
            captures = Path(env["AETHER_UI_POLISH_CAPTURE_DIR"])
            captures.mkdir(parents=True)
            for name in ("menu", "list", "grid", "columns", "dual"):
                (captures / f"view-{name}.png").write_bytes(b"capture")
            with self.assertRaisesRegex(RuntimeError, "view-disabled"):
                gate.smoke(self.root, self.profile, scenario)
            (captures / "view-disabled.png").write_bytes(b"capture")
            with self.assertRaisesRegex(RuntimeError, "view-regrouped"):
                gate.smoke(self.root, self.profile, scenario)
            (captures / "view-regrouped.png").write_bytes(b"capture")
            gate.smoke(self.root, self.profile, scenario)

    def test_directory_fixture_has_one_full_size_folder(self):
        gate.directory_fixtures(self.root)
        with zipfile.ZipFile(self.root / "large.zip") as archive:
            self.assertEqual(archive.namelist(), [f"报告/记录-{i:05}.txt" for i in range(1, 10_001)])
            self.assertEqual(archive.read("报告/记录-10000.txt"), b"10000")

    def test_directory_needs_real_navigation_isolation_and_fallback(self):
        scenario = "plugin-directory"
        with patch.object(gate.subprocess, "run") as run, patch.object(gate, "directory_fixtures"), patch("builtins.print"):
            run.return_value.stderr = "AETHER_UI_DISPLAY builtin 1 show=false\n"
            report = self.root / f"{scenario}.json"
            data = {"passed": True, "completed": ["source-table-to-selected-file"],
                    "nativeWindowActivationExercised": False}
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "directory checks"):
                gate.smoke(self.root, self.profile, scenario)
            env = run.call_args.kwargs["env"]
            self.assertEqual(Path(env["AETHER_DIRECTORY_PACKAGE"]), self.root / "directory.aether-plugin")
            data["completed"].extend(["source-read-only-actions-and-metadata", "source-grid-columns-breadcrumbs",
                                      "source-dual-and-stable-after-replacement", "source-ambiguous-table-only"])
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "directory checks"):
                gate.smoke(self.root, self.profile, scenario)
            data["completed"].extend(["source-byte-order-resize-no-reload", "source-hidden-enter-filter-and-double-click",
                                      "source-empty-dual-sort-and-reopen"])
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "directory checks"):
                gate.smoke(self.root, self.profile, scenario)
            data["completed"].append("source-10000-zip-last-row-round-trip")
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "capture"):
                gate.smoke(self.root, self.profile, scenario)
            captures = Path(env["AETHER_UI_POLISH_CAPTURE_DIR"])
            captures.mkdir(parents=True)
            for name in ("table", "details", "grid", "columns", "dual", "fallback"):
                (captures / f"source-{name}.png").write_bytes(b"capture")
            with self.assertRaisesRegex(RuntimeError, "capture"):
                gate.smoke(self.root, self.profile, scenario)
            (captures / "source-sorted.png").write_bytes(b"capture")
            with self.assertRaisesRegex(RuntimeError, "source-large"):
                gate.smoke(self.root, self.profile, scenario)
            (captures / "source-large.png").write_bytes(b"capture")
            gate.smoke(self.root, self.profile, scenario)

    def test_legacy_profile_is_new_and_seeded_before_migration(self):
        fixture = self.root / "legacy"
        payload = {"toolbarLayout": {"order": [], "hidden": []}}
        db = gate.seed(fixture, payload)
        self.assertEqual(gate.read_settings(db), (1, 7, payload))
        with self.assertRaises(FileExistsError):
            gate.seed(fixture, {})
        self.assertEqual(gate.read_settings(db), (1, 7, payload))

    def test_skin_boundary_rejects_transitive_ui_and_core_dependencies(self):
        with patch.object(gate.subprocess, "run") as command:
            command.return_value.stdout = "aether-plugin-protocol v1\nserde v1\n"
            gate.check_skin_boundaries()
            for dep in ("gpui-kit", "aether-core"):
                command.return_value.stdout = f"{dep} v1\n"
                with self.assertRaisesRegex(RuntimeError, dep):
                    gate.check_skin_boundaries()
            command.side_effect = [type("Tree", (), {"stdout": "aether-skin v1"})()] * 2
            with self.assertRaisesRegex(RuntimeError, "aether-files"):
                gate.check_skin_boundaries()

    def test_skins_require_surface_checks_and_all_rendered_previews(self):
        required = ["external-json-install-does-not-switch",
                    "external-default-clone-and-sidebar-preserve-browser",
                    "stacked-nav-and-dark-roles",
                    "skin-navigation-inspector-and-compact-layout",
                    "skin-layout-preferences-restore-after-switch",
                    "external-author-changes-without-host-rebuild", "skin-switch-preserves-running-task",
                    "sidebar-shell-full-height-and-right-toolbar", "sidebar-real-tree-expand-collapse-and-navigate",
                    "theme-colors-preserve-skin-structure",
                    "sidebar-compact-status-keeps-counts-actions-and-tasks",
                    "sidebar-more-search-views-and-new-tab-use-shared-actions",
                    "mulan-tab-inset-collapsed-search-and-navigation-entries",
                    "mulan-search-click-shortcut-clear-escape-blur-and-path-space",
                    "mulan-devices-tags-more-and-folders-use-shared-navigation",
                    "mulan-search-pointer-release-and-dual-indicator"]
        with patch.object(gate.subprocess, "run") as run, patch("builtins.print"):
            run.return_value.stderr = "AETHER_UI_DISPLAY builtin 1 show=false\n"
            report = self.root / "skins.json"
            data = {"passed": True, "completed": [required[0]],
                    "nativeWindowActivationExercised": False}
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "skin checks"):
                gate.smoke(self.root, self.profile, "skins")
            data["completed"] = required
            for missing in required[-4:]:
                data["completed"] = [check for check in required if check != missing]
                report.write_text(json.dumps(data))
                with self.assertRaisesRegex(RuntimeError, "skin checks"):
                    gate.smoke(self.root, self.profile, "skins")
            data["completed"] = required
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "capture"):
                gate.smoke(self.root, self.profile, "skins")
            env = run.call_args.kwargs["env"]
            self.assertEqual(env["AETHER_SKIN_FIXTURES"], str(self.root / "skins"))
            captures = Path(env["AETHER_UI_POLISH_CAPTURE_DIR"])
            captures.mkdir(parents=True)
            for name in ("default", "default-dark", "clone", "mulan", "mulan-dark",
                         "picker", "author", "theme", "tree"):
                (captures / f"skin-{name}.png").write_bytes(b"capture")
            with self.assertRaisesRegex(RuntimeError, "skin-mulan-compact"):
                gate.smoke(self.root, self.profile, "skins")
            (captures / "skin-mulan-compact.png").write_bytes(b"capture")
            with self.assertRaisesRegex(RuntimeError, "skin-search-expanded"):
                gate.smoke(self.root, self.profile, "skins")
            for name in ("switch-default-colors", "search-expanded", "search-compact", "devices",
                         "devices-compact", "tags", "navigation-more", "dual-light", "dual-dark"):
                (captures / f"skin-{name}.png").write_bytes(b"capture")
            gate.smoke(self.root, self.profile, "skins")
            report = self.root / "skins-reload.json"
            data["completed"] = ["unrelated"]
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "skin checks"):
                gate.smoke(self.root, self.profile, "skins-reload")

    def test_skins_copy_external_packages_and_reuse_only_their_own_profile(self):
        external = self.root / "external"
        external.mkdir()
        original = json.dumps({"name": "mulan", "contributes": {"skin": {"layout": {}, "geometry": {}, "light": {}}}})
        (external / "mulan.json").write_text(original)
        with patch.object(gate, "smoke") as run:
            gate.skins(self.root, external)
            self.assertEqual([call.args for call in run.call_args_list], [
                (self.root, self.root / "inspector-profile", "skin-inspector"),
                (self.root, self.root / "scene-profile", "skin-scenes"),
                (self.root, self.root / "scene-profile", "skin-scenes-reload"),
                (self.root, self.root / "skin-profile", "skins"),
                (self.root, self.root / "skin-profile", "skins-reload"),
            ])
            self.assertEqual({file.name: file.read_text() for file in external.iterdir()}, {"mulan.json": original})
            self.assertEqual((self.root / "skins/mulan.json").read_text(), original)
            self.assertEqual(json.loads((self.root / "skins/clone.json").read_text())["id"], "new.clone")
            self.assertTrue(json.loads((self.root / "skins/original.json").read_text())["id"].startswith("external."))
            bundled = self.root / "Resources/Plugins/Skins"
            self.assertEqual({file.stem for file in bundled.glob("*.json")}, {"mulan", "qingyu", "yehang", "zhuxu"})
            third = json.loads((self.root / "skins/composition.json").read_text())
            self.assertTrue(third["id"].startswith("external."))
            self.assertEqual(len(third["contributes"]["skin"]["layout"]["composition"]["regions"]), 5)
            self.assertIn("external-composition-wide-and-compact", gate.SKIN_CHECKS["skin-scenes"])
            self.assertIn("external-composition-persists", gate.SKIN_CHECKS["skin-scenes-reload"])
            tree = json.loads((self.root / "skins/tree.json").read_text())
            self.assertTrue(tree["id"].startswith("external."))
            self.assertNotEqual(tree["id"], third["id"])
            self.assertTrue((self.root / "skins/items.json").is_file())
            items = json.loads((self.root / "skins/items.json").read_text())
            self.assertTrue(items["id"].startswith("external."))
            self.assertNotIn(items["id"], (tree["id"], third["id"]))
            self.assertEqual(set(items["contributes"]["skin"]["templates"]), {"tab", "listName", "grid"})
            self.assertIn("default-uses-shared-item-templates", gate.SKIN_CHECKS["skin-scenes"])
            self.assertIn("external-item-layout-and-native-events", gate.SKIN_CHECKS["skin-scenes"])
            self.assertIn("item-live-edit-invalid-and-cancel", gate.SKIN_CHECKS["skin-scenes"])
            collection = json.loads((self.root / "skins/collections.json").read_text())
            self.assertTrue(collection["id"].startswith("external."))
            self.assertNotIn(collection["id"], (items["id"], tree["id"], third["id"]))
            self.assertIn("navigation-collections-layout-and-events", gate.SKIN_CHECKS["skin-scenes"])
            self.assertIn("navigation-collections-live-edit-tags-and-recovery", gate.SKIN_CHECKS["skin-scenes"])
            self.assertIn("collection-package-persists", gate.SKIN_CHECKS["skin-scenes-reload"])
            self.assertEqual(tree["contributes"]["skin"]["ui"]["compact"]["below"], 1120)
            self.assertIn("tree-live-edit-and-recovery", gate.SKIN_CHECKS["skin-scenes"])
            self.assertIn("tree-package-persists", gate.SKIN_CHECKS["skin-scenes-reload"])
            self.assertIn("save-and-apply-appearance", gate.SKIN_CHECKS["skin-scenes"])
            self.assertIn("appearance-restart-and-remove", gate.SKIN_CHECKS["skin-scenes-reload"])
            variant = json.loads((self.root / "skins/variant.json").read_text())
            self.assertEqual(variant["id"], "new.independent")
            self.assertEqual(variant["contributes"]["skin"]["layout"]["navigation"], ["sidebar", "tabs"])
            with self.assertRaises(FileExistsError):
                gate.skins(self.root, external)

    def test_skin_scene_drafts_must_stay_out_of_external_inputs(self):
        def preview(root, profile, scenario):
            if scenario == "skin-scenes":
                (root / "skins/items-draft.json").write_text("{}")

        with patch.object(gate, "smoke", side_effect=preview) as run:
            with self.assertRaisesRegex(RuntimeError, "items-draft.json"):
                gate.skins(self.root, gate.ROOT / "plugins/skins")
            self.assertEqual([call.args[2] for call in run.call_args_list], ["skin-inspector", "skin-scenes"])

    def test_lan_icons_require_their_checks_and_captures(self):
        scenario = "icon-lan"
        with patch.object(gate.subprocess, "run") as run, patch("builtins.print"):
            run.return_value.stderr = "AETHER_UI_DISPLAY builtin 1 show=false\n"
            report = self.root / f"{scenario}.json"
            data = {"passed": True, "completed": ["unrelated"],
                    "nativeWindowActivationExercised": False}
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "icon checks"):
                gate.smoke(self.root, self.profile, scenario)
            data["completed"] = list(gate.ICON_CHECKS[scenario])
            report.write_text(json.dumps(data))
            with self.assertRaisesRegex(RuntimeError, "capture"):
                gate.smoke(self.root, self.profile, scenario)
            env = run.call_args.kwargs["env"]
            self.assertEqual(Path(env["AETHER_ICON_PACKAGE"]), self.root / "icons.json")
            captures = Path(env["AETHER_UI_POLISH_CAPTURE_DIR"])
            captures.mkdir(parents=True)
            for name in gate.ICON_IMAGES:
                (captures / f"{name}.png").write_bytes(b"capture")
            gate.smoke(self.root, self.profile, scenario)

    def test_recovery_rejects_a_success_report_without_a_repaired_database(self):
        with patch.object(gate, "smoke") as run:
            with self.assertRaisesRegex(RuntimeError, "repair"):
                gate.recovery(self.root)
            self.assertEqual([call.args[2] for call in run.call_args_list],
                             ["plugin-startup-cancel", "plugin-startup-repair"])

    def test_recovery_checks_the_original_before_exercising_restart(self):
        def repair(root, profile, scenario):
            if scenario != "plugin-startup-repair":
                return
            path = profile / "aether.sqlite3"
            shutil.copy2(path, profile / "aether.sqlite3.v1-backup-test.sqlite3")
            with gate.closing(gate.sqlite3.connect(path)) as db:
                db.execute("UPDATE settings SET revision=8, payload_json=?", (json.dumps({"mode": "dark"}),))
                db.commit()

        with patch.object(gate, "smoke", side_effect=repair) as run:
            gate.recovery(self.root)
            self.assertEqual([call.args[2] for call in run.call_args_list[-2:]],
                             ["plugin-bulk", "plugin-bulk-reload"])


if __name__ == "__main__":
    unittest.main()
