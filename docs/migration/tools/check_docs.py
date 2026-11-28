#!/usr/bin/env python3
"""Validate this migration document package; never run either application."""
from __future__ import annotations

import csv
import json
import re
import sqlite3
import sys
from collections import Counter
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[1]
errors: list[str] = []
notes: list[str] = []


def require(condition: bool, message: str) -> None:
    if not condition:
        errors.append(message)


def read_csv(name: str) -> list[dict[str, str]]:
    with (ROOT / "inventories" / name).open(encoding="utf-8", newline="") as stream:
        rows = list(csv.DictReader(stream))
    for n, row in enumerate(rows, 2):
        require(None not in row and None not in row.values(), f"{name}:{n}: malformed row")
    return rows


def main() -> int:
    markdown = sorted(ROOT.rglob("*.md"))
    for file in markdown:
        text = file.read_text(encoding="utf-8")
        fences = re.findall(r"^\s*```", text, re.M)
        require(len(fences) % 2 == 0, f"{file.relative_to(ROOT)}: unbalanced fences")
        for target in re.findall(r"\[[^\]]*\]\(([^)]+)\)", text):
            target = target.strip("<>")
            if target.startswith(("https:", "http:", "mailto:", "#")):
                continue
            path = unquote(target.split("#", 1)[0])
            if not path:
                continue
            resolved = (file.parent / path).resolve()
            require(resolved.exists(), f"{file.relative_to(ROOT)}: missing link {target}")
            try:
                resolved.relative_to(ROOT)
            except ValueError:
                notes.append(f"external local reference: {file.relative_to(ROOT)} -> {path}")

    index = json.loads((ROOT / "tasks/index.json").read_text())
    tasks = index["tasks"]
    ids = [t["id"] for t in tasks]
    require(len(ids) == len(set(ids)), "duplicate task IDs")
    actual_headers: dict[str, str] = {}
    for file in (ROOT / "tasks").glob("*.md"):
        for task_id in re.findall(r"^## ([SCUPVI]\d{2}) · ", file.read_text(), re.M):
            require(task_id not in actual_headers, f"duplicate task header {task_id}")
            actual_headers[task_id] = str(file.relative_to(ROOT))
    require(set(ids) == set(actual_headers), "index does not cover exact task headers")
    for task in tasks:
        task_id = task["id"]
        require(task["status"] in {"not_started", "in_progress", "blocked", "done"}, f"bad status {task_id}")
        require(actual_headers.get(task_id) == task["document"], f"wrong task document {task_id}")
        require(task["evidence"] == f"docs/evidence/{task_id}.md", f"evidence path drift {task_id}")
        for dependency in task["depends_on"]:
            require(dependency in ids and dependency != task_id, f"bad dependency {task_id}->{dependency}")
    remaining = {t["id"]: set(t["depends_on"]) for t in tasks}
    visited: set[str] = set()
    while remaining:
        ready = {key for key, deps in remaining.items() if deps <= visited}
        if not ready:
            errors.append("task dependency cycle or missing dependency: " + ", ".join(sorted(remaining)))
            break
        visited.update(ready)
        for key in ready:
            remaining.pop(key)
    order = index["recommended_order"]
    require(set(order) == set(ids) and len(order) == len(ids), "recommended order missing/duplicates")
    earlier: set[str] = set()
    by_id = {t["id"]: t for t in tasks}
    for task_id in order:
        require(set(by_id[task_id]["depends_on"]) <= earlier, f"order violates dependency: {task_id}")
        earlier.add(task_id)

    commands = read_csv("commands.csv")
    require(len(commands) == 78, "command inventory must have 78 baseline commands")
    require(len({r["command"] for r in commands}) == len(commands), "duplicate command name")
    groups = {"BASELINE", "CORE", "IMPORT", "UI", "PLATFORM", "PERFORMANCE", "RELEASE"}
    for row in commands:
        require(bool(row["source"] and row["target_module"] and row["action"]), f"incomplete command {row['command']}")
        require(row["acceptance_id"] in groups | set(ids), f"unknown command acceptance {row['command']}")

    features = read_csv("features.csv")
    feature_ids = [row["id"] for row in features]
    require(len(feature_ids) == 170 and len(set(feature_ids)) == 170, "feature inventory must have 170 unique baseline IDs")
    detail_headers: list[str] = []
    details: dict[str, str] = {}
    for file in (ROOT / "features").glob("*.md"):
        for match in re.finditer(r"^## (F\d{3}) · ([^\n]+)\n([\s\S]*?)(?=^## F\d{3} · |\Z)", file.read_text(), re.M):
            detail_headers.append(match[1])
            details[match[1]] = str(file.relative_to(ROOT))
            require(len(match[3].strip()) >= 450, f"feature dossier too thin: {match[1]}")
    require(set(detail_headers) == set(feature_ids), "feature dossiers do not cover all baseline IDs")
    require(all(count == 1 for count in Counter(detail_headers).values()), "duplicate feature dossiers")
    for row in features:
        require(row["current_status"] in {"implemented", "partial", "known_bug", "planned", "excluded"}, f"bad feature status {row['id']}")
        task_id = row["task_id"]
        if task_id and task_id != "—":
            require(task_id in ids, f"unknown feature task {row['id']}:{task_id}")
        require(bool(row["migration_action"] and row["source"]), f"missing feature scope {row['id']}")

    fields = read_csv("settings-fields.csv")
    require(len(fields) == 60 and len({r["field"] for r in fields}) == 60, "settings must cover 60 unique top-level fields")
    for row in fields:
        require(all(row.values()), f"empty settings mapping field: {row['field']}")
    sources = read_csv("sources.csv")
    tests = read_csv("tests.csv")
    require(len(sources) == 141, "source inventory count differs from baseline 141")
    require(len(tests) == 32, "test file inventory differs from baseline 32")

    # These are our documentation reference inputs, not target application code.
    for file in (ROOT / "fixtures").rglob("*.json"):
        json.loads(file.read_text(encoding="utf-8"))
    schema = (ROOT / "references/schema-v1.sql").read_text()
    db = sqlite3.connect(":memory:")
    try:
        db.executescript(schema)
        require(db.execute("PRAGMA user_version").fetchone()[0] == 1, "schema version is not 1")
        require(db.execute("PRAGMA integrity_check").fetchone()[0] == "ok", "reference schema integrity failed")
        tables = {row[0] for row in db.execute("SELECT name FROM sqlite_master WHERE type='table'")}
        require(len(tables) == 9, "reference schema must contain 9 tables")
        require(db.execute("PRAGMA foreign_keys").fetchone()[0] == 1, "foreign keys not enabled")
    finally:
        db.close()

    if errors:
        for error in errors:
            print("ERROR:", error)
        print(f"FAILED: {len(errors)} documentation errors")
        return 1
    print(f"PASS: {len(markdown)} Markdown files; {len(tasks)} acyclic tasks; 170 feature dossiers; 78 commands; 60 settings; 141 sources; 32 test files; reference JSON/SQLite parsed.")
    for note in notes:
        print("NOTE:", note)
    print("No application build, GUI test, network probe, or migration was performed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
