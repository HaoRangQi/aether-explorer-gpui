mod support;

use aether_core::{file_trays::*, operations::*, *};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use support::{TestAtomic, TestTrash};

fn source(root: &Path, name: &str) -> (PathBuf, ObjectIdentity) {
    let path = root.join(name);
    std::fs::write(&path, b"payload").unwrap();
    let identity = ObjectIdentity::read(&path).unwrap();
    (path, identity)
}

fn backups(root: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .contains(".v1-backup-")
        })
        .collect()
}

#[test]
fn first_collection_is_atomic_and_deduplicates_references() {
    let root = tempfile::tempdir().unwrap();
    let db = root.path().join("fixture.db");
    let store = Store::open(&db).unwrap();
    let file = source(root.path(), "one");
    let dir = (
        root.path().to_owned(),
        ObjectIdentity::read(root.path()).unwrap(),
    );
    let items = [file.clone(), file.clone(), dir];
    let id = store.create_file_tray_with_items("A", &items).unwrap();
    let trays = store.list_file_trays().unwrap();
    assert_eq!(trays[0].id, id);
    assert_eq!(trays[0].items.len(), 2);
    assert_eq!(
        store
            .create_file_tray_with_items(" A ", &items)
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    assert!(store.create_file_tray_with_items("B", &[]).is_err());
    Connection::open(&db).unwrap().execute_batch("CREATE TRIGGER reject_insert BEFORE INSERT ON file_tray_items BEGIN SELECT RAISE(ABORT, 'fixture'); END;").unwrap();
    assert!(store.create_file_tray_with_items("B", &items).is_err());
    assert_eq!(std::fs::read(&file.0).unwrap(), b"payload");
    std::fs::remove_file(&file.0).unwrap();
    assert!(store.create_file_tray_with_items("C", &items).is_err());
    assert_eq!(store.list_file_trays().unwrap(), trays);
}

#[test]
fn v1_store_migrates_to_current_schema_without_losing_collections() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let database = Connection::open(&path).unwrap();
    database
        .execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    let location = Location::Local("/fixture/favorite".into());
    database.execute("INSERT INTO collection_items(collection_kind,collection_key,location_key,location_json,position) VALUES('favorites','',?1,?2,0)", rusqlite::params![location.stable_key(), serde_json::to_string(&location).unwrap()]).unwrap();
    let store = Store::open(&path).unwrap();
    assert_eq!(store.favorites().unwrap(), vec![location]);
    let version: u32 = database
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, aether_core::storage::DATABASE_SCHEMA_VERSION);
    assert_eq!(backups(root.path()).len(), 1);
}

