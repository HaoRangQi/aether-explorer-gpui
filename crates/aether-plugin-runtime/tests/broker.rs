use aether_core::{FileEntry, Location};
use aether_plugin_protocol::ipc::{TableColumn, TableRow, TableUpdate};
use aether_plugin_runtime::invocation::{FileGrant, ResultTable};

#[test]
fn selected_file_grant_is_opaque_bounded_and_rejects_changed_files() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("selected.txt");
    std::fs::write(&path, b"first").unwrap();
    let entry = FileEntry::from_path(&path).unwrap();
    let mut grant = FileGrant::from_entry(&entry, &Location::Local(temp.path().into())).unwrap();
    assert!(!grant.selected().file_token.contains("selected"));
    assert_eq!(grant.read(0, 3).unwrap().bytes, b"fir");
    assert!(grant.read(0, 65537).is_err());
    std::fs::write(&path, b"changed data").unwrap();
    assert!(grant.read(3, 3).is_err());
}

#[test]
fn selected_file_grant_rejects_directories_symlinks_and_remote_context() {
    let temp = tempfile::tempdir().unwrap();
    let entry = FileEntry::from_path(temp.path()).unwrap();
    assert!(FileGrant::from_entry(&entry, &Location::Local(temp.path().into())).is_err());
    let path = temp.path().join("file");
    std::fs::write(&path, b"data").unwrap();
    let entry = FileEntry::from_path(&path).unwrap();
    assert!(
        FileGrant::from_entry(
            &entry,
            &Location::Collection(aether_core::CollectionId::Recent)
        )
        .is_err()
    );
    #[cfg(unix)]
    {
        let link = temp.path().join("link");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        let entry = FileEntry::from_path(&link).unwrap();
        assert!(FileGrant::from_entry(&entry, &Location::Local(temp.path().into())).is_err());
    }
}

fn update(offset: u64, columns: Vec<TableColumn>) -> TableUpdate {
    TableUpdate {
        title: "Result".into(),
        columns,
        offset,
        rows: vec![TableRow {
            id: format!("row-{offset}"),
            cells: vec!["text".into()],
        }],
        complete: false,
    }
}

#[test]
fn table_stream_requires_contiguous_offsets_and_stable_columns() {
    let columns = vec![TableColumn {
        id: "text".into(),
        title: "Text".into(),
    }];
    let mut table = ResultTable::default();
    table.push(update(0, columns.clone())).unwrap();
    assert!(table.push(update(2, columns.clone())).is_err());
    let mut changed = columns.clone();
    changed[0].id = "different".into();
    assert!(table.push(update(1, changed)).is_err());
    table.push(update(1, columns)).unwrap();
    assert_eq!(table.rows.len(), 2);
}
