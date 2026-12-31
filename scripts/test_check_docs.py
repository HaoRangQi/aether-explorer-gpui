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
        self.guide = "crates/aether-gpui/src/views/settings/guide/content.rs"
        rows, chinese, english = [], [], []
        for title, zh, en, tokens in check_docs.GUIDE_TASKS:
            body = "Example " + " ".join(tokens)
            rows.append(f'("{title}", "{en}", "{body}", "{body}"),')
            chinese.append(f"## {zh}（开发分支）\n{body}\n")
            english.append(f"## {en} (development branch)\n{body}\n")
        self.write(self.guide, "\n".join(rows))
        self.write("docs/usage.md", "\n".join(chinese))
        self.write("docs/usage.en.md", "\n".join(english))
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

    def test_missing_in_app_topic(self):
        self.write(self.guide, "")
        self.assertIn("missing in-app guide entry", self.errors())

    def test_untracked_manual(self):
        self.git("rm", "--cached", "docs/usage.en.md")
        self.assertIn("missing or untracked guide", self.errors())

    def test_duplicate_guide_titles(self):
        rows = (self.root / self.guide).read_text()
        self.write(self.guide, rows + rows)
        self.assertIn("blank or duplicate guide entry", self.errors())

    def test_missing_translation_step(self):
        rows = (self.root / self.guide).read_text()
        self.write(self.guide, rows.replace("8 KiB", "", 1))
        self.assertIn("missing 8 KiB", self.errors())

    def test_keywords_must_be_in_the_matching_manual_section(self):
        manual = (self.root / "docs/usage.en.md").read_text()
        self.write("docs/usage.en.md", manual.replace("s::", "") + "\ns::")
        self.assertIn("docs/usage.en.md: 从文件窗口直达设置 missing s::", self.errors())

    def test_manual_heading_needs_instructions(self):
        manual = (self.root / "docs/usage.md").read_text()
        self.write("docs/usage.md", manual.replace("Example \n", "\n"))
        self.assertIn("missing or empty section", self.errors())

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

    def test_project_html_and_markdown_links(self):
        for prefix in ('sdk', 'examples', 'plugins', 'crates', 'vendor/gpui-fast-apple'):
            name = prefix + '/AETHER_PATCH.md'
            self.write(name, '[Missing](missing.md)\n')
            self.git('add', name)
        self.write('README.md', """<picture><source srcset="docs/STATUS.md 1x, missing.png 2x">
<img src='other.png'></picture><a href="link.md">Link</a>
```html
<img src="example.png">
```
""")
        errors = self.errors()
        self.assertEqual(errors.count('missing link target'), 8, errors)
        self.assertNotIn('example.png', errors)

    def test_image_fallback_does_not_hide_missing_srcset(self):
        self.write('README.md', '<img src="docs/STATUS.md" srcset="missing.png 2x">')
        self.assertIn('missing link target: missing.png', self.errors())

    def test_spec_record_requires_metadata_and_closing_tag(self):
        self.write('docs/STATUS.md', '<spec-entry category="arch">\nDecision\n')
        self.assertIn('invalid spec-entry', self.errors())
        self.write('docs/STATUS.md', '<spec-entry category="arch" keywords="ui" '
                   'date="2026-12-25" source="README.md">\nDecision\n</spec-entry>\n')
        self.assertEqual(self.errors(), '')

    def test_missing_aegis_document_in_index(self):
        name = 'docs/aegis/work/example/review.md'
        self.write(name, '# Review\n')
        self.git('add', name)
        self.assertIn('not in Aegis index', self.errors())

    def update_manifest(self, **fields):
        name = 'docs/evidence/manifest.json'
        manifest = json.loads((self.root / name).read_text(encoding='utf-8'))
        self.write(name, json.dumps({**manifest, **fields}))

    def test_evidence_report_groups(self):
        self.update_manifest(currentReports=['report.json', 'report.json'],
                             historicalReports=['missing.json'])
        errors = self.errors()
        self.assertIn('duplicate currentReports', errors)
        self.assertIn('historicalReports', errors)
        self.update_manifest(historicalReports=None)
        self.assertIn('invalid evidence manifest', self.errors())

    def test_historical_reports_cannot_also_be_current(self):
        self.update_manifest(historicalReports=['report.json'])
        self.assertIn('both current and historical: report.json', self.errors())

    def release_fixture(self):
        base = 'https://github.com/HaoRangQi/aether-explorer-gpui/releases'
        tag = base + '/tag/v2.0.0'
        dmg = 'Aether-Explorer-GPUI-2.0.0-build7.dmg'
        win = 'Aether-Explorer-GPUI-2.0.0-windows-x64.zip'
        packages = [dmg, dmg.replace('.dmg', '.zip'), win]
        urls = [base + '/download/v2.0.0/' + name for name in packages]
        self.update_manifest(releaseTag='v2.0.0', currentBuild=7, releaseCommit='abcdef1')
        self.write('docs/releases/2.0.0.md', 'abcdef1\n' + '\n'.join(f'[file]({url})' for url in urls))
        notes = '[Notes](releases/2.0.0.md) abcdef1'
        self.write('docs/STATUS.md', f'[Release]({tag}) {notes} build 7')
        downloads = '\n'.join(f'[Download]({url}) [SHA-256]({url}.sha256)' for url in urls)
        for name in ['README.md', 'README.en.md']:
            self.write(name, f'[Release]({tag}) {dmg}.sha256 {win} 2.0.0 / build 7 '
                       f'[Notes](docs/releases/2.0.0.md). abcdef1\n{downloads}')
        self.write('docs/release.md', f'[Release]({tag}) {notes} 2.0.0 / build 7\ngit clone --branch develop repo')
        self.write('site/index.html', '\n'.join(f'<a href="{url}">File</a>'
                   for url in [tag, *urls, *(url + '.sha256' for url in urls)]))
        for locale in ('zh-CN', 'en'):
            self.write(f'site/i18n/{locale}.js', '"install.body": "Preview 2.0.0"')
        self.git('add', 'README.md', 'README.en.md', 'docs', 'site')

    def test_release_independent_of_development_version(self):
        self.release_fixture()
        self.write('Cargo.toml', 'version = "3.0.0"')
        self.assertEqual(self.errors(), '')

    def test_readme_packages_and_checksums_must_link_to_the_published_tag(self):
        self.release_fixture()
        for name, suffix in [('README.md', 'build7.zip'),
                             ('README.en.md', 'windows-x64.zip.sha256')]:
            path = self.root / name
            text = path.read_text(encoding='utf-8')
            url = next(link for link in check_docs.markdown_links(text)
                       if link.endswith(suffix))
            stale = url.replace('/v2.0.0/', '/v1.0.0/')
            self.write(name, text.replace(f']({url})', f']({stale})'))
            self.assertIn(f'{name}: missing release reference: ]({url})', self.errors())
            self.write(name, text)

    def test_valid_old_notes_and_wrong_source_do_not_match_release(self):
        self.release_fixture()
        self.write('docs/releases/1.0.0.md', '# Prior release')
        self.git('add', 'docs/releases/1.0.0.md')
        for name, old, new in [('README.md', 'abcdef1', '1234567'),
                               ('README.en.md', 'releases/2.0.0.md', 'releases/1.0.0.md')]:
            content = (self.root / name).read_text(encoding='utf-8')
            self.write(name, content.replace(old, new))
        errors = self.errors()
        for name in ['README.md', 'README.en.md']:
            self.assertIn(f'{name}: missing release reference', errors)

    def test_release_catches_drift_across_entry_points(self):
        self.release_fixture()
        self.write('README.en.md', 'old build')
        self.write('docs/release.md', 'git clone --branch plugins repo')
        self.write('site/index.html', '<a href="old.zip">Download</a>')
        self.write('site/i18n/zh-CN.js', '"install.body": "Preview 1.0.0"')
        self.update_manifest(releaseCommit='aaa0000')
        errors = self.errors()
        for name in ['README.en.md', 'docs/release.md', 'site/index.html',
                     'site/i18n/zh-CN.js', 'docs/releases/2.0.0.md', 'docs/STATUS.md']:
            self.assertIn(name, errors)

    def test_release_requires_valid_manifest_and_tracked_targets(self):
        self.release_fixture()
        self.update_manifest(currentBuild=True, releaseTag='../bad')
        self.assertIn('invalid release metadata', self.errors())
        self.update_manifest(currentBuild=7, releaseTag='v2.0.0')
        self.git('rm', '--cached', 'site/index.html')
        self.assertIn('site/index.html', self.errors())

    def test_coverage_preserves_history_and_checks_sources(self):
        old, new = 'feature-coverage.csv', 'feature-coverage-2026-12-25.csv'
        self.update_manifest(assets=['report.json', old, new], currentReports=[new])
        self.write('docs/evidence/' + old, 'id,feature,current_status\nF001,Open,partial\n')
        columns = 'id,feature,previous_status,source_status,source_ref,existing_evidence,scope\n'
        path = 'docs/evidence/' + new
        self.write(path, columns + 'F001,Open,partial,implemented,README.md,,Source only\n')
        self.git('add', 'docs/evidence')
        self.assertEqual(self.errors(), '')
        self.write(path, columns + 'F001,Open,missing,passed,local.rs,,Reviewed\n' * 2)
        errors = self.errors()
        for message in ['coverage baseline', 'source_status', 'local.rs']:
            self.assertIn(message, errors)
        self.write(path, columns)
        self.assertIn('coverage baseline', self.errors())

    def test_release_rejects_near_matches(self):
        self.release_fixture()
        status = (self.root / 'docs/STATUS.md').read_text(encoding='utf-8')
        self.write('docs/STATUS.md', status.replace('build 7', 'build 70'))
        self.write("site/i18n/en.js", '"install.body": "Preview 12.0.0"')
        errors = self.errors()
        self.assertIn("docs/STATUS.md", errors)
        self.assertIn("site/i18n/en.js", errors)

    def test_nested_specs_are_not_independent_records(self):
        start = '<spec-entry category="arch" keywords="db" date="2026-12-25" source="file">'
        self.assertFalse(check_docs.valid_specs(start * 2 + "</spec-entry>" * 2))
        self.assertFalse(check_docs.valid_specs("</spec-entry>"))
        self.assertFalse(check_docs.valid_specs(start))
        self.assertTrue(check_docs.valid_specs((start + "</spec-entry>\n") * 2))

    def test_missing_current_coverage(self):
        self.write("docs/evidence/feature-coverage.csv", "id,feature,current_status\n")
        self.git("add", "docs/evidence/feature-coverage.csv")
        self.assertIn("one current feature coverage", self.errors())

    def test_missing_coverage_columns(self):
        old, new = "feature-coverage.csv", "feature-coverage-2026-12-25.csv"
        self.update_manifest(assets=["report.json", old, new], currentReports=[new])
        self.write("docs/evidence/" + old, "id,feature,current_status\nF001,Open,partial\n")
        self.write("docs/evidence/" + new, "id,feature\nF001,Open\n")
        self.git("add", "docs/evidence")
        self.assertIn("invalid feature coverage", self.errors())

    def test_invalid_json_report(self):
        self.write("docs/evidence/report.json", "{broken")
        self.assertIn("invalid JSON", self.errors())


if __name__ == "__main__":
    unittest.main()