#[test]
fn migration_backup_includes_wal_settings_tags_and_history_and_remains_v1() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let database = Connection::open(&path).unwrap();
    database
        .execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    database
        .execute_batch("PRAGMA wal_autocheckpoint=0;")
        .unwrap();
    database
        .execute(
            "INSERT INTO settings VALUES(1,1,7,?1,10)",
            [r#"{"showHiddenFiles":true}"#],
        )
        .unwrap();
    let location = Location::Local("/fixture/tagged".into());
    database
        .execute(
            "INSERT INTO collection_items VALUES('tag','work',?1,?2,0,NULL)",
            rusqlite::params![
                location.stable_key(),
                serde_json::to_string(&location).unwrap()
            ],
        )
        .unwrap();
    database.execute("INSERT INTO operation_sessions VALUES('old',1,'manual','other','success','Native',0,'old',?1)", [r#"{"id":"old","title":"Old","summary":"Kept","source":"manual","category":"other","status":"success","origin":"Native","timestamp_ms":1,"revision":1,"can_undo":false}"#]).unwrap();
    assert!(
        std::fs::metadata(path.with_file_name("app.sqlite3-wal"))
            .unwrap()
            .len()
            > 0
    );
    let store = Store::open(&path).unwrap();
    assert_eq!(store.load_settings().unwrap().revision, 7);
    assert!(store.load_settings().unwrap().bool("showHiddenFiles"));
    assert_eq!(store.tags_for(&location).unwrap(), vec!["work"]);
    assert_eq!(store.history_session("old").unwrap().unwrap().title, "Old");
    let backup = backups(root.path()).pop().unwrap();
    let old = Connection::open(&backup).unwrap();
    let version: i64 = old
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 1);
    assert_eq!(
        old.query_row("SELECT revision FROM settings", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        7
    );
    assert_eq!(
        old.query_row("SELECT count(*) FROM collection_items", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        old.query_row("SELECT count(*) FROM operation_sessions", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        old.query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    drop(store);
    Store::open(&path).unwrap();
    assert_eq!(backups(root.path()).len(), 1, "reopen must not remigrate");
}

#[test]
fn new_stores_use_current_schema_and_need_no_backup() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("fresh.sqlite3");
    let store = Store::open(&path).unwrap();
    assert!(store.list_file_trays().unwrap().is_empty());
    let version: i64 = Connection::open(path)
        .unwrap()
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(
        version,
        i64::from(aether_core::storage::DATABASE_SCHEMA_VERSION)
    );
    assert!(backups(root.path()).is_empty());
    Store::open_memory()
        .unwrap()
        .create_file_tray("Memory")
        .unwrap();
}

#[test]
fn newer_schema_is_rejected_without_changes_or_backups() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("future.sqlite3");
    let database = Connection::open(&path).unwrap();
    database.execute_batch("CREATE TABLE sentinel(value TEXT); INSERT INTO sentinel VALUES('keep'); PRAGMA user_version=10;").unwrap();
    assert_eq!(
        Store::open(&path).err().unwrap().kind,
        AppErrorKind::Unsupported
    );
    assert_eq!(
        database
            .query_row("SELECT value FROM sentinel", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "keep"
    );
    assert!(backups(root.path()).is_empty());
}

#[test]
fn migration_failure_rolls_back_and_keeps_a_recoverable_v1_backup() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let database = Connection::open(&path).unwrap();
    database
        .execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    database
        .execute_batch(
            "CREATE TABLE file_trays(sentinel TEXT); INSERT INTO file_trays VALUES('keep');",
        )
        .unwrap();
    assert!(Store::open(&path).is_err());
    assert_eq!(
        database
            .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        database
            .query_row("SELECT sentinel FROM file_trays", [], |r| r
                .get::<_, String>(0))
            .unwrap(),
        "keep"
    );
    assert_eq!(backups(root.path()).len(), 1);
    assert_eq!(
        Connection::open(backups(root.path()).pop().unwrap())
            .unwrap()
            .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
}

#[test]
#[cfg(unix)]
fn backup_creation_failure_prevents_migration() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let database = Connection::open(&path).unwrap();
    database
        .execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    std::fs::File::create(root.path().join("app.sqlite3.migration.lock")).unwrap();
    let permissions = std::fs::metadata(root.path()).unwrap().permissions();
    std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o500)).unwrap();
    let opened = Store::open(&path);
    std::fs::set_permissions(root.path(), permissions).unwrap();
    assert_eq!(opened.err().unwrap().kind, AppErrorKind::PermissionDenied);
    assert_eq!(
        database
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert!(backups(root.path()).is_empty());
}

#[test]
fn simultaneous_openers_migrate_once_and_existing_backup_files_are_untouched() {
    use std::sync::{Arc, Barrier};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    Connection::open(&path)
        .unwrap()
        .execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    let existing = root.path().join("app.sqlite3.v1-backup-existing.sqlite3");
    std::fs::write(&existing, b"keep existing backup").unwrap();
    let barrier = Arc::new(Barrier::new(3));
    let threads: Vec<_> = (0..3)
        .map(|_| {
            let path = path.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                Store::open(path).unwrap().list_file_trays().unwrap()
            })
        })
        .collect();
    for thread in threads {
        assert!(thread.join().unwrap().is_empty());
    }
    assert_eq!(backups(root.path()).len(), 2);
    assert_eq!(std::fs::read(existing).unwrap(), b"keep existing backup");
}

