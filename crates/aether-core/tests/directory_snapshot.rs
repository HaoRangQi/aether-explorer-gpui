use aether_core::{DirectoryIssue, SnapshotItem};
use aether_plugin_protocol::{
    PluginManifest,
    directory::{DirectorySource, EntryType},
    ipc::{TableColumn, TableRow, TableUpdate},
};

fn source() -> DirectorySource {
    let manifest = PluginManifest::parse_json(include_bytes!(
        "../../../examples/plugin-archive-preview/aether-plugin.json"
    ))
    .unwrap();
    DirectorySource::parse(
        include_bytes!("../../../examples/plugin-archive-preview/assets/aether-directory.json"),
        &manifest,
    )
    .unwrap()
}

fn table(data: &[(&str, &str, &str, &str)]) -> TableUpdate {
    TableUpdate {
        title: "Files".into(),
        offset: 0,
        complete: true,
        columns: ["kind", "name", "compressed-bytes", "uncompressed-bytes"]
            .into_iter()
            .map(|id| TableColumn {
                id: id.into(),
                title: id.into(),
            })
            .collect(),
        rows: data
            .iter()
            .enumerate()
            .map(|(n, &(path, kind, size, packed))| TableRow {
                id: format!("item-{n}"),
                cells: vec![kind.into(), path.into(), packed.into(), size.into()],
            })
            .collect(),
    }
}

#[test]
fn index_handles_implicit_directories_duplicates_links_and_reordered_columns() {
    let table = table(&[
        ("照片/冬/雪.png", "文件", "20", "4"),
        ("照片/", "目录", "0", "0"),
        ("照片/冬/雪.png", "文件", "3", "2"),
        ("入口", "符号链接", "1", "1"),
        ("空/", "目录", "0", "0"),
    ]);
    let root = SnapshotItem::build("旅行.zip", &source(), &table).unwrap();
    assert_eq!(root.name(), "旅行.zip");
    assert_eq!(root.size(), 24);
    assert_eq!(root.packed_size(), Some(7));
    let layout = root.layout();
    assert_eq!(
        (layout.kind, layout.path, layout.size, layout.packed),
        (0, 1, 3, Some(2))
    );
    assert!(!layout.is_bytes(0) && !layout.is_bytes(1));
    assert!(layout.is_bytes(2) && layout.is_bytes(3));
    assert!(root.parent().is_none());
    assert_eq!(root.children().len(), 3);
    let photo = root.for_row(1).unwrap();
    assert_eq!(photo.size(), 23);
    assert_eq!(photo.packed_size(), Some(6));
    let first = root.for_row(0).unwrap();
    let second = root.for_row(2).unwrap();
    assert_ne!(first, second);
    assert_eq!(first.relative_path(), "照片/冬/雪.png");
    assert_eq!(first.relative_path(), second.relative_path());
    assert_eq!(first.parent().unwrap().parent().unwrap(), photo);
    assert_eq!(first.root(), root);
    assert_eq!(second.row(), Some(2));
    assert_eq!(root.for_row(3).unwrap().kind(), EntryType::Link);
    assert_eq!(root.for_row(4).unwrap().children().len(), 0);
    assert!(root.for_row(5).is_none());
    assert_ne!(
        SnapshotItem::build("旅行.zip", &source(), &table).unwrap(),
        root
    );
}

#[test]
fn absent_packed_column_does_not_reinterpret_an_unrelated_number() {
    let manifest = PluginManifest::parse_json(include_bytes!(
        "../../../examples/plugin-archive-preview/aether-plugin.json"
    ))
    .unwrap();
    let mut doc: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../examples/plugin-archive-preview/assets/aether-directory.json"
    ))
    .unwrap();
    doc.as_object_mut().unwrap().remove("packedSizeColumn");
    let source = DirectorySource::parse(&serde_json::to_vec(&doc).unwrap(), &manifest).unwrap();
    let t = table(&[("foo", "文件", "9", "not a number")]);
    let root = SnapshotItem::build("snapshot", &source, &t).unwrap();
    let child = root.for_row(0).unwrap();
    assert_eq!(child.layout(), root.layout());
    assert_eq!(child.packed_size(), None);
    assert!(!child.layout().is_bytes(2));
    assert!(child.layout().is_bytes(3));
}

