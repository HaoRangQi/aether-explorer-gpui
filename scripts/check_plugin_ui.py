"""macOS 离线回归：使用本次构建的隐藏内屏测试窗口、独立目录和真实插件。"""
from contextlib import closing, contextmanager
from pathlib import Path
import argparse
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TEST_BINARIES = ("aether-gpui", "aether-plugin-host")
COMPOSITION = {
    "plugin-composition": "save-as-reorder-and-preview-three-states",
    "plugin-composition-reload": "restart-restores-both-workbenches",
}
FILE_VIEW_CHECKS = (
    "view-order-selection-list-grid-columns", "view-cross-group-range-and-size-sort",
    "view-same-directory-independent-browsers-no-task", "view-disabled-restores-order-keeps-selection",
    "view-confirmed-rename-regroups-selected-source-only",
)
FILE_VIEW_IMAGES = ("view-menu", "view-list", "view-grid", "view-columns", "view-dual", "view-disabled", "view-regrouped")
DIRECTORY_CHECKS = ("source-byte-order-resize-no-reload", "source-hidden-enter-filter-and-double-click",
                    "source-table-to-selected-file", "source-read-only-actions-and-metadata",
                    "source-grid-columns-breadcrumbs", "source-dual-and-stable-after-replacement",
                    "source-empty-dual-sort-and-reopen", "source-ambiguous-table-only",
                    "source-10000-zip-last-row-round-trip")
DIRECTORY_IMAGES = ("source-sorted", "source-table", "source-details", "source-grid", "source-columns",
                    "source-dual", "source-fallback", "source-large")
SKIN_CHECKS = {
    "skin-inspector": ("inspector-wheel-reaches-last-action-and-returns-with-pinned-title",),
    "skin-scenes": ("external-composition-wide-and-compact", "live-reload-invalid-retains-layout-and-cancel",
                    "default-uses-shared-item-templates", "external-item-layout-and-native-events",
                    "item-live-edit-invalid-and-cancel",
                    "navigation-collections-layout-and-events",
                    "navigation-collections-live-edit-tags-and-recovery",
                    "canvas-native-layout-local-state-and-commands",
                    "canvas-settings-theme-live-edit-and-recovery",
                    "runtime-collections-tabs-tree-history-tasks-and-virtual-files",
                    "file-surfaces-row-heading-tree-columns-grid-preview",
                    "file-surfaces-empty-loading-error-retry-and-cancel",
                    "original-random-copy-equal-geometry-wide-compact-light-dark-and-tabs",
                    "original-copy-native-tabs-search-history-settings-and-selection",
                    "three-external-structures-one-binary-native-wide-dark-and-compact",
                    "external-apply-preserves-browser", "tree-native-actions-and-selection",
                    "tree-responsive-reflow", "tree-live-edit-and-recovery", "tree-settings-and-install",
                    "panorama-mixed-selection-and-clear", "panorama-grid-and-search", "scene-device-and-tag-drawers",
                    "transfer-review-swap-and-copy", "independent-side-tabs-and-history",
                    "workset-focus-history-and-restore", "workset-named-save-and-width",
                    "external-layout-update-and-fallback", "five-skins-on-first-launch",
                    "skin-manager-apply-restore-reinstall", "save-and-apply-appearance"),
    "skin-scenes-reload": ("external-composition-persists", "tree-package-persists", "item-package-persists", "collection-package-persists",
                           "original-copy-and-three-structures-persist",
                           "workset-cold-start", "workset-open-and-remove", "appearance-restart-and-remove"),
    "skins": ("external-json-install-does-not-switch",
              "external-default-clone-and-sidebar-preserve-browser",
              "stacked-nav-and-dark-roles", "skin-navigation-inspector-and-compact-layout",
              "skin-layout-preferences-restore-after-switch", "external-author-changes-without-host-rebuild",
              "skin-switch-preserves-running-task", "sidebar-shell-full-height-and-right-toolbar",
              "sidebar-real-tree-expand-collapse-and-navigate", "theme-colors-preserve-skin-structure",
              "sidebar-compact-status-keeps-counts-actions-and-tasks",
              "sidebar-more-search-views-and-new-tab-use-shared-actions",
              "mulan-tab-inset-collapsed-search-and-navigation-entries",
              "mulan-search-click-shortcut-clear-escape-blur-and-path-space",
              "mulan-devices-tags-more-and-folders-use-shared-navigation",
              "mulan-search-pointer-release-and-dual-indicator"),
    "skins-reload": ("reload-and-manage-skin-fallback",),
}
SKIN_IMAGES = tuple(f"skin-{name}" for name in
                    ("default", "default-dark", "clone", "mulan",
                     "mulan-dark", "mulan-compact", "picker", "author", "theme", "tree",
                     "search-expanded", "search-compact", "devices", "devices-compact",
                     "tags", "navigation-more", "dual-light", "dual-dark", "switch-default-colors"))
