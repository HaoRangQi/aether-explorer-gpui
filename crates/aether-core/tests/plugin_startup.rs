use aether_core::{AppErrorKind, Store, storage::DATABASE_SCHEMA_VERSION};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::path::Path;

fn seed(path: &Path, payload: Value) -> Connection {
    drop(Store::open(path).unwrap());
    let db = Connection::open(path).unwrap();
    db.execute(
        "UPDATE settings SET revision=7,payload_json=?1",
        [payload.to_string()],
    )
    .unwrap();
    db
}

fn raw(db: &Connection) -> (i64, Value, String) {
    db.query_row(
        "SELECT revision,s.payload_json,p.payload_json FROM settings s, plugin_registry p",
        [],
        |row| {
            let data: String = row.get(1)?;
            Ok((
                row.get(0)?,
                serde_json::from_str(&data).unwrap(),
                row.get(2)?,
            ))
        },
    )
    .unwrap()
}

fn data_version(db: &Connection) -> i64 {
    db.pragma_query_value(None, "data_version", |r| r.get(0))
        .unwrap()
}

#[test]
fn cancel_does_not_write_and_confirm_backs_up_wal_before_resetting_only_the_menu() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let db = seed(
        &path,
        json!({"mode":"dark","menuPlugins":{},"useSystemContextMenu":true}),
    );
    db.execute_batch(r#"PRAGMA wal_autocheckpoint=0; UPDATE plugin_registry SET payload_json=' {"packages":[],"configurations":{},"active":null} ';"# ).unwrap();
    let before = raw(&db);
    let original = data_version(&db);
    let plan = Store::inspect_startup(&path).unwrap().unwrap();
    assert_eq!(plan.field(), "menuPlugins");
    drop(plan);
    assert_eq!(data_version(&db), original);
    assert_eq!(raw(&db), before);
    let backup = Store::inspect_startup(&path)
        .unwrap()
        .unwrap()
        .confirm()
        .unwrap();
    assert_eq!(raw(&Connection::open(backup).unwrap()), before);
    assert_eq!(
        raw(&db),
        (
            8,
            json!({"mode":"dark","useSystemContextMenu":false}),
            before.2
        )
    );
    assert!(Store::inspect_startup(&path).unwrap().is_none());
    let settings = Store::open(&path).unwrap().load_settings().unwrap();
    assert_eq!(settings.string("mode"), "dark");
    assert!(!settings.bool("useSystemContextMenu"));
}

#[test]
fn stale_confirmation_cannot_write_even_if_revision_did_not_change() {
    for sql in [
        "UPDATE settings SET revision=8",
        "UPDATE settings SET payload_json='{}'",
        "UPDATE plugin_registry SET payload_json='{}'",
        "DELETE FROM settings; DELETE FROM plugin_registry",
        "PRAGMA user_version=100",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store.db");
        let db = seed(&path, json!({"menuPlugins":{}}));
        let plan = Store::inspect_startup(&path).unwrap().unwrap();
        db.execute_batch(sql).unwrap();
        let changed = data_version(&db);
        assert_eq!(plan.confirm().unwrap_err().kind, AppErrorKind::Conflict);
        assert_eq!(data_version(&db), changed);
        assert!(
            !dir.path().read_dir().unwrap().any(|f| f
                .unwrap()
                .file_name()
                .to_string_lossy()
                .contains("backup"))
        );
    }
}

#[test]
fn a_failed_settings_update_rolls_back_the_sidebar_and_keeps_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let db = seed(&path, json!({"mode":"dark"}));
    db.execute_batch(r#"UPDATE plugin_registry SET payload_json='{"packages":false}';
        CREATE TRIGGER reject_settings BEFORE UPDATE ON settings BEGIN SELECT RAISE(ABORT,'blocked'); END;"#).unwrap();
    let before = raw(&db);
    assert!(
        Store::inspect_startup(&path)
            .unwrap()
            .unwrap()
            .confirm()
            .is_err()
    );
    assert_eq!(raw(&db), before);
    let backup = dir
        .path()
        .read_dir()
        .unwrap()
        .flatten()
        .find(|f| f.file_name().to_string_lossy().contains("backup"))
        .unwrap();
    assert_eq!(raw(&Connection::open(backup.path()).unwrap()), before);
}

#[cfg(unix)]
#[test]
fn backup_creation_failure_leaves_original_intact() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x".repeat(216));
    let db = seed(&path, json!({"menuPlugins":{}}));
    let before = raw(&db);
    assert!(
        Store::inspect_startup(&path)
            .unwrap()
            .unwrap()
            .confirm()
            .is_err()
    );
    assert_eq!(raw(&db), before);
}

#[test]
fn new_and_legacy_stores_are_not_initialized_by_inspection() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    assert!(Store::inspect_startup(&path).unwrap().is_none());
    assert!(!path.exists());
    let db = Connection::open(&path).unwrap();
    assert!(Store::inspect_startup(&path).unwrap().is_none());
    db.execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    db.execute(
        "INSERT INTO settings VALUES(1,1,5,?1,1)",
        [r#"{"menuPlugins":{}}"#],
    )
    .unwrap();
    let plan = Store::inspect_startup(&path).unwrap().unwrap();
    assert_eq!(
        db.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
            .unwrap(),
        1
    );
    plan.confirm().unwrap();
    assert_eq!(
        Store::open(&path)
            .unwrap()
            .load_settings()
            .unwrap()
            .revision,
        6
    );
}

