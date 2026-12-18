"""在仓库外用公开 SDK 构建独立组件，再由真实 Host 验证归档交易。"""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


FIXTURE = Path(__file__).resolve().parent
ROOT = FIXTURE.parents[4]
SDK = Path("sdk/aether-plugin-sdk")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("official_checksum", type=Path, help="Official checksum.aether-plugin")
    args = parser.parse_args()
    official = args.official_checksum.resolve(strict=True)
    build = ROOT / os.environ.get("CARGO_TARGET_DIR", "target")
    cli = build / "debug" / ("aether-plugin.exe" if os.name == "nt" else "aether-plugin")
    subprocess.run(["cargo", "build", "--locked", "-p", "aether-plugin-cli"], cwd=ROOT, check=True)
    with tempfile.TemporaryDirectory(prefix="aether-archive-external-") as temporary:
        outside = Path(temporary)
        project = outside / FIXTURE.relative_to(ROOT)
        shutil.copytree(FIXTURE, project, ignore=shutil.ignore_patterns("target", "__pycache__"))
        shutil.copytree(ROOT / SDK, outside / SDK, ignore=shutil.ignore_patterns("target"))
        guests = build / "plugin-guests"
        for crate, manifest, suffix, features in [
            ("stored-zip", "aether-plugin.json", "", []),
            ("stored-zip", "probes.json", "-probes", ["--features", "probes"]),
            ("checksum-marker", "aether-plugin.json", "", []),
        ]:
            name = f"independent-{crate}"
            subprocess.run(
                ["cargo", "component", "build", "--release", "--locked", "--manifest-path",
                 project / crate / "Cargo.toml", *features],
                cwd=ROOT, check=True, env={**os.environ, "CARGO_TARGET_DIR": str(guests)},
            )
            stage = outside / (name + suffix)
            stage.mkdir()
            shutil.copy2(project / crate / manifest, stage / "aether-plugin.json")
            component = guests / "wasm32-wasip1/release" / (name.replace("-", "_") + ".wasm")
            shutil.copy2(component, stage / "plugin.wasm")
            package = stage.with_suffix(".aether-plugin")
            subprocess.run([cli, "validate", stage], check=True)
            subprocess.run([cli, "pack", stage, "--output", package], check=True)
            subprocess.run([cli, "inspect", package], check=True)
        subprocess.run(
            ["cargo", "test", "--locked", "-p", "aether-plugin-host", "--test", "archive_external",
             "--", "--include-ignored", "--nocapture"],
            cwd=ROOT, check=True,
            env={**os.environ, "AETHER_EXTERNAL_PLUGIN_DIR": str(outside),
                 "AETHER_OFFICIAL_CHECKSUM_PACKAGE": str(official)},
        )


if __name__ == "__main__":
    main()