ICON_CHECKS = {
    "icon-lan": ("external-icon-install-keeps-selection", "lan-icon-choice-only-changes-icons",
                 "lan-icons-list-grid-columns-light-dark", "lan-icons-keep-thumbnails-and-tags",
                 "lan-icons-work-with-both-shells", "lan-icons-disable-uninstall-restore-default"),
    "icon-lan-reload": ("lan-icons-restart-keeps-choice-and-recovers-default",),
}
ICON_IMAGES = tuple(f"lan-{name}" for name in
                    ("settings", "list-light", "grid-light", "grid-dark", "columns-dark", "sidebar-light", "sidebar-dark"))
MOUSE_HISTORY_CHECKS = tuple(f"{skin}-side-buttons-{check}"
    for skin in ("classic", "mulan")
    for check in ("single-step-and-boundaries", "share-history-truncate-forward-keep-tabs",
                  "respect-input-modal-and-page-boundaries", "only-navigate-active-pane"))
MOUSE_HISTORY_IMAGES = ("mouse-history-aether.default", "mouse-history-new.mulan")


def directory_fixtures(root):
    with zipfile.ZipFile(root / "project.zip", "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for name, count in [("使用说明.md", 80), ("设计稿/封面.png", 21), ("文档/合同/附录.txt", 32),
                            ("文档/合同/签署版.pdf", 2048), ("文档/项目说明.md", 256), ("设计稿/配色.json", 10),
                            ("文档/合同/.备注.txt", 17), ("预算/成本清单.csv", 100), ("示例/", 0)]:
            archive.writestr(name, b"Aether Explorer " * count)
    with zipfile.ZipFile(root / "ambiguous.zip", "w") as archive:
        archive.writestr("safe.txt", "read only")
        archive.writestr("../outside.txt", "text only")
    # 不写显式父目录，确保原表和单个原生列表都恰好达到 10,000 项。
    with zipfile.ZipFile(root / "large.zip", "w") as archive:
        for i in range(1, 10_001):
            archive.writestr(f"报告/记录-{i:05}.txt", str(i))


def build(root, *, official=True):
    env = dict(os.environ, CARGO_NET_OFFLINE="true")
    env.setdefault("CARGO_BUILD_JOBS", "4")
    bins = root / "MacOS"
    bins.mkdir()
    # 只复制本次 cargo 报告的产物，不能误启动 target 中残留的非测试程序。
    build = subprocess.run([
        "cargo", "build", "--offline", "--locked", "--message-format=json-render-diagnostics",
        "-p", "aether-gpui", "-p", "aether-plugin-host", "--features", "aether-gpui/visual-test",
    ], cwd=ROOT, env=env, check=True, stdout=subprocess.PIPE, text=True)
    for artifact in map(json.loads, build.stdout.splitlines()):
        if artifact.get("executable") and artifact["target"]["name"] in TEST_BINARIES:
            shutil.copy2(artifact["executable"], bins / artifact["target"]["name"])
    if not official:
        return
    packages = root / "Resources/Plugins"
    subprocess.run([sys.executable, "-B", "scripts/build-plugins.py"], check=True, cwd=ROOT,
                   env=dict(env, AETHER_PLUGIN_OUTPUT=str(packages)))
    (packages / "Discover").mkdir()
    shutil.copy2(ROOT / "examples/skins/finder-classic.json", packages / "Discover")
    for name in ("Themes", "Materials", "Menus", "Languages", "Icons", "Integrations"):
        source = ROOT / "plugins" / name.lower()
        (packages / name).mkdir()
        for path in source.glob("*.json"):
            shutil.copy2(path, packages / name)


def seed(profile, payload):
    profile.mkdir(mode=0o700)
    path = profile / "aether.sqlite3"
    with closing(sqlite3.connect(path)) as db:
        db.executescript((ROOT / "crates/aether-core/src/storage/schema-v1.sql").read_text())
        db.execute("INSERT INTO settings VALUES(1,1,7,?,0)", (json.dumps(payload),))
        db.commit()
    return path


