use aether_core::{
    Settings, Store,
    import::{commit_import, inspect_import},
    plugins::{PluginPackage, PluginRegistry},
};
use rusqlite::Connection;
use serde_json::{Value, json};

fn legacy_registry() -> (PluginRegistry, String) {
    let package = PluginPackage::parse(include_bytes!(
        "../../../plugins/sidebar-customizer/aether-plugin.json"
    ))
    .expect("official layout package");
    let mut registry = PluginRegistry::default();
    registry.install_bundled(package).unwrap();
    registry
        .configurations
        .insert("removed.layout".into(), Default::default());
    let mut settings = Settings::default();
    settings
        .set("plugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    let payload = serde_json::to_string(&settings.values).unwrap();
    (registry, payload)
}

fn create_v4_database(path: &std::path::Path, payload: &str) {
    let connection = Connection::open(path).unwrap();
    connection
        .execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    connection
        .execute_batch(include_str!("../src/storage/schema-v2.sql"))
        .unwrap();
    connection
        .execute_batch(include_str!("../src/storage/schema-v3.sql"))
        .unwrap();
    connection
        .execute_batch(include_str!("../src/storage/schema-v4.sql"))
        .unwrap();
    connection
        .execute(
            "INSERT INTO settings(id,schema_version,revision,payload_json,updated_at_ms) VALUES(1,1,4,?1,1)",
            [payload],
        )
        .unwrap();
}

#[test]
fn v4_migration_moves_the_sidebar_registry_once_and_preserves_recoverable_data() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("plugins.sqlite3");
    let (expected, legacy_payload) = legacy_registry();
    create_v4_database(&path, &legacy_payload);

    let store = Store::open(&path).unwrap();
    assert_eq!(
        PluginRegistry::from_settings(&store.load_settings().unwrap()),
        expected
    );
    let raw = Connection::open(&path).unwrap();
    let settings: Value = raw
        .query_row("SELECT payload_json FROM settings WHERE id=1", [], |row| {
            row.get::<_, String>(0)
        })
        .map(|text| serde_json::from_str(&text).unwrap())
        .unwrap();
    let registry_text: String = raw
        .query_row(
            "SELECT payload_json FROM plugin_registry WHERE id=1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(settings.get("plugins").is_none());
    assert_eq!(
        serde_json::from_str::<PluginRegistry>(&registry_text).unwrap(),
        expected
    );
    assert_eq!(
        raw.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        aether_core::storage::DATABASE_SCHEMA_VERSION
    );
    assert!(directory.path().read_dir().unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".v4-backup-")
    }));

    drop(store);
    assert_eq!(
        PluginRegistry::from_settings(&Store::open(&path).unwrap().load_settings().unwrap()),
        expected
    );
}

#[test]
fn v4_migration_preserves_the_legacy_plugin_json_shape() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("legacy-shape.sqlite3");
    let package: Value = serde_json::from_slice(include_bytes!(
        "../../../plugins/sidebar-customizer/aether-plugin.json"
    ))
    .unwrap();
    let plugin_registry = json!({
        "packages": [package],
        "active": null,
        "configurations": {}
    });
    let mut settings = Settings::default();
    settings
        .values
        .insert("plugins".into(), plugin_registry.clone());
    create_v4_database(&path, &serde_json::to_string(&settings.values).unwrap());

    let store = Store::open(&path).unwrap();
    let raw = Connection::open(&path).unwrap();
    let registry: Value = raw
        .query_row(
            "SELECT payload_json FROM plugin_registry WHERE id=1",
            [],
            |row| row.get::<_, String>(0),
        )
        .map(|text| serde_json::from_str(&text).unwrap())
        .unwrap();
    assert_eq!(registry, plugin_registry);
    assert_eq!(
        PluginRegistry::from_settings(&store.load_settings().unwrap())
            .packages
            .len(),
        1
    );
}

#[test]
fn invalid_legacy_registry_rolls_back_schema_migration_without_touching_the_source_payload() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("invalid.sqlite3");
    let mut settings = Settings::default();
    settings.values.insert(
        "plugins".into(),
        json!({"packages": [{"script": "not-v1"}]}),
    );
    create_v4_database(&path, &serde_json::to_string(&settings.values).unwrap());

    assert!(Store::open(&path).is_err());
    let raw = Connection::open(&path).unwrap();
    assert_eq!(
        raw.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        4
    );
    let original: String = raw
        .query_row("SELECT payload_json FROM settings WHERE id=1", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&original).unwrap()["plugins"]["packages"][0]["script"],
        "not-v1"
    );
    let table_exists: bool = raw.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='plugin_registry')",
        [],
        |row| row.get(0),
    ).unwrap();
    assert!(!table_exists);
}

