use aether_core::{
    CollectionId, EntryCapabilities, EntryKey, FileEntry, FileKind, Location, Timestamp,
};
use aether_gpui::state::{
    Tab,
    projection::{Group, Row, Sort, project_entries},
    selection::Selection,
};
use std::{collections::HashSet, ffi::OsString, path::PathBuf};
fn entry(name: &str, size: Option<u64>, directory: bool) -> FileEntry {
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
        size_bytes: size,
        allocated_bytes: None,
        modified: Some(Timestamp(1_800_000_000_000_000_000)),
        created: None,
        added: None,
        last_opened: None,
        capabilities: EntryCapabilities::default(),
        identity: None,
    }
}
#[test]
fn late_directory_response_never_matches_a_new_location() {
    let mut tab = Tab::new(Location::Local("/first".into()));
    let old = tab.panes[0].begin(tab.id);
    let old_token = tab.panes[0].cancel.clone();
    tab.navigate(Location::Local("/second".into()), true);
    let new = tab.panes[0].begin(tab.id);
    assert!(old_token.is_cancelled());
    assert!(!tab.accepts(old));
    assert!(tab.accepts(new));
}
#[test]
fn replaced_miller_column_has_a_new_scope_even_with_same_names() {
    let mut tab = Tab::new(Location::Local("/root".into()));
    tab.expand_column(0, Location::Local("/root/a".into()));
    let old = tab.panes[1].begin(tab.id);
    tab.expand_column(0, Location::Local("/root/b".into()));
    let current = tab.panes[1].begin(tab.id);
    assert_ne!(old.pane_id, current.pane_id);
    assert!(!tab.accepts(old));
    assert!(tab.accepts(current));
}
#[test]
fn sort_uses_raw_bytes_and_keeps_directories_first() {
    let entries = vec![
        entry("one-megabyte", Some(1_048_576), false),
        entry("folder", None, true),
        entry("900-bytes", Some(900), false),
    ];
    let projection = project_entries(&entries, "", Sort::Size, false, Group::None);
    assert_eq!(projection.indices, vec![1, 2, 0]);
}
#[test]
fn filtering_removes_hidden_operation_targets_and_reordering_keeps_identity() {
    let entries = vec![
        entry("a.txt", Some(1), false),
        entry("b.txt", Some(2), false),
        entry("c.txt", Some(3), false),
    ];
    let initial = project_entries(&entries, "", Sort::Name, false, Group::None);
    let mut selection = Selection::default();
    selection.click(initial.keys[1].clone(), &initial.keys, false, false);
    let reverse = project_entries(&entries, "", Sort::Name, true, Group::None);
    selection.retain_visible(&reverse.keys);
    assert_eq!(selection.selected, HashSet::from([entries[1].key.clone()]));
    let filtered = project_entries(&entries, "c", Sort::Name, false, Group::None);
    selection.retain_visible(&filtered.keys);
    assert!(selection.selected.is_empty());
}
#[test]
fn size_groups_handle_unknown_and_binary_thresholds() {
    let entries = vec![
        entry("unknown", None, false),
        entry("small", Some(10_485_759), false),
        entry("medium", Some(10_485_760), false),
        entry("large", Some(104_857_600), false),
        entry("huge", Some(1_073_741_824), false),
    ];
    let projection = project_entries(&entries, "", Sort::Name, false, Group::Size);
    assert_eq!(
        projection
            .rows
            .iter()
            .filter(|r| matches!(r, Row::Header(_)))
            .count(),
        5
    );
}
#[test]
fn non_utf8_filename_identity_is_never_reconstructed_from_display() {
    use std::os::unix::ffi::OsStringExt;
    let mut item = entry("name", Some(1), false);
    item.name = OsString::from_vec(vec![b'f', 0xff]);
    item.path = PathBuf::from("/fixture").join(&item.name);
    item.key = EntryKey(Location::Local(item.path.clone()));
    item.display_name = item.name.to_string_lossy().into_owned();
    let projection = project_entries(&[item.clone()], "", Sort::Name, false, Group::None);
    assert_eq!(projection.keys[0], item.key);
}
#[test]
fn tabs_hold_independent_queries_and_collection_identity() {
    let mut a = Tab::new(Location::Collection(CollectionId::Favorites));
    let b = Tab::new(Location::Collection(CollectionId::Favorites));
    a.query = "report".into();
    assert_ne!(a.id, b.id);
    assert!(b.query.is_empty());
    assert!(matches!(
        b.pane().location,
        Location::Collection(CollectionId::Favorites)
    ));
}