def read_settings(path):
    with closing(sqlite3.connect(path.as_uri() + "?mode=ro", uri=True)) as db:
        version, = db.execute("PRAGMA user_version").fetchone()
        revision, data = db.execute("SELECT revision,payload_json FROM settings WHERE id=1").fetchone()
        return version, revision, json.loads(data)


def smoke(root, profile, scenario, label=None):
    report = root / f"{label or scenario}.json"
    env = {k: v for k, v in os.environ.items() if not k.startswith("AETHER_")}
    env.update(GPUI_HEADLESS="1", GPUI_A11Y_ACTIVE="1", AETHER_UI_DISPLAY="builtin",
               AETHER_UI_WINDOW_MODE="direct-dispatch", AETHER_UI_SCENARIO=scenario,
               AETHER_GPUI_DATA_DIR=str(profile), AETHER_FINDER_INBOX=str(root / "inbox"),
               AETHER_AI_CODEC_PACKAGE=str(root / "Resources/Plugins/ai-codec.aether-plugin"))
    if scenario == "plugin-rename":
        env["AETHER_RENAME_PACKAGE"] = str(root / "rename.aether-plugin")
    if scenario == "plugin-file-view":
        env["AETHER_VIEW_PACKAGE"] = str(root / "view.aether-plugin")
    if scenario == "plugin-directory":
        directory_fixtures(root)
        env["AETHER_DIRECTORY_PACKAGE"] = str(root / "directory.aether-plugin")
    if scenario in SKIN_CHECKS:
        env["AETHER_SKIN_FIXTURES"] = str(root / "skins")
    if scenario in ICON_CHECKS:
        env["AETHER_ICON_PACKAGE"] = str(root / "icons.json")
        env["AETHER_ICON_SKIN"] = str(root / "icon-skin.json")
    if scenario == "plugin-discovery" and (root / "studio.aether-set").is_file():
        env["AETHER_COLLECTION_FIXTURE"] = str(root / "studio.aether-set")
    if scenario in COMPOSITION or scenario in SKIN_CHECKS or scenario in ICON_CHECKS or scenario in ("plugin-rename", "plugin-file-view", "plugin-directory", "mouse-history", "plugin-discovery"):
        captures = root / "captures" / scenario
        env["AETHER_UI_POLISH_CAPTURE_DIR"] = str(captures)
    result = subprocess.run([root / "MacOS/aether-gpui", "--ui-smoke", report], cwd=ROOT, env=env,
                            check=True, timeout=600, stderr=subprocess.PIPE, text=True)
    displays = [line for line in result.stderr.splitlines() if line.startswith("AETHER_UI_DISPLAY ")]
    if (not displays or not re.fullmatch(r"AETHER_UI_DISPLAY builtin \d+ show=false", displays[0])
            or len(set(displays)) != 1 or (scenario in COMPOSITION and len(displays) != 2)):
        raise RuntimeError(f"{scenario}: hidden built-in display not confirmed: {result.stderr}")
    data = json.loads(report.read_text())
    if data.get("passed") is not True or data.get("error") is not None:
        raise RuntimeError(f"{scenario}: {data.get('error') or 'failed'}")
    if not scenario.startswith("plugin-startup-"):
        completed = data.get("completed")
        if not isinstance(completed, list) or not completed or data.get("nativeWindowActivationExercised") is not False:
            raise RuntimeError(f"{scenario}: missing hidden-window checks")
        if scenario == "plugin-official" and "file-menu-runs-selection-report-only-on-click" not in completed:
            raise RuntimeError(f"{scenario}: missing file menu check")
        images = ()
        if scenario == "plugin-discovery":
            required = ("discover-no-implicit-install", "photo-group-installs-three-with-permission-review",
                        "explicit-skin-and-icon-selection-preserves-folder")
            images = ("discover", "discover-compact", "discover-permissions", "discover-applied")
            if "AETHER_COLLECTION_FIXTURE" in env:
                required += ("local-collection-cancel-and-confirm-keeps-original",)
                images += ("collection-review",)
            if not all(check in completed for check in required):
                raise RuntimeError(f"{scenario}: missing discovery checks")
        if scenario == "mouse-history":
            if not all(check in completed for check in MOUSE_HISTORY_CHECKS):
                raise RuntimeError(f"{scenario}: missing mouse history checks")
            images = MOUSE_HISTORY_IMAGES
        if scenario in ICON_CHECKS:
            if not all(check in completed for check in ICON_CHECKS[scenario]):
                raise RuntimeError(f"{scenario}: missing icon checks")
            if scenario == "icon-lan":
                images = ICON_IMAGES
        if scenario in SKIN_CHECKS:
            if not all(check in completed for check in SKIN_CHECKS[scenario]):
                raise RuntimeError(f"{scenario}: missing skin checks")
            if scenario == "skin-scenes":
                images = ("external-wide", "external-compact", "external-revised", "external-installed",
                          "items-default-list", "items-default-grid", "items-list", "items-grid", "items-dark", "items-revised",
                          "collections-wide", "collections-revised", "collections-empty", "collections-dark", "collections-compact",
                          "canvas-wide", "canvas-drawer", "canvas-dark", "canvas-revised",
                          "workspace-collections", "workspace-history-and-completed-task",
                          "surfaces-list-preview", "surfaces-tree", "surfaces-columns", "surfaces-grid", "surfaces-empty", "surfaces-loading", "surfaces-error",
                          "tree-wide", "tree-unselected", "tree-compact", "tree-revised", "tree-installed",
                          "qingyu", "qingyu-multi", "yehang", "yehang-tabs", "zhuxu", "zhuxu-compact", "scene-picker", "workset-save", "workset-named", "workset-mirrored",
                          "skin-manager", "appearance-preset")
                images += tuple(f"original-{kind}-{size}" for kind in ("json", "copy")
                                for size in ("wide", "dark", "compact", "compact-dark"))
                images += tuple(f"style-{style}-{size}" for style in ("arc", "finder", "explorer")
                                for size in ("wide", "dark", "compact"))
            if scenario == "skin-inspector":
                images = tuple(f"inspector-{skin}-{edge}"
                               for skin in ("aether.default", "new.mulan", "new.qingyu", "new.yehang", "new.zhuxu")
                               for edge in ("top", "bottom"))
            if scenario == "skins":
                images = SKIN_IMAGES
        if scenario == "plugin-directory":
            if not all(check in completed for check in DIRECTORY_CHECKS):
                raise RuntimeError(f"{scenario}: missing directory checks")
            images = DIRECTORY_IMAGES
        if scenario == "plugin-file-view":
            if not all(check in completed for check in FILE_VIEW_CHECKS):
                raise RuntimeError(f"{scenario}: missing file view checks")
            images = FILE_VIEW_IMAGES
        if scenario == "plugin-rename":
            required = ("rename-guest-native-review-cancel-no-write", "rename-edited-subset-confirmed-host-task",
                        "rename-provenance-and-undo-after-revoke", "rename-revoked-during-review-no-host-task")
            if not all(check in completed for check in required):
                raise RuntimeError(f"{scenario}: missing rename checks")
            images = ("rename-workbench", "rename-review", "rename-edited", "rename-history", "rename-revoked")
        if scenario in COMPOSITION:
            required = [COMPOSITION[scenario], "shared-packages-distinct-menus-and-previews",
                        "second-window-rejects-stale-menu-and-save"]
            if not all(check in completed for check in required):
                raise RuntimeError(f"{scenario}: missing composition checks")
            images = ("order", "analysis-menu", "audit-menu", "stale-menu")
        for name in images:
            image = captures / f"{name}.png"
            if not image.is_file() or image.stat().st_size == 0:
                raise RuntimeError(f"{scenario}: missing capture {image}")
    print(f"PASS {report.stem}", flush=True)


