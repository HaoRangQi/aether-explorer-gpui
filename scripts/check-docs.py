#!/usr/bin/env python3
"""Check versioned documentation without network access or third-party packages."""

import csv
import json
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit


def prose(text):
    """排除示例代码，避免把示例标签和路径当作实际引用。"""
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
    return re.sub(r"(`+).*?\1", "", "\n".join(lines))


def markdown_links(text):
    """读取正文中的 Markdown 链接和项目文档使用的 HTML 资源。"""
    attributes = r"""\s(href|src|srcset)\s*=\s*["']([^"']+)["']"""
    for tag in re.findall(r"<(?:a|img|source)\b[^>]*>", text, re.IGNORECASE):
        for attr, value in re.findall(attributes, tag, re.IGNORECASE):
            if attr.lower() == "srcset":
                for item in value.split(","):
                    if item.strip():
                        yield item.split()[0]
            else:
                yield value
    # shortcut: supports this repo's simple link destinations; use a Markdown
    # parser if nested parentheses in filenames or multiline links are added.
    pattern = r"\]\(\s*(<[^>]+>|[^\s)]+)|^\s*\[[^\]]+\]:\s*(<[^>]+>|\S+)"
    for match in re.finditer(pattern, text, re.MULTILINE):
        yield (match.group(1) or match.group(2)).strip("<>")


def valid_specs(text):
    """仅检查项目规格标记，不解析普通 HTML。"""
    opened = False
    for tag in re.findall(r"</?spec-entry\b[^>]*>", text):
        if tag == "</spec-entry>":
            if not opened:
                return False
            opened = False
        elif opened or not all(re.search(rf'\s{key}="[^"]+"', tag)
                               for key in ("category", "keywords", "date", "source")):
            return False
        else:
            opened = True
    return not opened


def validate_links(root, tracked):
    errors = []
    for name in sorted(tracked):
        path = Path(name)
        if path.suffix != ".md" or (
            path.parts[0] == "vendor" and path.name != "AETHER_PATCH.md"
        ):
            continue
        source = root / path
        if not source.is_file():
            errors.append(f"{name}: missing document")
            continue
        body = prose(source.read_text(encoding="utf-8"))
        if not valid_specs(body):
            errors.append(f"{name}: invalid spec-entry metadata or closing tag")
        for link in markdown_links(body):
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


def validate_release(root, tracked, manifest):
    """对照已发布的归档，不依赖开发分支的 Cargo 版本或在线服务。"""
    if "releaseTag" not in manifest and not any(p.startswith("docs/releases/") for p in tracked):
        return []
    tag = manifest.get("releaseTag")
    build = manifest.get("currentBuild")
    commit = manifest.get("releaseCommit")
    if not (isinstance(tag, str) and re.fullmatch(r"v\d+\.\d+\.\d+(?:-[\w.-]+)?", tag)
            and type(build) is int and build > 0 and isinstance(commit, str)
            and re.fullmatch(r"[0-9a-f]{7,40}", commit)):
        return ["invalid release metadata in evidence manifest"]
    version = tag[1:]
    releases = "https://github.com/HaoRangQi/aether-explorer-gpui/releases"
    page = f"{releases}/tag/{tag}"
    prefix = f"Aether-Explorer-GPUI-{version}"
    dmg = f"{prefix}-build{build}.dmg"
    win = f"{prefix}-windows-x64.zip"
    urls = [f"{releases}/download/{tag}/{name}"
            for name in (dmg, f"{prefix}-build{build}.zip", win)]
    notes = f"releases/{version}.md"
    release_label = [f"]({page})", commit, f"{version} / build {build}"]
    downloads = [*urls, *(url + ".sha256" for url in urls)]
    readme = [*release_label, f"](docs/{notes})", *(f"]({url})" for url in downloads)]
    required = {
        "README.md": readme,
        "README.en.md": readme,
        "docs/STATUS.md": [f"]({page})", f"]({notes})", commit, f"build {build}"],
        f"docs/{notes}": [commit, *(f"]({url})" for url in urls)],
        "site/index.html": [f'href="{url}"' for url in [page, *downloads]],
        "site/i18n/zh-CN.js": [version],
        "site/i18n/en.js": [version],
        "docs/release.md": [*release_label, f"]({notes})"],
    }
    errors = []
    for name, values in required.items():
        path = root / name
        if name not in tracked or not path.is_file():
            errors.append(f"{name}: missing or untracked release entry")
            continue
        text = path.read_text(encoding="utf-8")
        if name.startswith("site/i18n/"):
            text = "\n".join(line for line in text.splitlines() if '"install.body"' in line)
        if any(branch != "develop" for branch in re.findall(r"git clone --branch (\S+)", text)):
            errors.append(f"{name}: development checkout must use develop")
        for value in values:
            # 只对编号检查边界。链接已由括号或引号限定，前后可以是数字或句号。
            pattern = re.escape(value)
            if not value.startswith(("](", 'href="')):
                pattern = rf"(?<![\d.]){pattern}(?![\d.-])"
            if not re.search(pattern, text):
                errors.append(f"{name}: missing release reference: {value}")
    return errors


