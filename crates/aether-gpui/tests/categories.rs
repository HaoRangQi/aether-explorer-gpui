use aether_core::{EntryCapabilities, EntryKey, FileEntry, FileKind, Location};
use aether_gpui::state::{
    Tab,
    categories::{self, Counts, FAMILIES, Family, Filter, KINDS, Kind},
    projection::{self, Group, ProjectionMetadata, Sort, kind_label},
    selection::Selection,
};
use std::path::PathBuf;

fn entry(name: &str, directory: bool) -> FileEntry {
    let path = PathBuf::from("/fixture").join(name);
    FileEntry {
        key: EntryKey(Location::Local(path.clone())),
        path,
        name: name.into(),
        display_name: name.into(),
        kind: if directory {
            FileKind::Directory
        } else {
            FileKind::File
        },
        is_dir: directory,
        is_symlink: false,
        size_bytes: None,
        size_is_approximate: false,
        allocated_bytes: None,
        modified: None,
        created: None,
        added: None,
        last_opened: None,
        capabilities: EntryCapabilities::default(),
        identity: None,
    }
}

#[test]
fn recognizable_types_have_useful_labels_instead_of_extension_fallbacks() {
    for (name, expected) in [
        ("预算.XLSX", "电子表格"),
        ("proposal.docx", "文字文档"),
        ("slides.key", "演示文稿"),
        ("novel.epub", "电子书"),
        ("screen.fig", "设计素材"),
        ("scene.glb", "三维模型"),
        ("main.rs", "源代码"),
        ("typeface.woff2", "字体"),
        ("library.sqlite3", "数据库"),
        ("installer.dmg", "磁盘映像"),
    ] {
        assert_eq!(kind_label(&entry(name, false)), expected, "{name}");
    }
}

#[test]
fn application_bundles_are_apps_but_ordinary_extension_named_folders_are_not_files() {
    assert_eq!(kind_label(&entry("Aether.app", true)), "应用与安装包");
    assert_eq!(kind_label(&entry("photos.jpg", true)), "文件夹");
    assert_eq!(kind_label(&entry("project.rs", true)), "文件夹");
}

#[test]
fn document_packages_are_documents_without_recursively_opening_them() {
    for (name, expected) in [
        ("Report.pages", Kind::Documents),
        ("Budget.numbers", Kind::Spreadsheets),
        ("Talk.key", Kind::Presentations),
        ("Notes.rtfd", Kind::Documents),
    ] {
        assert_eq!(categories::classify(&entry(name, true)), expected, "{name}");
    }
}

#[test]
fn taxonomy_partitions_entries_exactly_once_and_group_counts_reconcile() {
    let names = [
        "photo.HEIC",
        "film.mkv",
        "sound.opus",
        "report.docx",
        "budget.xlsx",
        "talk.pptx",
        "read.pdf",
        "book.epub",
        "art.psd",
        "scene.blend",
        "main.rs",
        "font.woff2",
        "db.sqlite3",
        "archive.tar.gz",
        "disk.dmg",
        "app.pkg",
        "folder",
        "opaque.unknown",
    ];
    let entries = names
        .iter()
        .enumerate()
        .map(|(i, name)| entry(name, i == 16))
        .collect::<Vec<_>>();
    let counts = Counts::from_entries(&entries);
    for item in &entries {
        assert_eq!(
            KINDS
                .iter()
                .filter(|kind| Filter::Kind(**kind).matches(item))
                .count(),
            1
        );
        assert_eq!(
            FAMILIES
                .iter()
                .filter(|family| Filter::Family(**family).matches(item))
                .count(),
            1
        );
    }
    assert_eq!(counts.total(), entries.len());
    assert_eq!(
        FAMILIES
            .iter()
            .map(|family| counts.count(Filter::Family(*family)))
            .sum::<usize>(),
        entries.len()
    );
    for family in FAMILIES {
        assert_eq!(
            counts.count(Filter::Family(family)),
            KINDS
                .iter()
                .filter(|kind| kind.info().family == family)
                .map(|kind| counts.count(Filter::Kind(*kind)))
                .sum::<usize>()
        );
    }
}

#[test]
fn category_and_query_intersect_while_badges_keep_the_original_scope() {
    let entries = vec![
        entry("report.jpg", false),
        entry("other.png", false),
        entry("report.docx", false),
        entry("folder", true),
    ];
    let metadata = ProjectionMetadata {
        category_filter: Some(Filter::Family(Family::Media)),
        ..Default::default()
    };
    let all = projection::project_entries(&entries, "", Sort::Name, false, Group::None);
    let filtered = projection::project_entries_with_metadata(
        &entries,
        "REPORT",
        Sort::Name,
        true,
        Group::Kind,
        &metadata,
    );
    assert_eq!(filtered.indices, [0]);
    assert_eq!(filtered.keys, [entries[0].key.clone()]);
    assert_eq!(filtered.category_counts, all.category_counts);
    assert_eq!(
        filtered.category_counts.count(Filter::Kind(Kind::Images)),
        2
    );
    let mut selection = Selection::default();
    selection.click(entries[2].key.clone(), &all.keys, false, false);
    selection.retain_visible(&filtered.keys);
    assert!(selection.selected.is_empty());
}

#[test]
fn category_filters_belong_to_the_browsed_pane_and_new_locations_start_unfiltered() {
    let mut first = Tab::new(Location::Local("/fixture".into()));
    first.pane_mut().category_filter = Some(Filter::Kind(Kind::Images));
    let second = Tab::new(Location::Local("/fixture".into()));
    assert!(second.pane().category_filter.is_none());
    let id = first.id;
    first.pane_mut().begin(id);
    assert_eq!(
        first.pane().category_filter,
        Some(Filter::Kind(Kind::Images)),
        "refresh must preserve type"
    );
    first.expand_column(0, Location::Local("/fixture/child".into()));
    assert!(
        first.pane().category_filter.is_none(),
        "new column must not inherit the parent filter"
    );
    assert_eq!(
        first.panes[0].category_filter,
        Some(Filter::Kind(Kind::Images))
    );
    first.navigate(Location::Local("/elsewhere".into()), true);
    assert!(first.pane().category_filter.is_none());
}

#[test]
fn uncommon_extensions_and_extensionless_names_have_explicit_deterministic_types() {
    for (name, expected) in [
        ("photo.CR3", Kind::Images),
        ("movie.M2TS", Kind::Video),
        ("archive.TAR.ZST", Kind::Archives),
        ("notebook.ipynb", Kind::Code),
        ("Dockerfile", Kind::Code),
        (".gitignore", Kind::Code),
        ("README", Kind::Documents),
        ("novel.CBZ", Kind::Ebooks),
        ("no-suffix", Kind::Other),
        ("unknown.abcxyz", Kind::Other),
    ] {
        assert_eq!(
            categories::classify(&entry(name, false)),
            expected,
            "{name}"
        );
    }
    assert_eq!(
        categories::classify(&entry("photo.png", true)),
        Kind::Folders
    );
}
