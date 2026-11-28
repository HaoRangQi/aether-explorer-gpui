use aether_core::{CollectionId, Location, Settings, Store};
use serde_json::json;

#[test]
fn settings_revision_and_secrets_are_enforced() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().join("app.sqlite3")).unwrap();
    let mut settings = store.load_settings().unwrap();
    settings.set("showHiddenFiles", json!(true)).unwrap();
    let saved = store.save_settings(&settings, 0).unwrap();
    assert_eq!(saved.revision, 1);
    assert!(store.save_settings(&settings, 0).is_err());
    settings
        .values
        .insert("aiApiKey".into(), json!("test-only-secret"));
    assert!(store.save_settings(&settings, 1).is_err());
    drop(store);
    assert!(
        Store::open(dir.path().join("app.sqlite3"))
            .unwrap()
            .load_settings()
            .unwrap()
            .bool("showHiddenFiles")
    );
}

#[test]
fn collections_are_deduplicated_and_missing_paths_remain() {
    let store = Store::open_memory().unwrap();
    let item = Location::Local("/nonexistent/fixture".into());
    store.set_favorite(&item, true).unwrap();
    store.set_favorite(&item, true).unwrap();
    assert_eq!(
        store.list_collection(&CollectionId::Favorites).unwrap(),
        vec![item.clone()]
    );
    store
        .assign_tags(&item, &["work".into(), "work".into(), "review".into()])
        .unwrap();
    assert_eq!(store.tags_for(&item).unwrap(), vec!["review", "work"]);
}

#[test]
fn legacy_settings_keep_values_but_disable_commands_and_drop_secrets() {
    let (settings, warnings) = Settings::from_legacy(&json!({"gridSize":200,"showHiddenFiles":true,
        "aiApiKey":"test-only-secret", "terminalScripts":[{"script":"echo fixture","enabled":true}],
        "aiProviders":[{"id":"x","name":"X","type":"openai","enabled":true,"apiKey":"test-only-secret"}]})).unwrap();
    let text = serde_json::to_string(&settings).unwrap();
    assert!(!text.contains("test-only-secret"));
    assert_eq!(settings.number("gridWidth"), 200.0);
    assert_eq!(settings.values["terminalScripts"][0]["enabled"], false);
    assert!(warnings.iter().any(|w| w.contains("credential")));
}

#[test]
fn replacing_preferences_schedules_unreferenced_ai_credentials_for_cleanup() {
    let store = Store::open_memory().unwrap();
    let mut settings = store.load_settings().unwrap();
    settings.set("aiProviders", json!([{"id":"fixture","name":"Fixture","type":"openai","enabled":true,"baseUrl":"https://example.invalid","model":"fixture","secretId":"ai:fixture:api-key:1","revision":1}])).unwrap();
    let saved = store.save_settings(&settings, settings.revision).unwrap();
    store
        .set_favorite(&Location::Local("/fixture/kept".into()), true)
        .unwrap();
    store
        .save_settings(&Settings::default(), saved.revision)
        .unwrap();
    let cleanup = store.credential_cleanup().unwrap();
    assert!(
        cleanup
            .iter()
            .any(|entry| entry.secret_id.0 == "ai:fixture:api-key:1")
    );
    assert_eq!(store.favorites().unwrap().len(), 1);
}