#[test]
fn migration_subprocess_entrypoint() {
    let Some(path) = std::env::var_os("AETHER_TEST_FILE_TRAYS_DATABASE") else {
        return;
    };
    let store = Store::open(path).unwrap();
    assert!(store.list_file_trays().unwrap().is_empty());
}

#[test]
fn independent_processes_recheck_version_after_the_migration_lock() {
    use std::process::{Command, Stdio};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    Connection::open(&path)
        .unwrap()
        .execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    let lock = std::fs::File::create(root.path().join("app.sqlite3.migration.lock")).unwrap();
    lock.lock().unwrap();
    let mut children: Vec<_> = (0..3)
        .map(|_| {
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "migration_subprocess_entrypoint", "--nocapture"])
                .env("AETHER_TEST_FILE_TRAYS_DATABASE", &path)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    // 所有子进程在独立迁移锁外等待；首个提交后，其他进程必须读到 v2。
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert!(
        children
            .iter_mut()
            .all(|child| child.try_wait().unwrap().is_none())
    );
    drop(lock);
    for child in children {
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert_eq!(backups(root.path()).len(), 1);
}

#[test]
fn sqlite_write_lock_rechecks_schema_before_creating_tables() {
    use std::process::{Command, Stdio};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let database = Connection::open(&path).unwrap();
    database
        .execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    database.execute_batch("BEGIN IMMEDIATE;").unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "migration_subprocess_entrypoint", "--nocapture"])
        .env("AETHER_TEST_FILE_TRAYS_DATABASE", &path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(150));
    assert!(child.try_wait().unwrap().is_none());
    database
        .execute_batch(include_str!("../src/storage/schema-v2.sql"))
        .unwrap();
    database.execute_batch("COMMIT;").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        backups(root.path()).is_empty(),
        "a waiting opener must not back up a database already migrated by its writer"
    );
}

#[test]
fn named_trays_and_references_survive_reopen_and_do_not_touch_sources() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let non_utf8 = root.path().join("kept-source");
    std::fs::write(&non_utf8, b"keep").unwrap();
    let identity = ObjectIdentity::read(&non_utf8).unwrap();
    let store = Store::open(&path).unwrap();
    let tray = store.create_file_tray("  Work  ").unwrap();
    assert_eq!(tray.name, "Work");
    assert!(tray.items.is_empty());
    store
        .add_file_tray_items(&tray.id, &[(non_utf8.clone(), identity.clone())])
        .unwrap();
    store
        .add_file_tray_items(&tray.id, &[(non_utf8.clone(), identity.clone())])
        .unwrap();
    let second = store.create_file_tray("Review").unwrap();
    store
        .add_file_tray_items(&second.id, &[(non_utf8.clone(), identity.clone())])
        .unwrap();
    store.rename_file_tray(&tray.id, "  Renamed  ").unwrap();
    let snapshot = store.list_file_trays().unwrap();
    assert_eq!(snapshot[0].name, "Renamed");
    assert_eq!(snapshot[0].items.len(), 1);
    assert_eq!(
        snapshot[0].items[0].location,
        Location::Local(non_utf8.clone())
    );
    assert_eq!(snapshot[0].items[0].identity, identity);
    drop(store);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.list_file_trays().unwrap(), snapshot);
    store
        .remove_file_tray_item(&snapshot[0].items[0].id)
        .unwrap();
    assert!(store.list_file_trays().unwrap()[0].items.is_empty());
    store.clear_file_tray(&second.id).unwrap();
    store.delete_file_tray(&tray.id).unwrap();
    assert_eq!(store.list_file_trays().unwrap().len(), 1);
    assert_eq!(std::fs::read(non_utf8).unwrap(), b"keep");
}