#[test]
fn settings_save_uses_one_cas_and_exports_the_canonical_plugin_registry() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.sqlite3");
    let store = Store::open(&path).unwrap();
    let mut settings = store.load_settings().unwrap();
    let (registry, _) = legacy_registry();
    settings
        .set("plugins", serde_json::to_value(registry.clone()).unwrap())
        .unwrap();
    let saved = store.save_settings(&settings, settings.revision).unwrap();
    assert!(store.save_settings(&settings, settings.revision).is_err());
    assert_eq!(
        PluginRegistry::from_settings(&store.load_settings().unwrap()),
        registry
    );

    let export = store.export_public().unwrap();
    assert_eq!(
        export["settings"]["plugins"],
        serde_json::to_value(&registry).unwrap()
    );
    assert_eq!(saved.revision, 1);
    drop(store);
    let raw = Connection::open(&path).unwrap();
    let settings_json: String = raw
        .query_row("SELECT payload_json FROM settings WHERE id=1", [], |row| {
            row.get(0)
        })
        .unwrap();
    let registry_json: String = raw
        .query_row(
            "SELECT payload_json FROM plugin_registry WHERE id=1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let persisted: Value = serde_json::from_str(&settings_json).unwrap();
    assert!(persisted.get("plugins").is_none());
    assert_eq!(
        serde_json::from_str::<PluginRegistry>(&registry_json).unwrap(),
        registry
    );
}

#[test]
fn fresh_store_keeps_plugin_registry_out_of_the_general_settings_row() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("fresh.sqlite3");
    let store = Store::open(&path).unwrap();
    let raw = Connection::open(&path).unwrap();
    let settings: String = raw
        .query_row("SELECT payload_json FROM settings WHERE id=1", [], |row| {
            row.get(0)
        })
        .unwrap();
    let settings: Value = serde_json::from_str(&settings).unwrap();
    assert!(settings.get("plugins").is_none());
    assert!(
        PluginRegistry::from_settings(&store.load_settings().unwrap())
            .packages
            .is_empty()
    );
}

#[test]
fn settings_import_cannot_forge_or_replace_trusted_bundled_provenance() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(directory.path().join("settings.sqlite3")).unwrap();
    let official = PluginPackage::parse(include_bytes!(
        "../../../plugins/sidebar-customizer/aether-plugin.json"
    ))
    .unwrap();
    let official_id = official.id.clone();
    let mut installed = PluginRegistry::default();
    installed.install_bundled(official.clone()).unwrap();
    let mut settings = store.load_settings().unwrap();
    settings
        .set("plugins", serde_json::to_value(&installed).unwrap())
        .unwrap();
    store.save_settings(&settings, settings.revision).unwrap();

    let mut forged = official;
    forged.id = "community.data-tools".into();
    forged.name = "Community Data Tools".into();
    let forged_id = forged.id.clone();
    installed.install(forged).unwrap();
    installed.bundled.insert(forged_id.clone());
    let mut imported_settings = Settings::default();
    imported_settings
        .set("plugins", serde_json::to_value(installed).unwrap())
        .unwrap();
    let import_path = directory.path().join("settings-import.json");
    std::fs::write(
        &import_path,
        serde_json::to_vec(&json!({
            "format": "aether-gpui",
            "schemaVersion": 1,
            "settings": imported_settings.values
        }))
        .unwrap(),
    )
    .unwrap();

    commit_import(
        &store,
        inspect_import(&store, &[import_path]).unwrap().confirm(),
    )
    .unwrap();

    let registry = PluginRegistry::from_settings(&store.load_settings().unwrap());
    assert!(registry.bundled.contains(&official_id));
    assert!(!registry.bundled.contains(&forged_id));
}

