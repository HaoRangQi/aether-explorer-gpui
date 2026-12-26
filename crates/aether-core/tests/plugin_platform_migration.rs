use aether_core::{AppErrorKind, Store};
use rusqlite::Connection;

#[test]
fn fresh_store_has_independent_v6_code_registry_and_workbench_tables() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("platform.sqlite3");
    let _store = Store::open(&path).unwrap();
    let database = Connection::open(path).unwrap();
    assert_eq!(
        database
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        aether_core::storage::DATABASE_SCHEMA_VERSION
    );
    for table in ["code_plugin_registry", "workbench_profiles"] {
        let count: u32 = database
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1",
                [table],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1, "missing table {table}");
    }
}

fn v5_database(path: &std::path::Path) -> Connection {
    let database = Connection::open(path).unwrap();
    for sql in [
        include_str!("../src/storage/schema-v1.sql"),
        include_str!("../src/storage/schema-v2.sql"),
        include_str!("../src/storage/schema-v3.sql"),
        include_str!("../src/storage/schema-v4.sql"),
        include_str!("../src/storage/schema-v5.sql"),
    ] {
        database.execute_batch(sql).unwrap();
    }
    database
        .execute(
            "INSERT INTO settings VALUES(1,1,7,?1,10)",
            [r#"{"mode":"dark"}"#],
        )
        .unwrap();
    database
        .execute(
            "INSERT INTO plugin_registry VALUES(1,?1,10)",
            [r#"{"packages":[],"active":null,"configurations":{"removed.layout":{}}}"#],
        )
        .unwrap();
    database
}

fn backup_path(directory: &std::path::Path) -> Option<std::path::PathBuf> {
    directory
        .read_dir()
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .find(|path| path.to_string_lossy().contains(".v5-backup-"))
}

#[test]
fn v5_upgrade_preserves_sidebar_data_revision_and_one_recoverable_backup() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("v5.sqlite3");
    let database = v5_database(&path);
    let store = Store::open(&path).unwrap();
    let settings = store.load_settings().unwrap();
    assert_eq!(settings.revision, 7);
    assert_eq!(settings.string("mode"), "dark");
    assert!(
        settings.values["plugins"]["configurations"]
            .get("removed.layout")
            .is_some()
    );
    assert_eq!(
        database
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        aether_core::storage::DATABASE_SCHEMA_VERSION
    );
    let backup = backup_path(directory.path()).unwrap();
    let previous = Connection::open(&backup).unwrap();
    assert_eq!(
        previous
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        5
    );
    assert_eq!(
        previous
            .query_row("SELECT revision FROM settings", [], |row| row
                .get::<_, u32>(0))
            .unwrap(),
        7
    );
    drop(store);
    Store::open(&path).unwrap();
    assert_eq!(backup_path(directory.path()).unwrap(), backup);
    assert_eq!(
        directory
            .path()
            .read_dir()
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name().to_string_lossy().contains(".v5-backup-"))
            .count(),
        1
    );
}

#[test]
fn failed_v6_upgrade_leaves_the_v5_profile_usable_and_backup_intact() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("failure.sqlite3");
    let database = v5_database(&path);
    database.execute_batch("CREATE TABLE workbench_profiles(sentinel TEXT); INSERT INTO workbench_profiles VALUES('keep');").unwrap();
    assert!(Store::open(&path).is_err());
    assert_eq!(
        database
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        5
    );
    assert_eq!(
        database
            .query_row("SELECT sentinel FROM workbench_profiles", [], |row| row
                .get::<_, String>(
                0
            ))
            .unwrap(),
        "keep"
    );
    assert_eq!(
        database
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name='code_plugin_registry'",
                [],
                |row| row.get::<_, u32>(0)
            )
            .unwrap(),
        0
    );
    let previous = Connection::open(backup_path(directory.path()).unwrap()).unwrap();
    assert_eq!(
        previous
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        5
    );
}

#[test]
fn higher_schema_is_rejected_without_overwriting_data() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("future.sqlite3");
    let database = Connection::open(&path).unwrap();
    database.execute_batch("CREATE TABLE sentinel(value TEXT); INSERT INTO sentinel VALUES('keep'); PRAGMA user_version=10;").unwrap();
    assert_eq!(
        Store::open(&path).err().unwrap().kind,
        AppErrorKind::Unsupported
    );
    assert_eq!(
        database
            .query_row("SELECT value FROM sentinel", [], |row| row
                .get::<_, String>(0))
            .unwrap(),
        "keep"
    );
    assert!(backup_path(directory.path()).is_none());
}