#[test]
fn snapshot_items_have_no_local_identity_or_persistent_authority() {
    use aether_core::{Location, Store};
    let root = SnapshotItem::build(
        "view.zip",
        &source(),
        &table(&[("dir/file.txt", "文件", "8", "3")]),
    )
    .unwrap();
    let folder = root.children().next().unwrap().file_entry();
    let leaf = root.for_row(0).unwrap().file_entry();
    let store = Store::open_memory().unwrap();
    assert_eq!(leaf.display_parent().as_deref(), Some("view.zip › dir"));
    assert_eq!(leaf.extension().unwrap(), "txt");
    assert!(folder.capabilities.read_children && !leaf.capabilities.read_children);
    for entry in [folder, leaf] {
        let location = &entry.key.0;
        let c = entry.capabilities;
        assert!(entry.path.as_os_str().is_empty() && entry.identity.is_none());
        assert!(!c.copy && !c.move_item && !c.open && !c.preview && !c.trash && !c.rename);
        assert!(location.local_path().is_err() && entry.local_drop_target().is_none());
        assert!(serde_json::to_string(location).is_err());
        assert!(store.set_favorite(location, true).is_err());
        assert!(store.assign_tags(location, &[]).is_err());
        assert_ne!(
            location.stable_key(),
            Location::Local(entry.name.into()).stable_key()
        );
    }
}

#[test]
fn malformed_or_ambiguous_paths_never_produce_a_partial_snapshot() {
    let build = |t: &TableUpdate| SnapshotItem::build("a.zip", &source(), t);
    for name in [
        "",
        "/a",
        "a/../x",
        "./x",
        "a//x",
        "a\\b",
        "C:x",
        "a/",
        "a\u{202e}txt",
        "b\nfile",
        " a",
        &"x/".repeat(65),
        &"a".repeat(256),
    ] {
        assert!(
            build(&table(&[
                ("ok", "文件", "1", "1"),
                (name, "文件", "2", "1")
            ]))
            .is_err(),
            "{name}"
        );
    }
    for (first, second) in [("a", "a/b"), ("a/b", "a")] {
        assert_eq!(
            build(&table(&[
                (first, "文件", "1", "1"),
                (second, "文件", "1", "1")
            ])),
            Err(DirectoryIssue::Ambiguous(2))
        );
    }
    assert!(
        build(&table(&[
            ("x", "符号链接", "0", "0"),
            ("x/y", "文件", "1", "1")
        ]))
        .is_err()
    );
    assert!(
        build(&table(&[
            ("x/", "目录", "0", "0"),
            ("x/", "目录", "0", "0")
        ]))
        .is_err()
    );
    for (kind, size) in [("其他", "1"), ("文件", "-1"), ("文件", "+3"), ("文件", "")] {
        assert_eq!(
            build(&table(&[("a", kind, size, "0")])),
            Err(DirectoryIssue::InvalidRow(1))
        );
    }
    let mut broken = table(&[]);
    assert_eq!(build(&broken).unwrap().children().len(), 0);
    broken.complete = false;
    assert!(build(&broken).is_err());
    broken.complete = true;
    broken.columns.pop();
    assert!(build(&broken).is_err());
    assert!(
        build(&table(&[
            ("a", "文件", "18446744073709551615", "0"),
            ("b", "文件", "1", "1")
        ]))
        .is_err()
    );
}

#[test]
fn ten_thousand_rows_have_direct_folder_and_result_lookups_and_bounded_expansion() {
    let mut table = table(&[]);
    for n in 0..10_000 {
        table.rows.push(TableRow {
            id: n.to_string(),
            cells: vec![
                "文件".into(),
                format!("{}/{}.txt", n / 100, n),
                "2".into(),
                "5".into(),
            ],
        });
    }
    let root = SnapshotItem::build("big", &source(), &table).unwrap();
    assert_eq!((root.children().len(), root.size()), (100, 50_000));
    for i in 0..10_000 {
        let item = root.for_row(i).unwrap();
        assert_eq!(item.row(), Some(i));
        assert_eq!(item.parent().unwrap().children().len(), 100);
    }
    for r in &mut table.rows {
        r.cells[1] = format!("{}/a/b/c", r.id);
    }
    assert_eq!(
        SnapshotItem::build("too many nodes", &source(), &table),
        Err(DirectoryIssue::Limit)
    );
}