def composition(root):
    profile = root / "composition"
    profile.mkdir(mode=0o700)
    smoke(root, profile, "plugin-composition")
    smoke(root, profile, "plugin-composition-reload")


def check_skin_boundaries():
    """皮肤作者工具不得引入文件核心；文件引擎不得反向依赖皮肤或窗口。"""
    for package, allowed in (
        ("aether-plugin-cli", {"aether-plugin-cli", "aether-plugin-protocol", "aether-skin"}),
        ("aether-files", {"aether-files", "aether-plugin-protocol"}),
    ):
        tree = subprocess.run([
            "cargo", "tree", "--locked", "--offline", "--prefix", "none",
            "-e", "normal", "-p", package, "--format", "{p}",
        ], cwd=ROOT, check=True, text=True, stdout=subprocess.PIPE)
        names = {line.split()[0] for line in tree.stdout.splitlines() if line.strip()}
        forbidden = sorted(name for name in names if
                           name.startswith(("aether-", "gpui")) and name not in allowed)
        if forbidden:
            raise RuntimeError(f"{package} has unexpected dependencies: {forbidden}")


def skins(root, directory):
    fixtures = root / "skins"
    fixtures.mkdir()
    shutil.copy2(directory / "mulan.json", fixtures / "mulan.json")
    clone = json.loads((ROOT / "plugins/skins/default.json").read_text())
    clone.update(id="new.clone", name="原版外部镜像")
    (fixtures / "clone.json").write_text(json.dumps(clone, ensure_ascii=False))
    # 宿主已编译：模拟第三方只改包数据，不再修改或重编译 Rust。
    variant = json.loads((fixtures / "mulan.json").read_text())
    variant.update(id="new.independent", name="第三方改稿")
    skin = variant["contributes"]["skin"]
    skin["layout"]["navigation"] = ["sidebar", "tabs"]
    skin["geometry"].update(sidebarWidth=224, rowRadius=10, previewInset=6)
    skin["light"]["navigation"] = {"background": "#D6EBE5", "ink": "#174F43", "muted": "#355F53"}
    skin["banner"] = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 260 92"><rect width="260" height="92" fill="#235649"/><circle cx="196" cy="36" r="22" fill="#E4EBC8"/><path d="M0 70L76 32L149 77L212 51L260 72V92H0Z" fill="#73A18D"/></svg>'
    (fixtures / "variant.json").write_text(json.dumps(variant, ensure_ascii=False))
    profile = root / "skin-profile"
    for name in ("qingyu", "yehang", "zhuxu"):
        shutil.copy2(ROOT / "plugins/skins" / f"{name}.json", fixtures / f"{name}.json")
    # ID 在编译完成后生成，防止渲染和安装依赖已知的样包名称。
    for source, target in (("tide", "composition"), ("inkstone", "tree"), ("items", "items"), ("collections", "collections"), ("canvas", "canvas"), ("workspace", "workspace"), ("surfaces", "surfaces"), ("arc", "arc"), ("finder", "finder"), ("explorer", "explorer")):
        custom = json.loads((ROOT / f"examples/skins/{source}.json").read_text())
        custom["id"] = "external." + os.urandom(8).hex()
        (fixtures / f"{target}.json").write_text(json.dumps(custom, ensure_ascii=False))
    original = json.loads((ROOT / "plugins/skins/default.json").read_text())
    original.update(id="external." + os.urandom(8).hex(), name="编译后改名的原版副本")
    (fixtures / "original.json").write_text(json.dumps(original, ensure_ascii=False))
    # 不编译额外宿主，在同一进程安装镜像结构、原位更新、拒绝不兼容的更新。
    mirror = json.loads((fixtures / "zhuxu.json").read_text())
    mirror.update(id="external.mirror", name="镜像布局验证")
    layout = mirror["contributes"]["skin"]["layout"]
    for name, side, version, schema in (
        ("mirror", "right", "1.0.0", 1),
        ("update", "left", "1.1.0", 1),
        ("unsupported", "right", "2.0.0", 2),
    ):
        layout["mainSide"] = side
        mirror.update(version=version, schemaVersion=schema)
        (fixtures / f"{name}.json").write_text(json.dumps(mirror, ensure_ascii=False))
    bundled = root / "Resources/Plugins/Skins"
    bundled.mkdir(parents=True)
    for name in ("mulan", "qingyu", "yehang", "zhuxu"):
        shutil.copy2(ROOT / "plugins/skins" / f"{name}.json", bundled)
    smoke(root, root / "inspector-profile", "skin-inspector")
    smoke(root, root / "scene-profile", "skin-scenes")
    draft = next(fixtures.glob("*-draft.json"), None)
    if draft:
        raise RuntimeError(f"skin-scenes wrote a draft into the source fixtures: {draft.name}")
    smoke(root, root / "scene-profile", "skin-scenes-reload")
    smoke(root, profile, "skins")
    smoke(root, profile, "skins-reload")


