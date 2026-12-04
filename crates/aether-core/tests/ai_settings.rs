use aether_core::Store;
use aether_core::{AppErrorKind, Settings, ai::parse_settings_plan};
use serde_json::json;

fn proposal(settings: &Settings, changes: serde_json::Value) -> aether_core::ai::SettingsPlan {
    parse_settings_plan(
        &json!({"schemaVersion":1,"summary":"Change appearance","changes":changes}).to_string(),
        settings,
    )
    .unwrap()
}

#[test]
fn plans_reject_unknown_duplicate_out_of_range_and_local_wallpaper_fields() {
    let settings = Settings::default();
    for changes in [
        json!([{"key":"terminalScripts","value":[]}]),
        json!([{"key":"mode","value":"dark"},{"key":"mode","value":"light"}]),
        json!([{"key":"mode","value":"system"}]),
        json!([{"key":"fontSize","value":900}]),
        json!([{"key":"fontWeight","value":"600"}]),
        json!([{"key":"wallpaperUrl","value":"file:///etc/passwd"}]),
        json!([{"key":"wallpaperUrl","value":"https://user:pass@example.test/image.png"}]),
        json!([{"key":"mode","value":"dark","before":"light"}]),
    ] {
        assert!(
            parse_settings_plan(
                &json!({"schemaVersion":1,"summary":"test","changes":changes}).to_string(),
                &settings
            )
            .is_err(),
            "accepted {changes}"
        );
    }
    assert!(
        parse_settings_plan(
            r#"{"schemaVersion":1,"schemaVersion":1,"summary":"x","changes":[]}"#,
            &settings
        )
        .is_err()
    );
    assert_eq!(
        aether_core::ai::settings_prompt_values(&settings)
            .as_object()
            .unwrap()
            .len(),
        4
    );
}

#[test]
fn preview_cancel_commit_backup_and_duplicate_confirmation_are_atomic() {
    let store = Store::open_memory().unwrap();
    let original = store.load_settings().unwrap();
    let plan = proposal(
        &original,
        json!([{"key":"mode","value":"dark"},{"key":"fontWeight","value":600}]),
    );
    assert_eq!(store.load_settings().unwrap().revision, 0);
    assert!(store.settings_changes(100).unwrap().is_empty());
    let confirmed = plan.confirm();
    let saved = store.apply_settings_plan(&confirmed, &[]).unwrap();
    assert_eq!(saved.string("mode"), "dark");
    assert_eq!(saved.number("fontWeight"), 600.);
    assert_eq!(
        store.apply_settings_plan(&confirmed, &[]).unwrap().revision,
        1
    );
    let records = store.settings_changes(100).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].changes.len(), 2);
    assert_eq!(
        store.settings_change_backup(&records[0].id).unwrap()["settings"],
        json!(original.values)
    );
}

#[test]
fn undo_preserves_later_unrelated_settings_and_rejects_touched_field_conflicts() {
    let store = Store::open_memory().unwrap();
    let original = store.load_settings().unwrap();
    let saved = store
        .apply_settings_plan(
            &proposal(&original, json!([{"key":"mode","value":"dark"}])).confirm(),
            &[],
        )
        .unwrap();
    let id = store.settings_changes(1).unwrap()[0].id.clone();
    let mut manual = saved;
    manual.set("fontSize", json!(18)).unwrap();
    let manual = store.save_settings(&manual, manual.revision).unwrap();
    let undo = store.preview_settings_undo(&id).unwrap().confirm();
    let restored = store.apply_settings_plan(&undo, &[]).unwrap();
    assert_eq!(restored.string("mode"), original.string("mode"));
    assert_eq!(restored.number("fontSize"), 18.);
    assert_eq!(restored.revision, manual.revision + 1);
    assert!(store.preview_settings_undo(&id).is_err());
    let saved = store
        .apply_settings_plan(
            &proposal(&restored, json!([{"key":"mode","value":"dark"}])).confirm(),
            &[],
        )
        .unwrap();
    let id = store.settings_changes(1).unwrap()[0].id.clone();
    let mut manual = saved;
    manual.set("mode", json!("light")).unwrap();
    store.save_settings(&manual, manual.revision).unwrap();
    let error = store.preview_settings_undo(&id).unwrap_err();
    assert_eq!(error.kind, AppErrorKind::Conflict);
    assert!(error.detail.contains("mode"));
}