#[test]
fn offline_non_utf8_references_remain_lossless_across_restart() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let store = Store::open(&path).unwrap();
    let tray = store.create_file_tray("Offline").unwrap();
    let (_, identity) = source(root.path(), "identity-fixture");
    let location = Location::Local(
        root.path()
            .join(support::non_unicode_name("offline-", 0xff)),
    );
    // 用离线引用覆盖各平台的非 Unicode 路径，不依赖文件系统是否允许创建。
    Connection::open(&path)
        .unwrap()
        .execute(
            "INSERT INTO file_tray_items VALUES('offline',?1,?2,?3,?4,0)",
            rusqlite::params![
                tray.id,
                location.stable_key(),
                serde_json::to_string(&location).unwrap(),
                serde_json::to_string(&identity).unwrap()
            ],
        )
        .unwrap();
    let snapshot = store.list_file_trays().unwrap();
    assert_eq!(snapshot[0].items[0].location, location);
    assert_eq!(snapshot[0].items[0].identity, identity);
    drop(store);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.list_file_trays().unwrap(), snapshot);
    assert!(transfer_sources(&snapshot[0].items).is_err());
}

#[test]
fn profile_changes_are_shared_across_store_connections_and_deletion_cascades() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let first = Store::open(&path).unwrap();
    let second = Store::open(&path).unwrap();
    let tray = first.create_file_tray("Shared").unwrap();
    second
        .add_file_tray_items(&tray.id, &[source(root.path(), "item")])
        .unwrap();
    assert_eq!(first.list_file_trays().unwrap()[0].items.len(), 1);
    first.delete_file_tray(&tray.id).unwrap();
    assert!(second.list_file_trays().unwrap().is_empty());
    assert_eq!(
        Connection::open(path)
            .unwrap()
            .query_row("SELECT count(*) FROM file_tray_items", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn names_limits_and_missing_trays_are_validated() {
    let store = Store::open_memory().unwrap();
    for invalid in [
        "",
        "  ",
        "bad\0name",
        "bad\nname",
        "bad\tname",
        "bad\rname",
        "bad\u{7f}name",
        "bad\n",
        "\tbad",
    ] {
        assert!(store.create_file_tray(invalid).is_err());
    }
    assert!(store.create_file_tray(&"x".repeat(129)).is_err());
    assert!(store.create_file_tray(&"界".repeat(129)).is_err());
    let first = store.create_file_tray("First").unwrap();
    let second = store.create_file_tray("Second").unwrap();
    assert_eq!(
        store.create_file_tray(" First ").unwrap_err().kind,
        AppErrorKind::Conflict
    );
    assert_eq!(
        store
            .rename_file_tray(&second.id, " First ")
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    assert!(store.rename_file_tray(&first.id, "  ").is_err());
    assert!(store.rename_file_tray("missing", "Name").is_err());
    assert!(store.add_file_tray_items("missing", &[]).is_err());
    assert!(store.clear_file_tray("missing").is_err());
    assert!(store.delete_file_tray("missing").is_err());
    for index in 2..32 {
        store.create_file_tray(&format!("Tray {index}")).unwrap();
    }
    assert_eq!(
        store.create_file_tray("Overflow").unwrap_err().kind,
        AppErrorKind::ResourceLimit
    );
    assert_eq!(store.list_file_trays().unwrap().len(), 32);
}

#[test]
fn profile_item_limit_is_atomic_and_idempotent_adds_at_limit_are_allowed() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let first = store.create_file_tray("First").unwrap();
    let second = store.create_file_tray("Second").unwrap();
    let sources: Vec<_> = (0..501)
        .map(|i| source(root.path(), &format!("item{i}")))
        .collect();
    store
        .add_file_tray_items(&first.id, &sources[..499])
        .unwrap();
    assert_eq!(
        store
            .add_file_tray_items(&second.id, &sources[499..])
            .unwrap_err()
            .kind,
        AppErrorKind::ResourceLimit
    );
    assert!(store.list_file_trays().unwrap()[1].items.is_empty());
    store
        .add_file_tray_items(&second.id, &sources[499..500])
        .unwrap();
    store.add_file_tray_items(&first.id, &sources[..1]).unwrap();
    assert_eq!(
        store
            .add_file_tray_items(&second.id, &sources[..1])
            .unwrap_err()
            .kind,
        AppErrorKind::ResourceLimit
    );
    assert_eq!(
        store
            .list_file_trays()
            .unwrap()
            .iter()
            .map(|t| t.items.len())
            .sum::<usize>(),
        500
    );
}

#[test]
fn replaced_missing_or_relative_sources_reject_the_whole_add_batch() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let tray = store.create_file_tray("Items").unwrap();
    let old = source(root.path(), "old");
    let good = source(root.path(), "good");
    store
        .add_file_tray_items(&tray.id, std::slice::from_ref(&old))
        .unwrap();
    std::fs::rename(&old.0, root.path().join("kept-old")).unwrap();
    std::fs::write(&old.0, b"replacement").unwrap();
    let replacement = (old.0.clone(), ObjectIdentity::read(&old.0).unwrap());
    assert_eq!(
        store
            .add_file_tray_items(&tray.id, &[good.clone(), replacement.clone()])
            .unwrap_err()
            .kind,
        AppErrorKind::SourceChanged
    );
    assert_eq!(store.list_file_trays().unwrap()[0].items.len(), 1);
    assert!(
        store
            .add_file_tray_items(&tray.id, &[good.clone(), old.clone()])
            .is_err()
    );
    std::fs::remove_file(&good.0).unwrap();
    assert!(store.add_file_tray_items(&tray.id, &[good]).is_err());
    assert!(
        store
            .add_file_tray_items(&tray.id, &[(PathBuf::from("relative"), old.1)])
            .is_err()
    );
    let previous = store.list_file_trays().unwrap()[0].items[0].id.clone();
    store.remove_file_tray_item(&previous).unwrap();
    store.add_file_tray_items(&tray.id, &[replacement]).unwrap();
    assert_ne!(store.list_file_trays().unwrap()[0].items[0].id, previous);
}

#[test]
fn edited_tray_source_prepares_current_content_without_rebinding_its_reference() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let tray = store.create_file_tray("Work").unwrap();
    let original = source(root.path(), "document.txt");
    store
        .add_file_tray_items(&tray.id, std::slice::from_ref(&original))
        .unwrap();
    let items = store.list_file_trays().unwrap().remove(0).items;
    std::fs::write(&original.0, b"edited content on the original object").unwrap();
    let target = root.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let sources = transfer_sources(&items).unwrap();
    let plan = prepare_transfer(&sources, target, false, ConflictStrategy::Abort).unwrap();
    assert_eq!(
        plan.items()[0].source_identity,
        Some(ObjectIdentity::read(&original.0).unwrap())
    );
    assert_eq!(store.list_file_trays().unwrap()[0].items, items);
}

