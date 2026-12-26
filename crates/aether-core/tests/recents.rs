use aether_core::{CollectionId, Location, Store};

#[test]
fn related_folders_are_local_bounded_and_forgotten_with_either_endpoint() {
    use aether_core::storage::DirectoryPreference::{Ignored, Pinned};
    let root = tempfile::tempdir().unwrap();
    let db = root.path().join("choices.sqlite");
    let from = root.path().join("a");
    let to = root.path().join("b");
    let renamed = root.path().join("new");
    let start = Location::Local(from.clone());
    let end = Location::Local(to.clone());
    let store = Store::open(&db).unwrap();
    store.record_recent(&start).unwrap();
    for i in 0..9 {
        store
            .record_visit(
                &Location::Local(root.path().join(i.to_string())),
                Some(&from),
            )
            .unwrap();
    }
    for _ in 0..2 {
        store.record_visit(&end, Some(&from)).unwrap();
    }
    store.set_directory_preference(&to, Some(Pinned)).unwrap();
    store
        .set_directory_preference(&from, Some(Ignored))
        .unwrap();
    let moved = Location::Local(renamed.clone());
    store.move_collection_location(&end, &moved).unwrap();
    drop(store);
    let store = Store::open(&db).unwrap();
    let routes = |path: &std::path::Path| {
        store
            .recent_entries_from(Some(path))
            .unwrap()
            .into_iter()
            .filter(|r| r.route_score(0) > 0.)
            .collect::<Vec<_>>()
    };
    let entries = routes(&from);
    assert_eq!(entries.len(), 8);
    assert_eq!(entries[0].location, moved);
    assert_eq!(entries[0].route_score(0), 2.);
    assert_eq!(
        entries[0].route_score(entries[0].opened_at_ms.unwrap() + 604_800_000),
        1.
    );
    assert!(routes(&renamed).is_empty());
    store.remove_recents(std::slice::from_ref(&moved)).unwrap();
    store.record_recent(&moved).unwrap();
    assert_eq!(routes(&from).len(), 7);
    store.remove_recents(std::slice::from_ref(&start)).unwrap();
    store.record_recent(&start).unwrap();
    assert!(routes(&from).is_empty());
    store.record_visit(&moved, Some(&from)).unwrap();
    store.clear_recents().unwrap();
    store.record_recent(&start).unwrap();
    store.record_recent(&moved).unwrap();
    assert!(routes(&from).is_empty());
    let choices = store.directory_preferences().unwrap();
    assert_eq!(choices.get(&from), Some(&Ignored));
    assert_eq!(choices.get(&renamed), Some(&Pinned));
    store.set_directory_preference(&renamed, None).unwrap();
    assert_eq!(store.directory_preferences().unwrap().len(), 1);
}

#[test]
fn visits_decay_survive_restart_and_move_but_not_removal_or_clear() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("recents.sqlite");
    let before = Location::Local(root.path().join("before"));
    let after = Location::Local(root.path().join("after"));
    let store = Store::open(&path).unwrap();
    for _ in 0..20 {
        store.record_recent(&before).unwrap();
    }
    store.move_collection_location(&before, &after).unwrap();
    drop(store);
    let store = Store::open(&path).unwrap();
    let entry = store.recent_entries().unwrap().pop().unwrap();
    assert_eq!(entry.location, after);
    let opened = entry.opened_at_ms.unwrap();
    assert_eq!(entry.visit_score(opened - 1), 16.0);
    assert_eq!(entry.visit_score(opened + 604_800_000), 8.0);
    assert!(entry.visit_score(opened + 5 * 604_800_000) < 1.0);
    store.remove_recents(std::slice::from_ref(&after)).unwrap();
    for _ in 0..2 {
        store.record_recent(&after).unwrap();
        let entry = store.recent_entries().unwrap().pop().unwrap();
        assert_eq!(entry.visit_score(entry.opened_at_ms.unwrap()), 1.0);
        store.record_recent(&after).unwrap();
        store.clear_recents().unwrap();
    }
}

#[test]
fn v7_migration_backs_up_and_counts_existing_history_once() {
    check_upgrade(7);
    check_upgrade(8);
}

fn check_upgrade(version: u32) {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("old.sqlite");
    let db = rusqlite::Connection::open(&path).unwrap();
    for sql in [
        include_str!("../src/storage/schema-v1.sql"),
        include_str!("../src/storage/schema-v2.sql"),
        include_str!("../src/storage/schema-v3.sql"),
        include_str!("../src/storage/schema-v4.sql"),
        include_str!("../src/storage/schema-v5.sql"),
        include_str!("../src/storage/schema-v6.sql"),
        include_str!("../src/storage/schema-v7.sql"),
    ] {
        db.execute_batch(sql).unwrap();
    }
    let folder = Location::Local(root.path().join("work"));
    db.execute(
        "INSERT INTO collection_items VALUES('recent','',?1,?2,0,123)",
        rusqlite::params![folder.stable_key(), serde_json::to_string(&folder).unwrap()],
    )
    .unwrap();
    if version == 8 {
        db.execute_batch(include_str!("../src/storage/schema-v8.sql"))
            .unwrap();
        db.execute("UPDATE collection_items SET visit_points=4000", [])
            .unwrap();
    }
    drop(db);
    let store = Store::open(path).unwrap();
    let entry = store.recent_entries().unwrap().pop().unwrap();
    assert_eq!(entry.location, folder);
    assert_eq!(entry.opened_at_ms, Some(123));
    assert_eq!(entry.visit_score(123), if version == 8 { 4.0 } else { 1.0 });
    assert!(store.directory_preferences().unwrap().is_empty());
    let backup = root
        .path()
        .read_dir()
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.to_string_lossy()
                .contains(&format!(".v{version}-backup-"))
        })
        .unwrap();
    let old = rusqlite::Connection::open(backup).unwrap();
    assert_eq!(
        old.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        version
    );
}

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