#[test]
fn stale_review_and_journal_write_failure_leave_preferences_unchanged() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("profile.sqlite3");
    let store = Store::open(&path).unwrap();
    let original = store.load_settings().unwrap();
    let stale = proposal(&original, json!([{"key":"mode","value":"dark"}])).confirm();
    let current = store.save_settings(&original, 0).unwrap();
    assert_eq!(
        store.apply_settings_plan(&stale, &[]).unwrap_err().kind,
        AppErrorKind::Conflict
    );
    let database = rusqlite::Connection::open(path).unwrap();
    database.execute_batch("CREATE TRIGGER fail_settings_journal BEFORE INSERT ON settings_changes BEGIN SELECT RAISE(ABORT,'injected journal failure'); END;").unwrap();
    let plan = proposal(&current, json!([{"key":"mode","value":"dark"}])).confirm();
    assert!(store.apply_settings_plan(&plan, &[]).is_err());
    assert_eq!(store.load_settings().unwrap().values, current.values);
    assert_eq!(store.load_settings().unwrap().revision, current.revision);
    assert!(store.settings_changes(100).unwrap().is_empty());
}

#[test]
fn wallpaper_assets_and_undo_survive_reopening_without_network() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("profile.sqlite3");
    let asset = directory.path().join("wallpaper.png");
    std::fs::write(&asset, b"host-validated-image").unwrap();
    let url = "https://example.test/wallpaper.png";
    let store = Store::open(&path).unwrap();
    let plan = proposal(
        &store.load_settings().unwrap(),
        json!([{"key":"wallpaperUrl","value":url}]),
    )
    .confirm();
    assert!(store.apply_settings_plan(&plan, &[]).is_err());
    store
        .apply_settings_plan(&plan, &[(url.into(), asset.clone())])
        .unwrap();
    let id = store.settings_changes(1).unwrap()[0].id.clone();
    drop(store);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.settings_wallpaper(url).unwrap(), Some(asset));
    let undo = store.preview_settings_undo(&id).unwrap().confirm();
    assert_eq!(
        store
            .apply_settings_plan(&undo, &[])
            .unwrap()
            .string("wallpaperUrl"),
        ""
    );
    assert_eq!(store.settings_changes(100).unwrap().len(), 2);
}

#[test]
fn settings_change_journal_is_available_on_new_profiles() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("profile.sqlite3");
    let _store = Store::open(&path).unwrap();
    let database = rusqlite::Connection::open(path).unwrap();
    let tables: i64 = database
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='settings_changes'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        tables, 1,
        "settings changes need a transactional backup journal"
    );
}

#[test]
fn v3_upgrade_keeps_a_consistent_backup_and_public_snapshots_drop_credentials() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("v3.sqlite3");
    let database = rusqlite::Connection::open(&path).unwrap();
    database
        .execute_batch(include_str!("../src/storage/schema-v1.sql"))
        .unwrap();
    database
        .execute_batch(include_str!("../src/storage/schema-v2.sql"))
        .unwrap();
    database
        .execute_batch(include_str!("../src/storage/schema-v3.sql"))
        .unwrap();
    database
        .execute(
            "INSERT INTO settings VALUES(1,1,9,?1,10)",
            [r#"{"mode":"light"}"#],
        )
        .unwrap();
    let store = Store::open(&path).unwrap();
    assert_eq!(store.load_settings().unwrap().revision, 9);
    let backup = std::fs::read_dir(directory.path())
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .find(|path| path.to_string_lossy().contains(".v3-backup-"))
        .unwrap();
    let previous = rusqlite::Connection::open(backup).unwrap();
    assert_eq!(
        previous
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .unwrap(),
        3
    );
    assert_eq!(
        previous
            .query_row("SELECT revision FROM settings", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        9
    );
    let mut settings = store.load_settings().unwrap();
    settings.set("aiProviders",json!([{"id":"fixture","name":"Fixture","type":"ollama","model":"fixture","baseUrl":"","enabled":true,"secretId":"ai:fixture:key"}])).unwrap();
    let settings = store.save_settings(&settings, settings.revision).unwrap();
    store
        .apply_settings_plan(
            &proposal(&settings, json!([{"key":"mode","value":"dark"}])).confirm(),
            &[],
        )
        .unwrap();
    let id = &store.settings_changes(1).unwrap()[0].id;
    assert!(
        store.settings_change_backup(id).unwrap()["settings"]["aiProviders"][0]["secretId"]
            .is_null()
    );
    assert_eq!(
        store.load_settings().unwrap().values["aiProviders"][0]["secretId"],
        "ai:fixture:key"
    );
}