#[test]
fn transfer_sources_validates_all_items_and_deduplicates_by_path_and_object() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let first = store.create_file_tray("First").unwrap();
    let second = store.create_file_tray("Second").unwrap();
    let a = source(root.path(), "a");
    let folder = root.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    let same_name = source(&folder, "a");
    store
        .add_file_tray_items(&first.id, &[a.clone(), same_name.clone()])
        .unwrap();
    store
        .add_file_tray_items(&second.id, std::slice::from_ref(&a))
        .unwrap();
    let items: Vec<_> = store
        .list_file_trays()
        .unwrap()
        .into_iter()
        .flat_map(|t| t.items)
        .collect();
    assert_eq!(
        transfer_sources(&items).unwrap(),
        vec![a.clone(), same_name]
    );
    std::fs::write(&a.0, b"same object changed content").unwrap();
    assert_eq!(
        transfer_sources(&items).unwrap().len(),
        2,
        "same_object permits metadata changes"
    );
    let mut forged = items[0].clone();
    forged.identity.inode += 1;
    assert_eq!(
        transfer_sources(&[items[0].clone(), forged])
            .unwrap_err()
            .kind,
        AppErrorKind::SourceChanged
    );
    let mut relative = items[0].clone();
    relative.location = Location::Local("relative".into());
    assert!(transfer_sources(&[relative]).is_err());
    let mut remote = items[0].clone();
    remote.location = Location::Remote {
        connection: ConnectionId("remote".into()),
        path: "/item".into(),
    };
    assert!(transfer_sources(&[remote]).is_err());
    std::fs::remove_file(&a.0).unwrap();
    assert!(transfer_sources(&items).is_err());
    std::fs::write(&a.0, b"different replacement").unwrap();
    assert!(transfer_sources(&items).is_err());
}