def validate_coverage(root, tracked, current):
    """历史状态只读；当前对照表必须保留相同的功能与有据可查的来源。"""
    base = "docs/evidence/feature-coverage.csv"
    reports = [name for name in current if re.fullmatch(r"feature-coverage-\d{4}-\d{2}-\d{2}\.csv", name)]
    if base not in tracked and not reports:
        return []
    if len(reports) != 1:
        return ["expected one current feature coverage report"]
    errors = []
    try:
        with (root / base).open(encoding="utf-8", newline="") as stream:
            baseline = [(r["id"], r["feature"], r["current_status"]) for r in csv.DictReader(stream)]
        with (root / "docs/evidence" / reports[0]).open(encoding="utf-8", newline="") as stream:
            rows = list(csv.DictReader(stream, strict=True))
        if [(r["id"], r["feature"], r["previous_status"]) for r in rows] != baseline:
            errors.append(f"{reports[0]}: coverage baseline mismatch")
        for row in rows:
            label = f"{reports[0]}:{row['id']}"
            if (None in row or None in row.values()
                    or not all(row.get(k, "").strip() for k in ("id", "scope", "source_ref"))):
                errors.append(f"{label}: incomplete coverage row")
                continue
            if row["source_status"] not in {"implemented", "partial", "planned", "missing", "excluded"}:
                errors.append(f"{label}: invalid source_status")
            for column in ("source_ref", "existing_evidence"):
                for ref in row[column].split(";"):
                    if ref and (ref not in tracked or not (root / ref).is_file()):
                        errors.append(f"{label}: missing or untracked {column}: {ref}")
    except (OSError, KeyError, csv.Error, ValueError) as error:
        errors.append(f"invalid feature coverage: {error}")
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
        history = manifest.get("historicalReports", [])
        if (manifest["schemaVersion"] != 1 or not isinstance(assets, list)
                or not all(isinstance(p, str) for p in assets)
                or not isinstance(current, list) or not current
                or not isinstance(history, list)
                or not all(isinstance(p, str) for p in current + history)):
            raise ValueError("expected schemaVersion 1, assets and currentReports")
    except (OSError, ValueError, KeyError, TypeError) as error:
        return [f"invalid evidence manifest: {error}"]
    if len(set(assets)) != len(assets):
        errors.append("duplicate evidence asset")
    for name in sorted(set(current).intersection(history)):
        errors.append(f"evidence report is both current and historical: {name}")
    for key, reports in (("currentReports", current), ("historicalReports", history)):
        if len(set(reports)) != len(reports):
            errors.append(f"duplicate {key} entry")
        if not set(reports).issubset(assets):
            errors.append(f"{key} must be retained evidence assets")
    errors.extend(validate_release(root, tracked, manifest))
    errors.extend(validate_coverage(root, tracked, current))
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
    for name in sorted(tracked - seen):
        if name.startswith("docs/aegis/") and name.count("/") > 2 and name.endswith(".md"):
            errors.append(f"document not in Aegis index: {name}")
    return errors


# 内置指南标题、中英文手册章节、三个入口都应保留的操作或限制。
GUIDE_TASKS = (
    ("从文件窗口直达设置", "从文件窗口直达设置", "Jump to settings from Files",
     ("⌘F", "⌘K", "s::", "s：：", "set:", "Enter", "Esc")),
    ("鼠标侧键", "用鼠标侧键前后浏览", "Navigate with mouse side buttons", ()),
    ("插件批量改名与分组", "用插件批量改名", "Batch rename with a plugin", ("sorted-", "500")),
    ("不解压浏览 ZIP", "不解压浏览 ZIP", "Browse a ZIP without extracting", ("⌘F", "Enter")),
    ("代码预览与高亮", "查序号、筛历史和预览代码", "Number rows, filter history and preview code",
     ("⌘I", "8 KiB")),
)


def validate_guides(root, tracked):
    source = "crates/aether-gpui/src/views/settings/guide/content.rs"
    manuals = ("docs/usage.md", "docs/usage.en.md")
    missing = [f"missing or untracked guide: {path}" for path in (source, *manuals)
               if path not in tracked or not (root / path).is_file()]
    if missing:
        return missing
    # 只读当前指南的四元组；正文限定到对应章节，避免其他章节的快捷键掩盖遗漏。
    string = r'"((?:[^"\\]|\\.)*)"'
    row = r"\(\s*" + r"\s*,\s*".join([string] * 4) + r"\s*,?\s*\)"
    entries = {}
    errors = []
    for title, en_title, zh, en in re.findall(row, (root / source).read_text(encoding="utf-8")):
        if not all(value.strip() for value in (title, en_title, zh, en)) or title in entries:
            errors.append(f"blank or duplicate guide entry: {title}")
        entries[title] = (zh, en)
    sections = []
    for path in manuals:
        body = (root / path).read_text(encoding="utf-8")
        sections.append(dict(re.findall(r"^#{2,3} ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", body, re.M | re.S)))
    for title, zh, en, tokens in GUIDE_TASKS:
        if title not in entries:
            errors.append(f"missing in-app guide entry: {title}")
            continue
        for i, heading in enumerate((zh + "（开发分支）", en + " (development branch)")):
            section = sections[i].get(heading, "")
            if not section.strip():
                errors.append(f"{manuals[i]}: missing or empty section: {heading}")
            for path, body in ((source, entries[title][i]), (manuals[i], section)):
                for token in tokens:
                    if token not in body:
                        errors.append(f"{path}: {title} missing {token}")
    return errors


def validate(root):
    root = root.resolve()
    tracked = set(subprocess.check_output(
        ["git", "-C", str(root), "ls-files", "-z"], text=True
    ).split("\0")) - {""}
    return (validate_links(root, tracked) + validate_evidence(root, tracked)
            + validate_index(root, tracked) + validate_guides(root, tracked))


if __name__ == "__main__":
    problems = validate(Path(__file__).resolve().parent.parent)
    if problems:
        print("Documentation checks failed:\n" + "\n".join(problems), file=sys.stderr)
        sys.exit(1)
    print("Documentation checks passed: links, specs, guides, release, evidence, coverage and Aegis index.")
