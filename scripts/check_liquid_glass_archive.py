#!/usr/bin/env python3
"""Verify the lgp archive by restoring it without the original branch."""

import json
from pathlib import Path
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parent.parent
ARCHIVE = ROOT / "docs/research/liquid-glass/archive"


def git(repo, *args):
    return subprocess.check_output(
        ["git", "-C", str(repo), *map(str, args)], stderr=subprocess.PIPE
    )


def main():
    inventory = json.loads((ARCHIVE / "inventory.json").read_text())
    base, source = inventory["base"], inventory["source"]
    bundle = ROOT / inventory["bundle"]
    git(ROOT, "merge-base", "--is-ancestor", base, "HEAD")
    git(ROOT, "bundle", "verify", bundle)
    with tempfile.TemporaryDirectory(prefix="aether-glass-archive-") as directory:
        # 仅提供共同基线；恢复过程不读取 lgp 分支或原工作区。
        git(ROOT, "init", "--bare", "--initial-branch=archive-check", directory)
        git(directory, "fetch", "--no-tags", ROOT, base)
        git(directory, "fetch", "--no-tags", bundle,
            "refs/heads/HaoRangQi/lgp:refs/heads/restored")
        restored = git(directory, "rev-parse", "refs/heads/restored").decode().strip()
        if restored != source:
            raise ValueError("restored source commit differs from inventory")
        commits = git(directory, "rev-list", "--reverse", f"{base}..{source}")
        if commits.decode().splitlines() != [c["commit"] for c in inventory["commits"]]:
            raise ValueError("archive does not preserve the complete commit sequence")
        actual = [line.split("\t") for line in git(
            directory, "diff", "--name-status", base, source
        ).decode().splitlines()]
        expected = [[f["sourceStatus"], f["path"]] for f in inventory["files"]]
        if actual != expected:
            raise ValueError("source changes are missing from the file inventory")
        counts = {}
        for item in inventory["files"]:
            path, disposition = item["path"], item["disposition"]
            counts[disposition] = counts.get(disposition, 0) + 1
            original = git(directory, "show", f"{source}:{path}")
            if disposition == "preserved-verbatim":
                if (ROOT / item["destination"]).read_bytes() != original:
                    raise ValueError(f"imported research differs from source: {path}")
            elif disposition in ("integrated-adapted", "merged-index"):
                if not (ROOT / item["destination"]).is_file():
                    raise ValueError(f"missing integration destination: {path}")
            elif disposition != "archive-only":
                raise ValueError(f"unknown disposition: {disposition}")
    print(json.dumps({
        "passed": True,
        "source": source,
        "commitsRestored": len(inventory["commits"]),
        "filesAccountedFor": len(inventory["files"]),
        "dispositions": counts,
        "restoreInput": "common baseline and bundle only",
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