fn record_effect(
    store: &Store,
    id: &str,
    item: &FileTrayItem,
    action: ActionKind,
    outcome: ItemOutcome,
    retained: bool,
) {
    store
        .append_history(
            &OperationResult {
                operation_id: id.into(),
                state: TaskState::Partial,
                effects: vec![OperationEffect {
                    operation_id: id.into(),
                    item_id: "operation-item".into(),
                    action,
                    source: Some(item.location.local_path().unwrap().to_path_buf()),
                    requested_destination: None,
                    actual_destination: None,
                    source_before: Some(item.identity.clone()),
                    source_after: retained.then(|| item.identity.clone()),
                    destination_before: None,
                    destination_after: None,
                    source_parent_identity: None,
                    destination_parent_identity: None,
                    outcome,
                    source_retained: retained,
                    overwritten: false,
                    error: None,
                    undo: UndoEligibility::Unavailable("fixture".into()),
                    undo_state: UndoState::NotRequested,
                    outputs: vec![],
                    warnings: vec![],
                    undo_completed: vec![],
                    undo_pending: None,
                }],
                warnings: vec![],
            },
            "manual",
            "Transfer",
        )
        .unwrap();
}

#[test]
fn cleanup_uses_recorded_effects_and_preserves_copy_skip_failure_cancel_and_retained_source() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let tray = store.create_file_tray("Items").unwrap();
    let cases = [
        (ActionKind::Copy, ItemOutcome::Copied, false),
        (ActionKind::Move, ItemOutcome::CopiedCrossDevice, true),
        (ActionKind::Move, ItemOutcome::Moved, true),
        (ActionKind::Move, ItemOutcome::SkippedConflict, false),
        (ActionKind::Move, ItemOutcome::SkippedSameDirectory, false),
        (ActionKind::Move, ItemOutcome::Failed, false),
        (ActionKind::Move, ItemOutcome::Cancelled, false),
        (ActionKind::Rename, ItemOutcome::Moved, false),
    ];
    for (index, (action, outcome, retained)) in cases.into_iter().enumerate() {
        store.clear_file_tray(&tray.id).unwrap();
        store
            .add_file_tray_items(&tray.id, &[source(root.path(), &format!("case{index}"))])
            .unwrap();
        let items = store.list_file_trays().unwrap()[0].items.clone();
        let id = format!("operation{index}");
        record_effect(&store, &id, &items[0], action, outcome, retained);
        assert_eq!(store.reconcile_file_tray_move(&id, &items).unwrap(), 0);
        assert_eq!(store.list_file_trays().unwrap()[0].items.len(), 1);
    }
    let items = store.list_file_trays().unwrap()[0].items.clone();
    assert!(
        store
            .reconcile_file_tray_move("not-recorded", &items)
            .is_err()
    );
}

