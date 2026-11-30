#!/usr/bin/env python3
"""Check versioned documentation without network access or third-party packages."""

import json
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit


def markdown_links(text):
    """Read the inline/reference links used here, excluding fenced/inline code."""
    lines = []
    fence = None
    for line in text.splitlines():
        marker = re.match(r"^\s{0,3}(`{3,}|~{3,})", line)
        if marker:
            token = marker.group(1)
            if fence is None:
                fence = token
            elif token[0] == fence[0] and len(token) >= len(fence):
                fence = None
            continue
        if fence is None:
            lines.append(line)
    text = re.sub(r"(`+).*?\1", "", "\n".join(lines))
    # shortcut: supports this repo's simple link destinations; use a Markdown
    # parser if nested parentheses in filenames or multiline links are added.
    pattern = r"\]\(\s*(<[^>]+>|[^\s)]+)|^\s*\[[^\]]+\]:\s*(<[^>]+>|\S+)"
    for match in re.finditer(pattern, text, re.MULTILINE):
        yield (match.group(1) or match.group(2)).strip("<>")


def validate_links(root, tracked):
    errors = []
    for name in sorted(tracked):
        path = Path(name)
        if path.suffix != ".md" or not (
            len(path.parts) == 1 or path.parts[0] == "docs"
            or name == "vendor/gpui-kit-material/AETHER_PATCH.md"
        ):
            continue
        source = root / path
        if not source.is_file():
            errors.append(f"{name}: missing document")
            continue
        for link in markdown_links(source.read_text(encoding="utf-8")):
            url = urlsplit(link)
            if url.scheme or url.netloc or not url.path:
                continue
            target = (source.parent / unquote(url.path)).resolve()
            if not target.is_relative_to(root):
                errors.append(f"{name}: link outside repository: {link}")
                continue
            relative = target.relative_to(root).as_posix()
            if not target.exists():
                errors.append(f"{name}: missing link target: {link}")
            elif relative not in tracked and not (
                target.is_dir() and any(p.startswith(relative + "/") for p in tracked)
            ):
                errors.append(f"{name}: untracked link target: {link}")
    return errors


def validate_evidence(root, tracked):
    errors = []
    prefix = "docs/evidence/"
    manifest_path = prefix + "manifest.json"
    if manifest_path not in tracked:
        return ["evidence manifest is not tracked"]
    try:
        manifest = json.loads((root / manifest_path).read_text(encoding="utf-8"))
        assets = manifest["assets"]
        current = manifest["currentReports"]
        if (manifest["schemaVersion"] != 1 or not isinstance(assets, list)
                or not all(isinstance(p, str) for p in assets)
                or not isinstance(current, list) or not current
                or not all(isinstance(p, str) for p in current)):
            raise ValueError("expected schemaVersion 1, assets and currentReports")
    except (OSError, ValueError, KeyError, TypeError) as error:
        return [f"invalid evidence manifest: {error}"]
    if len(set(assets)) != len(assets):
        errors.append("duplicate evidence asset")
    if not set(current).issubset(assets):
        errors.append("current reports must be retained evidence assets")
    evidence_root = (root / prefix).resolve()
    for name in assets:
        target = (evidence_root / name).resolve()
        if not target.is_relative_to(evidence_root):
            errors.append(f"evidence asset outside directory: {name}")
            continue
        if not target.is_file():
            errors.append(f"missing evidence asset: {name}")
        elif prefix + name not in tracked:
            errors.append(f"untracked evidence asset: {name}")
        elif target.suffix == ".json":
            try:
                json.loads(target.read_text(encoding="utf-8"))
            except ValueError as error:
                errors.append(f"{name}: invalid JSON: {error}")
    retained = {p[len(prefix):] for p in tracked if p.startswith(prefix)}
    for name in sorted(retained - set(assets) - {"manifest.json", ".gitignore"}):
        errors.append(f"retained evidence not in manifest: {name}")
    return errors


def validate_index(root, tracked):
    errors = []
    path = root / "docs/aegis/INDEX.md"
    if not path.is_file():
        return ["missing Aegis index"]
    seen = set()
    for line in path.read_text(encoding="utf-8").splitlines():
        cells = [cell.strip() for cell in line.split("|")]
        if len(cells) != 6 or not re.fullmatch(r"\d{4}-\d{2}-\d{2}", cells[1]):
            continue
        name = cells[3]
        if name in seen:
            errors.append(f"duplicate index path: {name}")
        seen.add(name)
        if not (root / name).is_file():
            errors.append(f"missing index target: {name}")
        elif name not in tracked:
            errors.append(f"untracked index target: {name}")
    return errors


def validate(root):
    root = root.resolve()
    tracked = set(subprocess.check_output(
        ["git", "-C", str(root), "ls-files", "-z"], text=True
    ).split("\0")) - {""}
    return (validate_links(root, tracked) + validate_evidence(root, tracked)
            + validate_index(root, tracked))


if __name__ == "__main__":
    problems = validate(Path(__file__).resolve().parent.parent)
    if problems:
        print("Documentation checks failed:\n" + "\n".join(problems), file=sys.stderr)
        sys.exit(1)
    print("Documentation checks passed: links, retained evidence and Aegis index.")
