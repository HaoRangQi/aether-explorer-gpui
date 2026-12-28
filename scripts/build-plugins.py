"""使用公开 SDK 与 CLI 构建可独立安装的官方功能包。"""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def run(*arguments, env=None):
    subprocess.run(arguments, cwd=ROOT, check=True, env=env)


def load_projects(root=ROOT):
    document = json.loads((root / "plugins/official.json").read_text(encoding="utf-8"))
    entries = document.get("packages", [])
    if document.get("schemaVersion") != 1 or not 1 <= len(entries) <= 16:
        raise ValueError("Invalid official plugin catalog schema or package count")
    projects = []
    ids, files, directories = set(), set(), set()
    for entry in entries:
        name, file = entry["project"], entry["file"]
        if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", name) or not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*\.aether-plugin", file):
            raise ValueError("Unsafe official project or package filename")
        project = root / "examples" / name
        if not (project / "Cargo.toml").is_file() or not (project / "aether-plugin.json").is_file():
            raise ValueError(f"Official plugin source is missing: {name}")
        manifest = json.loads((project / "aether-plugin.json").read_text(encoding="utf-8"))
        package = tomllib.loads((project / "Cargo.toml").read_text(encoding="utf-8"))["package"]
        version = manifest.get("version")
        if (not isinstance(version, str) or version != package.get("version")
                or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][A-Za-z0-9.+-]+)?", version)):
            raise ValueError(f"Invalid or mismatched official plugin version: {name}")
        if manifest["id"] in ids or file in files or name in directories:
            raise ValueError("Duplicate official plugin ID, file or project")
        ids.add(manifest["id"])
        files.add(file)
        directories.add(name)
        projects.append({"project": project, "file": file, "manifest": manifest,
                         "component": package["name"].replace("-", "_") + ".wasm"})
    return projects


def write_catalog(projects, output):
    for entry in projects:
        if not (output / entry["file"]).is_file():
            raise ValueError(f"Built official plugin is missing: {entry['file']}")
    document = {"schemaVersion": 1, "packages": [
        {"file": entry["file"], "manifest": entry["manifest"]} for entry in projects]}
    with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=output, delete=False) as stream:
        temporary = Path(stream.name)
        json.dump(document, stream, ensure_ascii=False, indent=2)
        stream.write("\n")
    temporary.replace(output / "catalog.json")


def build_component(entry, target):
    # cdylib 中间文件不带版本号。切回已缓存版本时，不能让旧 Wasm 配上新清单。
    # 只隔离中间产物，CI 和打包工具仍从同一发行路径取组件。
    intermediates = target / "build-by-version" / entry["manifest"]["version"]
    run("cargo", "component", "build", "--release", "--locked", "--manifest-path",
        str(entry["project"] / "Cargo.toml"),
        env={**os.environ, "CARGO_TARGET_DIR": str(target), "CARGO_BUILD_BUILD_DIR": str(intermediates)})
    return target / "wasm32-wasip1/release" / entry["component"]


def copy_assets(project, stage):
    for name in ("aether-selection.json", "aether-file-view.json", "aether-directory.json"):
        rules = project / "assets" / name
        if rules.is_file():
            (stage / "assets").mkdir(exist_ok=True)
            shutil.copy2(rules, stage / "assets")


def main():
    projects = load_projects()
    run("cargo", "build", "-p", "aether-plugin-cli", "--locked")
    build = ROOT / os.environ.get("CARGO_TARGET_DIR", "target")
    tool = build / "debug" / ("aether-plugin.exe" if os.name == "nt" else "aether-plugin")
    output = ROOT / os.environ.get("AETHER_PLUGIN_OUTPUT", "plugins/code")
    target = build / "plugin-guests"
    output.mkdir(parents=True, exist_ok=True)
    for entry in projects:
        project = entry["project"]
        component = build_component(entry, target)
        with tempfile.TemporaryDirectory(prefix="aether-plugin-package-") as temporary:
            stage = Path(temporary) / "source"
            stage.mkdir()
            shutil.copy2(project / "aether-plugin.json", stage)
            copy_assets(project, stage)
            for name in ["README.md", "LICENSE"]:
                if (project / name).is_file():
                    shutil.copy2(project / name, stage)
            shutil.copy2(component, stage / "plugin.wasm")
            archive = Path(temporary) / entry["file"]
            run(str(tool), "pack", str(stage), "--output", str(archive))
            run(str(tool), "validate", str(archive))
            shutil.copy2(archive, output / archive.name)
    write_catalog(projects, output)
    print(f"Built optional plugin packages: {output}")


if __name__ == "__main__":
    main()