def recovery(root):
    profile = root / "plugin-startup-fixture"
    path = seed(profile, {"mode": "dark", "menuPlugins": {}})
    before = read_settings(path)
    smoke(root, profile, "plugin-startup-cancel")
    if read_settings(path) != before or list(profile.glob("*.v*-backup-*")):
        raise RuntimeError("Cancel changed the fixture or created a backup")
    smoke(root, profile, "plugin-startup-repair")
    backups = list(profile.glob("*.v1-backup-*.sqlite3"))
    if (read_settings(path) != (1, 8, {"mode": "dark"}) or len(backups) != 1
            or read_settings(backups[0]) != before):
        raise RuntimeError("Unexpected repair result or backup")
    smoke(root, profile, "plugin-bulk")
    smoke(root, profile, "plugin-bulk-reload")


@contextmanager
def run_directory(output):
    if not output:
        with tempfile.TemporaryDirectory(prefix="aether-plugin-ui-") as directory:
            yield Path(directory).resolve()
        return

    root = output.resolve()
    root.mkdir()
    bins = root / "MacOS"
    try:
        yield root
    finally:
        # 所有重启场景结束后只回收本次构建副本，保留失败现场与验收证据。
        if not root.is_symlink() and not bins.is_symlink() and bins.is_dir():
            for name in TEST_BINARIES:
                (bins / name).unlink(missing_ok=True)
            if not any(bins.iterdir()):
                bins.rmdir()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    samples = parser.add_mutually_exclusive_group()
    samples.add_argument("--collection", type=Path, help="按 .aether-set 成员验证取消和整组安装；仅使用可信样包，测试会确认安装")
    samples.add_argument("--rename-package", type=Path, help="只验证仓库外构建的批量改名示例")
    samples.add_argument("--view-package", type=Path, help="验证携带整理进度分组的改名示例")
    samples.add_argument("--directory-package", type=Path, help="验证 ZIP 组件的只读目录与表格回退")
    samples.add_argument("--skin-directory", type=Path, help="从目录读取 mulan.json，在隔离副本上验证结构、主题、热改及重启回退")
    samples.add_argument("--icon-package", type=Path, help="验证外部岚彩图标 JSON 与选择、双结构及重启回退")
    samples.add_argument("--mouse-history", action="store_true", help="验证两套皮肤的鼠标侧键、标准路径历史与分栏隔离")
    parser.add_argument("--output", type=Path, help="保留报告与截图到新的独立目录")
    args = parser.parse_args()
    if sys.platform != "darwin":
        raise SystemExit("Requires macOS with an active, independent built-in display")
    with run_directory(args.output) as root:
        if args.mouse_history:
            build(root, official=False)
            smoke(root, root / "mouse-profile", "mouse-history")
            return
        if args.skin_directory:
            check_skin_boundaries()
            build(root, official=False)
            skins(root, args.skin_directory.resolve())
            return
        if args.icon_package:
            build(root, official=False)
            shutil.copy2(args.icon_package, root / "icons.json")
            shutil.copy2(ROOT / "plugins/skins/mulan.json", root / "icon-skin.json")
            profile = root / "icon-profile"
            smoke(root, profile, "icon-lan")
            smoke(root, profile, "icon-lan-reload")
            return
        for package, name, scenario in ((args.rename_package, "rename", "plugin-rename"),
                                        (args.view_package, "view", "plugin-file-view"),
                                        (args.directory_package, "directory", "plugin-directory")):
            if not package:
                continue
            shutil.copy2(package, root / f"{name}.aether-plugin")
            build(root, official=False)
            smoke(root, root / name, scenario)
            return
        build(root)
        if args.collection:
            shutil.copy2(args.collection, root / "studio.aether-set")
            smoke(root, root / "discover", "plugin-discovery")
            return
        smoke(root, root / "discover", "plugin-discovery")
        shutil.copy2(root / "Resources/Plugins/archive-preview.aether-plugin", root / "directory.aether-plugin")
        smoke(root, root / "directory", "plugin-directory")
        recovery(root)
        smoke(root, root / "fresh", "plugin-official")
        composition(root)
        seed(root / "legacy", {"toolbarLayout": {"order": [], "hidden": []}})
        smoke(root, root / "legacy", "plugin-official", "legacy")
        smoke(root, root / "rows", "plugin-rows")
        smoke(root, root / "rows", "plugin-rows-reload")
        smoke(root, root / "codec", "plugin-ai-codec")


if __name__ == "__main__":
    main()
