mod support;

use aether_core::{history::HistoryQuery, operations::*, *};
use rusqlite::{Connection, params};
use std::path::{Path, PathBuf};
use support::{TestAtomic, TestTrash};

fn v2_store(path: &Path) -> Connection {
    let database = Connection::open(path).unwrap();
    database
        .execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    database
        .execute_batch(include_str!("../src/storage/schema-v2.sql"))
        .unwrap();
    database
        .execute_batch("PRAGMA wal_autocheckpoint=0;")
        .unwrap();
    database
}

fn backups(root: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().contains(".v2-backup-"))
        .collect()
}

#[test]
fn v2_upgrade_preserves_history_effects_collections_trays_and_wal_backup() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let database = v2_store(&path);
    database
        .execute(
            "INSERT INTO settings VALUES(1,1,9,?1,10)",
            [r#"{"showHiddenFiles":true}"#],
        )
        .unwrap();
    let location = Location::Local(root.path().join("keep.txt"));
    database
        .execute(
            "INSERT INTO collection_items VALUES('favorites','',?1,?2,0,NULL)",
            params![
                location.stable_key(),
                serde_json::to_string(&location).unwrap()
            ],
        )
        .unwrap();
    database
        .execute("INSERT INTO file_trays VALUES('kept-tray','Kept',0)", [])
        .unwrap();

    let memory = Store::open_memory().unwrap();
    let created = root.path().join("created.txt");
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "created.txt".into(),
            contents: b"keep".to_vec(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap();
    let result = execute_recorded_operation(
        &memory,
        &plan.confirm(),
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        "manual",
        "Create file",
    )
    .unwrap();
    let mut history = memory
        .history_session(&result.operation_id)
        .unwrap()
        .unwrap();
    let effects = std::mem::take(&mut history.effects);
    database.execute("INSERT INTO operation_sessions VALUES(?1,?2,'manual','create-file','success','Native',1,'created',?3)", params![history.id, history.timestamp_ms, serde_json::to_string(&history).unwrap()]).unwrap();
    database
        .execute(
            "INSERT INTO operation_effects VALUES(?1,0,'ok','not-requested',?2)",
            params![history.id, serde_json::to_string(&effects[0]).unwrap()],
        )
        .unwrap();

    let store = Store::open(&path).unwrap();
    assert_eq!(
        database
            .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        i64::from(aether_core::storage::DATABASE_SCHEMA_VERSION)
    );
    assert_eq!(store.load_settings().unwrap().revision, 9);
    assert!(store.load_settings().unwrap().bool("showHiddenFiles"));
    assert_eq!(store.favorites().unwrap(), [location]);
    assert_eq!(store.list_file_trays().unwrap()[0].name, "Kept");
    let restored = store.history_session(&history.id).unwrap().unwrap();
    assert_eq!(restored.effects.len(), 1);
    assert_eq!(
        restored.effects[0].actual_destination,
        effects[0].actual_destination
    );
    assert!(restored.can_undo);
    assert_eq!(
        database
            .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| r
                .get::<_, i64>(
                0
            ))
            .unwrap(),
        0
    );
    let old = Connection::open(backups(root.path()).pop().unwrap()).unwrap();
    assert_eq!(
        old.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert_eq!(
        old.query_row("SELECT revision FROM settings", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        9
    );
    assert_eq!(
        old.query_row("SELECT count(*) FROM operation_effects", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        old.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );

    let identity = ObjectIdentity::read(&created).unwrap();
    let delete =
        prepare_permanent_delete(&[(created.clone(), identity)], &CancelToken::new()).unwrap();
    let deleted = execute_recorded_operation(
        &store,
        &delete.confirm(),
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        "manual",
        "Delete permanently",
    )
    .unwrap();
    let page = store
        .history_page(&HistoryQuery {
            category: Some("delete".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.records[0].id, deleted.operation_id);
    assert_eq!(page.records[0].effects[0].outcome, ItemOutcome::Deleted);
    assert!(!page.records[0].can_undo);
    assert!(store.active_operations().unwrap().is_empty());
    drop(store);
    assert_eq!(
        Store::open(&path)
            .unwrap()
            .history_page(&HistoryQuery::default())
            .unwrap()
            .total,
        2
    );
    assert_eq!(backups(root.path()).len(), 1);
}

#[test]
fn failed_v2_upgrade_rolls_back_without_losing_old_data() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("app.sqlite3");
    let database = v2_store(&path);
    database.execute_batch("CREATE TABLE operation_sessions_v3(sentinel TEXT); INSERT INTO operation_sessions_v3 VALUES('keep'); INSERT INTO file_trays VALUES('kept','Kept',0);").unwrap();
    assert!(Store::open(&path).is_err());
    assert_eq!(
        database
            .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert_eq!(
        database
            .query_row("SELECT sentinel FROM operation_sessions_v3", [], |r| r
                .get::<_, String>(
                0
            ))
            .unwrap(),
        "keep"
    );
    assert_eq!(
        database
            .query_row("SELECT name FROM file_trays", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "Kept"
    );
    let backup = Connection::open(backups(root.path()).pop().unwrap()).unwrap();
    assert_eq!(
        backup
            .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        2
    );
}

#[test]
fn history_constraint_errors_are_reported_and_duplicate_ids_remain_idempotent() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "created.txt".into(),
            contents: b"keep".to_vec(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap();
    let mut result = execute_operation(
        &plan.confirm(),
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
    );
    store
        .append_history(&result, "manual", "Create file")
        .unwrap();
    store
        .append_history(&result, "manual", "Create file")
        .unwrap();
    assert_eq!(
        store.history_page(&HistoryQuery::default()).unwrap().total,
        1
    );
    result.operation_id.clear();
    assert!(
        store
            .append_history(&result, "manual", "Invalid id")
            .is_err()
    );
    assert_eq!(
        store.history_page(&HistoryQuery::default()).unwrap().total,
        1
    );
}
