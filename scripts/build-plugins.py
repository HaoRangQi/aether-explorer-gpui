"""使用公开 SDK 与 CLI 构建可独立安装的官方功能包。"""
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def run(*arguments):
    subprocess.run(arguments, cwd=ROOT, check=True)


def main():
    run("cargo", "build", "-p", "aether-plugin-cli", "--locked")
    tool = ROOT / "target/debug" / ("aether-plugin.exe" if __import__("os").name == "nt" else "aether-plugin")
    output = ROOT / "plugins/code"
    output.mkdir(parents=True, exist_ok=True)
    for example, package in [("checksum", "checksum"), ("data-preview", "data-preview")]:
        project = ROOT / f"examples/plugin-{example}"
        run("cargo", "component", "build", "--release", "--locked", "--manifest-path", str(project / "Cargo.toml"))
        with tempfile.TemporaryDirectory(prefix="aether-plugin-package-") as temporary:
            stage = Path(temporary) / "source"
            stage.mkdir()
            shutil.copy2(project / "aether-plugin.json", stage)
            for name in ["README.md", "LICENSE"]:
                if (project / name).is_file():
                    shutil.copy2(project / name, stage)
            shutil.copy2(project / f"target/wasm32-wasip1/release/aether_plugin_{example.replace('-', '_')}.wasm", stage / "plugin.wasm")
            archive = Path(temporary) / f"{package}.aether-plugin"
            run(str(tool), "pack", str(stage), "--output", str(archive))
            run(str(tool), "validate", str(archive))
            shutil.copy2(archive, output / archive.name)
    print(f"Built optional plugin packages: {output}")


if __name__ == "__main__":
    main()