#[test]
fn interrupted_first_open_resumes_without_writing_during_inspection() {
    for keep_settings in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store.db");
        drop(Store::open(&path).unwrap());
        let db = Connection::open(&path).unwrap();
        let defaults = raw(&db);
        db.execute("DELETE FROM plugin_registry", []).unwrap();
        if !keep_settings {
            db.execute("DELETE FROM settings", []).unwrap();
        }
        let before = data_version(&db);
        assert!(Store::inspect_startup(&path).unwrap().is_none());
        assert_eq!(data_version(&db), before);
        Store::open(&path).unwrap().load_settings().unwrap();
        assert_eq!(raw(&db), defaults);
    }
}

#[test]
fn v5_partial_initialization_accepts_older_defaults_without_migrating_early() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let db = Connection::open(&path).unwrap();
    for sql in [
        include_str!("../src/storage/schema-v1.sql"),
        include_str!("../src/storage/schema-v2.sql"),
        include_str!("../src/storage/schema-v3.sql"),
        include_str!("../src/storage/schema-v4.sql"),
        include_str!("../src/storage/schema-v5.sql"),
    ] {
        db.execute_batch(sql).unwrap();
    }
    let payload = json!({"mode":"auto"});
    db.execute(
        "INSERT INTO settings VALUES(1,1,0,?1,1)",
        [payload.to_string()],
    )
    .unwrap();
    let before = data_version(&db);
    assert!(Store::inspect_startup(&path).unwrap().is_none());
    assert_eq!(data_version(&db), before);
    Store::open(&path).unwrap().load_settings().unwrap();
    assert_eq!(raw(&db).1, payload);
}

#[test]
fn missing_rows_do_not_hide_damaged_or_changed_profiles() {
    for sql in [
        "DELETE FROM settings",
        "DELETE FROM settings; DROP TABLE plugin_registry",
        "DELETE FROM plugin_registry; UPDATE settings SET revision=1",
        r#"DELETE FROM plugin_registry; UPDATE settings SET payload_json='{"mode":"dark"}'"#,
        r#"DELETE FROM plugin_registry; UPDATE settings SET payload_json='{"menuPlugins":{}}'"#,
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store.db");
        drop(Store::open(&path).unwrap());
        let db = Connection::open(&path).unwrap();
        db.execute_batch(sql).unwrap();
        assert!(Store::inspect_startup(&path).is_err(), "{sql}");
    }
}

#[test]
fn first_open_rolls_back_both_defaults_if_sidebar_insert_fails() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    drop(Store::open(&path).unwrap());
    let db = Connection::open(&path).unwrap();
    db.execute_batch(
        "DELETE FROM settings; DELETE FROM plugin_registry;
         CREATE TRIGGER reject_sidebar BEFORE INSERT ON plugin_registry
         BEGIN SELECT RAISE(ABORT,'blocked'); END;",
    )
    .unwrap();
    assert!(Store::open(&path).is_err());
    assert_eq!(
        db.query_row("SELECT count(*) FROM settings", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn rejects_future_unknown_or_unrelated_damage_without_repairing_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let db = seed(&path, json!({"menuPlugins":{},"mode":"bad"}));
    assert!(Store::inspect_startup(&path).is_err());
    for payload in [
        json!({"menuPlugins":{},"iconPlugins":false}),
        json!({"useSystemContextMenu":42,"menuPlugins":{}}),
        json!({"language":42,"languageOptions":false}),
    ] {
        db.execute("UPDATE settings SET payload_json=?1", [payload.to_string()])
            .unwrap();
        assert!(Store::inspect_startup(&path).is_err());
        assert_eq!(raw(&db).1, payload);
    }
    for version in [0, DATABASE_SCHEMA_VERSION + 1] {
        db.pragma_update(None, "user_version", version).unwrap();
        assert!(
            matches!(Store::inspect_startup(&path),Err(error) if error.kind==AppErrorKind::Unsupported)
        );
    }
}

#[test]
fn sidebar_repair_and_each_embedded_registry_reopen_cleanly() {
    for key in [
        "plugins",
        "themePlugins",
        "iconPlugins",
        "materialPlugins",
        "languageOptions",
        "finderPlugins",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store.db");
        let data = if key == "plugins" {
            json!({})
        } else {
            json!({key:false,"language":"fr"})
        };
        let db = seed(&path, data);
        if key == "plugins" {
            db.execute(
                "UPDATE plugin_registry SET payload_json=?1",
                [r#"{"packages":false}"#],
            )
            .unwrap();
        }
        let plan = Store::inspect_startup(&path).unwrap().unwrap();
        assert_eq!(plan.field(), key);
        plan.confirm().unwrap();
        let current = Store::open(&path).unwrap().load_settings().unwrap();
        assert_eq!(current.revision, 8);
        if key == "languageOptions" {
            assert_eq!(current.string("language"), "en");
        }
    }
}
