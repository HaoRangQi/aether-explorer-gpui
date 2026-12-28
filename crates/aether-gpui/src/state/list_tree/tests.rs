use super::*;
use crate::state::projection::{self, Group, Sort};
use std::fs;

fn snapshot(path: &Path) -> Contents {
    let entries = DirectoryEntries::from(
        aether_core::fs::list_directory(path, false, &CancelToken::new()).unwrap(),
    );
    let order = projection::project_directory_entries(
        &entries,
        "",
        Sort::Name,
        false,
        Group::None,
        &Default::default(),
    )
    .indices;
    Contents { entries, order }
}

fn fixture() -> (tempfile::TempDir, Tab) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("A/old")).unwrap();
    fs::create_dir(root.join("B")).unwrap();
    for name in ["A/a.txt", "A/old/v1", "B/a.txt", "C.txt"] {
        fs::write(root.join(name), name).unwrap();
    }
    let mut tab = Tab::new(Location::Local(root.into()));
    let pane = tab.pane_mut();
    pane.entries = snapshot(root).entries.into();
    pane.set_projection(projection::project_directory_entries(
        &pane.entries,
        "",
        Sort::Name,
        false,
        Group::None,
        &Default::default(),
    ));
    (dir, tab)
}

fn expand(pane: &mut Pane, path: &Path) -> CancelToken {
    let folder = FileEntry::from_path(path).unwrap();
    let cancel = pane.expand(&folder).unwrap();
    pane.tree
        .roots
        .branch_mut(path)
        .unwrap()
        .replace(snapshot(path), None);
    cancel
}

#[test]
fn collection_refresh_never_hands_selection_to_a_replacement_at_the_same_path() {
    let (dir, mut tab) = fixture();
    let pane = tab.pane_mut();
    pane.location = Location::Collection(aether_core::CollectionId::Recent);
    let file = dir.path().join("C.txt");
    pane.selection
        .point(FileEntry::from_path(&file).unwrap().key);
    assert!(!pane.selection_replaced(&snapshot(dir.path()).entries));
    fs::rename(&file, dir.path().join("prior")).unwrap();
    fs::write(&file, "replacement").unwrap();
    assert!(pane.selection_replaced(&snapshot(dir.path()).entries));
}

#[test]
fn nested_coordinates_are_reversible_and_do_not_change_selection_scope() {
    let (dir, mut tab) = fixture();
    let pane = tab.pane_mut();
    let keys = pane.projected.keys.clone();
    for name in ["B", "A", "A/old"] {
        expand(pane, &dir.path().join(name));
    }
    assert_eq!(pane.list_len(), 7);
    for row in 0..pane.list_len() {
        let e = pane.list_entry(row).unwrap();
        assert_eq!(pane.list_position(&e.key), Some(row));
        assert_eq!(
            matches!(pane.line(row), Some(Line::Root(_))),
            e.path.parent() == Some(dir.path())
        );
    }
    assert_eq!(pane.projected.keys, keys);
    pane.selection.all(&pane.projected.keys);
    assert_eq!(pane.selection_info().indices.len(), 3);
    assert_eq!(pane.selected_entries().len(), 3);
    pane.selection.invert(&pane.projected.keys);
    assert!(pane.selected_entries().is_empty());
    pane.selection.click(keys[0].clone(), &keys, false, false);
    pane.selection.click(keys[2].clone(), &keys, false, true);
    assert_eq!(pane.selected_entries().len(), 3);
}

#[test]
fn collapse_retires_the_whole_generation_without_promoting_focus() {
    let (dir, mut tab) = fixture();
    let pane = tab.pane_mut();
    let a = dir.path().join("A");
    let folder = FileEntry::from_path(&a).unwrap();
    let old = expand(pane, &a);
    let nested = expand(pane, &a.join("old"));
    let other = expand(pane, &dir.path().join("B"));
    pane.selection
        .click(folder.key.clone(), &pane.projected.keys, false, false);
    pane.browse(EntryKey(Location::Local(a.join("old/v1"))));
    pane.tree.collapse(&folder);
    assert!(old.is_cancelled() && nested.is_cancelled() && !other.is_cancelled());
    assert_eq!(pane.browsed().unwrap().key, folder.key);
    assert!(pane.selection.anchor.is_none() && pane.selection.focused.is_none());
    assert!(pane.selected_entries().is_empty());
    let fresh = pane.expand(&folder).unwrap();
    assert!(matches!(
        pane.line(1),
        Some(Line::Status(_, Notice::Loading, 1))
    ));
    assert!(!fresh.is_cancelled());
    tab.set_mode(ViewMode::Grid);
    assert!(fresh.is_cancelled() && other.is_cancelled());
    assert!(tab.pane().browsed().is_none());
}