#[test]
fn settings_plan_and_undo_preserve_sidebar_registry_without_embedding_a_second_copy() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings-plan.sqlite3");
    let store = Store::open(&path).unwrap();
    let (registry, _) = legacy_registry();
    let mut settings = store.load_settings().unwrap();
    settings
        .set("plugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    let saved = store.save_settings(&settings, 0).unwrap();
    let plan = aether_core::ai::parse_settings_plan(
        r#"{"schemaVersion":1,"summary":"Dark","changes":[{"key":"mode","value":"dark"}]}"#,
        &saved,
    )
    .unwrap()
    .confirm();
    let changed = store.apply_settings_plan(&plan, &[]).unwrap();
    assert_eq!(PluginRegistry::from_settings(&changed), registry);
    let record = store.settings_changes(1).unwrap().remove(0);
    assert_eq!(
        store.settings_change_backup(&record.id).unwrap()["settings"]["plugins"],
        serde_json::to_value(&registry).unwrap()
    );
    let undo = store.preview_settings_undo(&record.id).unwrap().confirm();
    assert_eq!(
        PluginRegistry::from_settings(&store.apply_settings_plan(&undo, &[]).unwrap()),
        registry
    );
    let raw = Connection::open(path).unwrap();
    let payload: String = raw
        .query_row("SELECT payload_json FROM settings", [], |row| row.get(0))
        .unwrap();
    assert!(
        serde_json::from_str::<Value>(&payload)
            .unwrap()
            .get("plugins")
            .is_none()
    );
}

#[test]
fn a_connection_opened_before_migration_cannot_write_the_legacy_plugin_payload() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("legacy-writer.sqlite3");
    let (_, payload) = legacy_registry();
    create_v4_database(&path, &payload);
    let old = Connection::open(&path).unwrap();
    let mut old_write = old.prepare(
        "UPDATE settings SET revision=revision+1,payload_json=?1,updated_at_ms=2 WHERE id=1 AND revision=?2",
    ).unwrap();
    let store = Store::open(&path).unwrap();
    let before = store.load_settings().unwrap();
    let mut stale: Value = serde_json::from_str(&payload).unwrap();
    stale["plugins"]["active"] = json!("aether.sidebar-customizer");
    stale["mode"] = json!("light");
    let write = old_write.execute(rusqlite::params![
        serde_json::to_string(&stale).unwrap(),
        before.revision as i64
    ]);
    assert!(
        write.is_err(),
        "pre-migration writer reported success for discarded sidebar changes"
    );
    let after = store.load_settings().unwrap();
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.values, before.values);

    // 正规新版 writer 仍接受公开 plugins 字段，并拆分写入唯一 Registry。
    let mut current = before;
    let mut registry = PluginRegistry::from_settings(&current);
    let id = registry.packages[0].id.clone();
    registry.activate(Some(&id)).unwrap();
    current
        .set("plugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    let saved = store.save_settings(&current, current.revision).unwrap();
    assert_eq!(PluginRegistry::from_settings(&saved), registry);
    assert_eq!(
        PluginRegistry::from_settings(&store.load_settings().unwrap()),
        registry
    );
}

#[test]
fn settings_owner_rejects_replacement_inserts_and_present_null_plugin_fields() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("legacy-insert.sqlite3");
    let store = Store::open(&path).unwrap();
    let old = Connection::open(&path).unwrap();
    let before = store.load_settings().unwrap();
    for payload in [r#"{"plugins":{}}"#, r#"{"plugins":null}"#] {
        assert!(old.execute("INSERT OR REPLACE INTO settings(id,schema_version,revision,payload_json,updated_at_ms) VALUES(1,1,1,?1,1)", [payload]).is_err(), "replacement INSERT restored legacy field: {payload}");
        assert!(
            old.execute("UPDATE settings SET payload_json=?1 WHERE id=1", [payload])
                .is_err(),
            "UPDATE restored legacy field: {payload}"
        );
        let current = store.load_settings().unwrap();
        assert_eq!(current.revision, before.revision);
        assert_eq!(current.values, before.values);
    }
}

#[test]
fn reopening_an_existing_v6_profile_restores_the_plugin_owner_write_barrier() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("existing-v6.sqlite3");
    drop(Store::open(&path).unwrap());
    let old = Connection::open(&path).unwrap();
    old.execute_batch("DROP TRIGGER IF EXISTS settings_plugins_owner_insert; DROP TRIGGER IF EXISTS settings_plugins_owner_update;").unwrap();
    assert_eq!(
        old.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        aether_core::storage::DATABASE_SCHEMA_VERSION
    );
    let store = Store::open(&path).unwrap();
    assert!(
        old.execute(
            "UPDATE settings SET payload_json=?1 WHERE id=1",
            [r#"{"plugins":{}}"#]
        )
        .is_err(),
        "v6 profile was reopened without the owner barrier"
    );
    let mut settings = store.load_settings().unwrap();
    settings.set("fontSize", json!(18)).unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
}