#[test]
fn real_recorded_move_removes_only_submitted_refs_across_trays_and_copy_preserves_them() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let first = store.create_file_tray("First").unwrap();
    let second = store.create_file_tray("Second").unwrap();
    let a = source(root.path(), "a");
    let b = source(root.path(), "b");
    store
        .add_file_tray_items(&first.id, &[a.clone(), b.clone()])
        .unwrap();
    store
        .add_file_tray_items(&second.id, std::slice::from_ref(&a))
        .unwrap();
    let submitted = vec![store.list_file_trays().unwrap()[0].items[0].clone()];
    let copy_target = root.path().join("copy");
    let move_target = root.path().join("move");
    std::fs::create_dir(&copy_target).unwrap();
    std::fs::create_dir(&move_target).unwrap();
    let copy = prepare_operation(
        FileOperation::Copy {
            sources: vec![a.0.clone()],
            target_dir: copy_target,
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let copied = execute_recorded_operation(
        &store,
        &copy,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        "manual",
        "Copy",
    )
    .unwrap();
    assert_eq!(
        store
            .reconcile_file_tray_move(&copied.operation_id, &submitted)
            .unwrap(),
        0
    );
    let plan = prepare_operation(
        FileOperation::Move {
            sources: vec![a.0.clone()],
            target_dir: move_target,
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let moved = execute_recorded_operation(
        &store,
        &plan,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        "manual",
        "Move",
    )
    .unwrap();
    assert_eq!(moved.effects[0].outcome, ItemOutcome::Moved);
    assert!(!moved.effects[0].source_retained);
    assert_eq!(
        store
            .reconcile_file_tray_move(&moved.operation_id, &submitted)
            .unwrap(),
        1
    );
    let trays = store.list_file_trays().unwrap();
    assert_eq!(trays[0].items.len(), 1);
    assert_eq!(trays[0].items[0].location, Location::Local(b.0));
    assert_eq!(
        trays[1].items.len(),
        1,
        "unsubmitted duplicate reference remains"
    );
}

#[test]
fn delayed_cleanup_cannot_remove_readded_or_forged_references() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let tray = store.create_file_tray("Items").unwrap();
    let a = source(root.path(), "a");
    store
        .add_file_tray_items(&tray.id, std::slice::from_ref(&a))
        .unwrap();
    let old = store.list_file_trays().unwrap()[0].items.clone();
    record_effect(
        &store,
        "older",
        &old[0],
        ActionKind::Move,
        ItemOutcome::Moved,
        false,
    );
    record_effect(
        &store,
        "newer",
        &old[0],
        ActionKind::Move,
        ItemOutcome::Moved,
        false,
    );
    assert_eq!(store.reconcile_file_tray_move("newer", &old).unwrap(), 1);
    store.add_file_tray_items(&tray.id, &[a]).unwrap();
    let current = store.list_file_trays().unwrap()[0].items.clone();
    assert_ne!(old[0].id, current[0].id);
    assert_eq!(store.reconcile_file_tray_move("older", &old).unwrap(), 0);
    let mut forged = current.clone();
    forged[0].identity.inode += 1;
    assert_eq!(store.reconcile_file_tray_move("older", &forged).unwrap(), 0);
    forged = current.clone();
    forged[0].tray_id = "different-tray".into();
    assert_eq!(store.reconcile_file_tray_move("older", &forged).unwrap(), 0);
    assert_eq!(store.list_file_trays().unwrap()[0].items, current);
}

#[test]
fn cleanup_checks_recorded_source_identity_and_undo_state() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let store = Store::open(&path).unwrap();
    let tray = store.create_file_tray("Items").unwrap();
    store
        .add_file_tray_items(&tray.id, &[source(root.path(), "a")])
        .unwrap();
    let submitted = store.list_file_trays().unwrap()[0].items.clone();
    let mut different = submitted[0].clone();
    different.identity.inode += 1;
    record_effect(
        &store,
        "different-object",
        &different,
        ActionKind::Move,
        ItemOutcome::Moved,
        false,
    );
    assert_eq!(
        store
            .reconcile_file_tray_move("different-object", &submitted)
            .unwrap(),
        0
    );
    different = submitted[0].clone();
    different.location = Location::Local(root.path().join("different-path"));
    record_effect(
        &store,
        "different-path",
        &different,
        ActionKind::Move,
        ItemOutcome::Moved,
        false,
    );
    assert_eq!(
        store
            .reconcile_file_tray_move("different-path", &submitted)
            .unwrap(),
        0
    );
    record_effect(
        &store,
        "undone",
        &submitted[0],
        ActionKind::Move,
        ItemOutcome::Moved,
        false,
    );
    Connection::open(path)
        .unwrap()
        .execute(
            "UPDATE operation_sessions SET status='undone',can_undo=0 WHERE id='undone'",
            [],
        )
        .unwrap();
    assert_eq!(
        store
            .reconcile_file_tray_move("undone", &submitted)
            .unwrap(),
        0
    );
    assert_eq!(store.list_file_trays().unwrap()[0].items, submitted);
}
