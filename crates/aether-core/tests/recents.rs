use aether_core::{CollectionId, Location, Store};

#[test]
fn recent_entries_keep_order_and_times_when_a_location_is_reopened() {
    let store = Store::open_memory().unwrap();
    let first = Location::Local("/fixtures/first".into());
    let second = Location::Local("/fixtures/second.txt".into());
    store.record_recent(&first).unwrap();
    store.record_recent(&second).unwrap();
    let entries = store.recent_entries().unwrap();
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.location.clone())
            .collect::<Vec<_>>(),
        vec![second.clone(), first.clone()]
    );
    assert!(
        entries
            .iter()
            .all(|entry| entry.opened_at_ms.is_some_and(|time| time > 0))
    );
    store.record_recent(&first).unwrap();
    let entries = store.recent_entries().unwrap();
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.location.clone())
            .collect::<Vec<_>>(),
        vec![first, second]
    );
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.location.clone())
            .collect::<Vec<_>>(),
        store.recents().unwrap()
    );
}

#[test]
fn removing_selected_recents_keeps_files_favorites_tags_and_unselected_records() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("kept.txt");
    let directory = root.path().join("kept-folder");
    std::fs::write(&path, b"keep these bytes").unwrap();
    std::fs::create_dir(&directory).unwrap();
    let file = Location::Local(path.clone());
    let folder = Location::Local(directory.clone());
    let other = Location::Local(root.path().join("offline.txt"));
    let database = root.path().join("recent-state.sqlite");
    let store = Store::open(&database).unwrap();
    for location in [&file, &folder, &other] {
        store.record_recent(location).unwrap();
    }
    store.set_favorite(&file, true).unwrap();
    store.assign_tags(&file, &["tag-red".into()]).unwrap();
    assert_eq!(
        store
            .remove_recents(&[file.clone(), folder, file.clone()])
            .unwrap(),
        2
    );
    assert_eq!(store.recents().unwrap(), vec![other]);
    assert_eq!(store.favorites().unwrap(), vec![file.clone()]);
    assert_eq!(store.tags_for(&file).unwrap(), vec!["tag-red"]);
    assert_eq!(std::fs::read(&path).unwrap(), b"keep these bytes");
    assert!(directory.is_dir());
    assert_eq!(store.remove_recents(&[file]).unwrap(), 0);
    assert_eq!(store.remove_recents(&[]).unwrap(), 0);
    drop(store);
    let reopened = Store::open(database).unwrap();
    assert_eq!(
        reopened.recents().unwrap(),
        vec![Location::Local(root.path().join("offline.txt"))]
    );
    assert_eq!(reopened.favorites().unwrap(), vec![Location::Local(path)]);
}

#[test]
fn clear_recents_and_invalid_batch_touch_only_recent_records() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("file.txt");
    std::fs::write(&path, b"permanent fixture").unwrap();
    let file = Location::Local(path.clone());
    let store = Store::open_memory().unwrap();
    store.record_recent(&file).unwrap();
    store.set_favorite(&file, true).unwrap();
    assert!(
        store
            .remove_recents(&[file.clone(), Location::Collection(CollectionId::Recent)])
            .is_err()
    );
    assert_eq!(store.recents().unwrap(), vec![file.clone()]);
    store.clear_recents().unwrap();
    assert!(store.recent_entries().unwrap().is_empty());
    assert_eq!(store.favorites().unwrap(), vec![file]);
    assert_eq!(std::fs::read(path).unwrap(), b"permanent fixture");
}