#[test]
fn sorting_preserves_identity_but_replacing_same_path_drops_branch() {
    let (dir, mut tab) = fixture();
    let pane = tab.pane_mut();
    let a = dir.path().join("A");
    let token = expand(pane, &a);
    let key = EntryKey(Location::Local(a.join("a.txt")));
    pane.set_projection(projection::project_directory_entries(
        &pane.entries,
        "",
        Sort::Name,
        true,
        Group::None,
        &Default::default(),
    ));
    assert!(pane.list_position(&key).is_some() && !token.is_cancelled());
    pane.selection.click(
        EntryKey(Location::Local(a.clone())),
        &pane.projected.keys,
        false,
        false,
    );
    assert!(!pane.selection_replaced(&snapshot(dir.path()).entries));
    fs::rename(&a, dir.path().join("renamed")).unwrap();
    fs::create_dir(&a).unwrap();
    let next = snapshot(dir.path()).entries;
    assert!(pane.selection_replaced(&next));
    pane.entries = next.into();
    pane.set_projection(projection::project_directory_entries(
        &pane.entries,
        "",
        Sort::Name,
        true,
        Group::None,
        &Default::default(),
    ));
    assert!(token.is_cancelled() && pane.list_position(&key).is_none());
}

#[test]
fn restored_flat_selection_waits_for_first_directory_snapshot() {
    let (dir, mut tab) = fixture();
    let pane = tab.pane_mut();
    let key = EntryKey(Location::Local(dir.path().join("C.txt")));
    pane.selection
        .click(key.clone(), &pane.projected.keys, false, false);
    let restored = crate::state::closed_tabs::ClosedTab::capture(1, &tab).restore();
    assert!(restored.pane().entries.is_empty());
    assert!(restored.pane().selection.selected.contains(&key));
    assert!(!restored.pane().selection_replaced(&tab.pane().entries));
}

#[test]
fn repeated_expansion_releases_old_readers_and_ignores_status_rows() {
    let (dir, mut tab) = fixture();
    let pane = tab.pane_mut();
    let folder = FileEntry::from_path(&dir.path().join("A")).unwrap();
    for _ in 0..100 {
        let token = pane.expand(&folder).unwrap();
        assert!(matches!(
            pane.line(1),
            Some(Line::Status(_, Notice::Loading, 1))
        ));
        let branch = pane.tree.roots.branch_mut(&folder.path).unwrap();
        branch.replace(Default::default(), None);
        assert!(matches!(
            pane.line(1),
            Some(Line::Status(_, Notice::Empty, 1))
        ));
        pane.tree
            .roots
            .branch_mut(&folder.path)
            .unwrap()
            .replace(Default::default(), Some(Notice::Failed));
        assert!(matches!(
            pane.line(1),
            Some(Line::Status(_, Notice::Failed, 1))
        ));
        assert!(pane.list_entry(1).is_none());
        pane.tree.collapse(&folder);
        assert!(token.is_cancelled() && pane.tree.roots.is_empty() && pane.list_len() == 3);
    }
}

#[test]
fn invalid_child_key_rejects_whole_batch() {
    let (dir, mut tab) = fixture();
    let pane = tab.pane_mut();
    pane.selection.all(&pane.projected.keys);
    pane.selection
        .selected_mut()
        .insert(EntryKey(Location::Local(dir.path().join("A/a.txt"))));
    assert!(pane.selected_entries().is_empty());
    assert!(pane.selection_info().indices.is_empty());
}

#[test]
fn list_tree_scopes_are_independent() {
    let (dir, mut tab) = fixture();
    tab.set_mode(ViewMode::List);
    assert!(tab.tree_enabled(0));
    let token = expand(tab.pane_mut(), &dir.path().join("A"));
    let other = tab.set_dual(true).unwrap();
    tab.activate_pane(other);
    assert!(tab.pane().tree.roots.is_empty());
    tab.set_mode(ViewMode::Columns);
    assert!(!tab.tree_enabled(other) && !token.is_cancelled());
    tab.browser_for_mut(0).query = "a".into();
    assert!(!tab.tree_enabled(0));
    tab.browser_for_mut(0).query.clear();
    tab.browser_for_mut(0).group = Group::Kind;
    assert!(!tab.tree_enabled(0));
    crate::state::tab_transfer::suspend(&mut tab);
    assert!(token.is_cancelled());
}

#[cfg(windows)]
#[test]
fn list_tree_rejects_unc_shares_before_scheduling_probes() {
    let mut tab = Tab::new(Location::Local(PathBuf::from(r"\\server\share\folder")));
    tab.set_mode(ViewMode::List);
    assert!(!tab.tree_enabled(0));
}
