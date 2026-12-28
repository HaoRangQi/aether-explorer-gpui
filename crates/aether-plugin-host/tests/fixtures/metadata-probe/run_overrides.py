"""在仓库外构建公开 SDK 组件，以真实 Host 验证命令和预览的独立替代。"""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


FIXTURE = Path(__file__).resolve().parent
ROOT = FIXTURE.parents[4]
SDK = Path("sdk/aether-plugin-sdk")
FLAGS = ["--locked", "--offline", "-j", "3"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("official_dir", type=Path, help="Directory containing data-preview.aether-plugin")
    args = parser.parse_args()
    official = (args.official_dir / "data-preview.aether-plugin").resolve(strict=True)
    build = ROOT / os.environ.get("CARGO_TARGET_DIR", "target")
    cli = build / "debug" / ("aether-plugin.exe" if os.name == "nt" else "aether-plugin")
    subprocess.run(["cargo", "build", *FLAGS, "-p", "aether-plugin-cli"], cwd=ROOT, check=True)
    with tempfile.TemporaryDirectory(prefix="aether-overrides-") as temporary:
        outside = Path(temporary)
        project = outside / FIXTURE.relative_to(ROOT)
        shutil.copy2(ROOT / "rust-toolchain.toml", outside)
        ignore = shutil.ignore_patterns("target", "__pycache__", "bindings.rs")
        shutil.copytree(FIXTURE, project, ignore=ignore)
        shutil.copytree(ROOT / SDK, outside / SDK, ignore=ignore)
        guests = build / "plugin-guests"
        subprocess.run(
            ["cargo", "component", "build", "--release", *FLAGS],
            cwd=project, check=True, env={**os.environ, "CARGO_TARGET_DIR": str(guests)},
        )
        stage = outside / "stage"
        stage.mkdir()
        shutil.copy2(project / "overrides.json", stage / "aether-plugin.json")
        component = guests / "wasm32-wasip1/release/aether_metadata_probe.wasm"
        shutil.copy2(component, stage / "plugin.wasm")
        package = outside / "metadata-overrides.aether-plugin"
        subprocess.run([cli, "validate", stage], check=True)
        subprocess.run([cli, "pack", stage, "--output", package], check=True)
        subprocess.run([cli, "inspect", package], check=True)
        subprocess.run(
            ["cargo", "test", *FLAGS, "-p", "aether-plugin-host", "--test", "overrides_external",
             "--", "--include-ignored"],
            cwd=ROOT, check=True,
            env={**os.environ, "AETHER_OFFICIAL_PLUGIN_DIR": str(official.parent),
                 "AETHER_OVERRIDE_PLUGIN_PACKAGE": str(package)},
        )


if __name__ == "__main__":
    main()
