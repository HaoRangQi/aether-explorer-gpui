"""一次性预览构建即使中断也不应污染已有缓存。"""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class PreviewBuild(unittest.TestCase):
    def test_failed_preview_removes_only_its_own_build_directory(self):
        with tempfile.TemporaryDirectory(prefix="aether preview ") as folder:
            root = Path(folder)
            previous = root / "target"
            previous.mkdir()
            stub = root / "python3"
            stub.write_text("""#!/bin/sh
set -eu
test "$1" = scripts/build-plugins.py
test "$CARGO_INCREMENTAL" = 0
test "$CARGO_PROFILE_DEV_DEBUG" = 0
test "$CARGO_TARGET_DIR" != "$TMPDIR/target"
test "$AETHER_PLUGIN_OUTPUT" = "${CARGO_TARGET_DIR%/build}/plugins"
mkdir "$CARGO_TARGET_DIR" "$AETHER_PLUGIN_OUTPUT"
printf %s "$CARGO_TARGET_DIR" > "$TMPDIR/created"
exit 29
""")
            stub.chmod(0o755)
            env = dict(os.environ, PATH=folder + os.pathsep + os.environ["PATH"],
                       TMPDIR=folder, CARGO_TARGET_DIR=str(previous), AETHER_UNIVERSAL="1",
                       AETHER_OUTPUT_DIR=str(root / "out"))
            result = subprocess.run([Path(__file__).with_name("build-app.sh"), "--preview"], env=env)
            self.assertEqual(result.returncode, 29)
            temporary = Path((root / "created").read_text()).parent
            self.assertEqual(temporary.parent, root)
            self.assertFalse(temporary.exists())
            self.assertTrue(previous.is_dir())
