"""Regression fixtures for the repository's documentation gate."""

import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest


spec = importlib.util.spec_from_file_location(
    "check_docs", Path(__file__).with_name("check-docs.py")
)
check_docs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check_docs)


class DocumentationChecks(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.git("init", "-q")
        self.write("README.md", "[Status](docs/STATUS.md)\n")
        self.write("docs/STATUS.md", "# Status\n")
        self.write("docs/aegis/INDEX.md", "| Date | Kind | Path | Title |\n")
        self.write("docs/evidence/report.json", '{"passed": true}\n')
        self.write(
            "docs/evidence/manifest.json",
            json.dumps({"schemaVersion": 1, "currentReports": ["report.json"],
                        "assets": ["report.json"]}),
        )
        self.git("add", ".")

    def git(self, *args):
        subprocess.run(["git", "-C", str(self.root), *args], check=True,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def write(self, path, text):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")

    def errors(self):
        return "\n".join(check_docs.validate(self.root))

    def test_valid_repository(self):
        self.assertEqual(self.errors(), "")

    def test_broken_link(self):
        self.write("README.md", "[Missing](docs/missing.md)\n")
        self.assertIn("missing link target", self.errors())

    def test_untracked_link_target(self):
        self.write("README.md", "[Local](docs/local.md)\n")
        self.write("docs/local.md", "Not retained\n")
        self.assertIn("untracked link target", self.errors())

    def test_links_cannot_depend_on_parent_checkout(self):
        self.write("README.md", "[Old source](../old/README.md)\n")
        self.assertIn("outside repository", self.errors())

    def test_code_fences_external_links_and_fragments(self):
        self.write("README.md", """```md
[Example](missing.md)
```
~~~
[Example](another.md)
~~~
`[Example](inline.md)`
[Public](https://example.com) [Section](#section)
![Image](docs/STATUS.md#section)
""")
        self.assertEqual(self.errors(), "")

    def test_reference_links_and_encoded_spaces(self):
        self.write("docs/a b.md", "# File\n")
        self.git("add", "docs/a b.md")
        self.write("README.md", '[Status][s]\n[s]: <docs/a%20b.md> "Title"\n')
        self.assertEqual(self.errors(), "")
        self.write("README.md", "[Broken][s]\n[s]: missing.md\n")
        self.assertIn("missing link target", self.errors())

    def test_missing_manifest_asset(self):
        (self.root / "docs/evidence/report.json").unlink()
        self.assertIn("missing evidence asset", self.errors())

    def test_untracked_manifest_asset(self):
        self.git("rm", "--cached", "docs/evidence/report.json")
        self.assertIn("untracked evidence asset", self.errors())

    def test_manifest_covers_all_retained_evidence(self):
        self.write("docs/evidence/extra.md", "# Evidence\n")
        self.git("add", "docs/evidence/extra.md")
        self.assertIn("not in manifest", self.errors())

    def test_duplicate_index_path(self):
        row = "| 2026-11-30 | work | docs/STATUS.md | Status |\n"
        self.write("docs/aegis/INDEX.md", row + row)
        self.assertIn("duplicate index path", self.errors())

    def test_missing_index_path(self):
        self.write("docs/aegis/INDEX.md",
                   "| 2026-11-30 | work | docs/missing.md | Missing |\n")
        self.assertIn("missing index target", self.errors())

    def test_invalid_json_report(self):
        self.write("docs/evidence/report.json", "{broken")
        self.assertIn("invalid JSON", self.errors())


if __name__ == "__main__":
    unittest.main()
