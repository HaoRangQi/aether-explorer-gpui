"""macOS 离线回归：使用本次构建的隐藏内屏测试窗口、独立目录和真实插件。"""
from contextlib import closing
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
        if artifact.get("executable") and artifact["target"]["name"] in ("aether-gpui", "aether-plugin-host"):
            shutil.copy2(artifact["executable"], bins / artifact["target"]["name"])
    if not official:
        return
    packages = root / "Resources/Plugins"
    subprocess.run([sys.executable, "-B", "scripts/build-plugins.py"], check=True, cwd=ROOT,
                   env=dict(env, AETHER_PLUGIN_OUTPUT=str(packages)))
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
    if scenario in COMPOSITION or scenario in ("plugin-rename", "plugin-file-view", "plugin-directory"):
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    samples = parser.add_mutually_exclusive_group()
    samples.add_argument("--rename-package", type=Path, help="只验证仓库外构建的批量改名示例")
    samples.add_argument("--view-package", type=Path, help="验证携带整理进度分组的改名示例")
    samples.add_argument("--directory-package", type=Path, help="验证 ZIP 组件的只读目录与表格回退")
    args = parser.parse_args()
    if sys.platform != "darwin":
        raise SystemExit("Requires macOS with an active, independent built-in display")
    with tempfile.TemporaryDirectory(prefix="aether-plugin-ui-") as directory:
        root = Path(directory).resolve()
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
