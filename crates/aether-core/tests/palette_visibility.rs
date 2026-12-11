use aether_core::{
    Settings, Store,
    theme_plugins::{ThemePackage, ThemeRegistry},
    workbench::{WorkbenchProfile, WorkbenchProfiles},
};
use serde_json::json;

#[test]
fn more_palettes_default_visible_and_missing_legacy_preferences_use_that_default() {
    assert_eq!(
        Settings::default().values.get("showMorePalettes"),
        Some(&json!(true))
    );
    let (legacy, _) = Settings::from_legacy(&json!({"mode":"dark"})).unwrap();
    assert_eq!(legacy.values["showMorePalettes"], true);
    let mut old = Settings::default();
    old.values.remove("showMorePalettes");
    let store = Store::open_memory().unwrap();
    store.save_settings(&old, 0).unwrap();
    assert_eq!(
        store.load_settings().unwrap().values["showMorePalettes"],
        true
    );
}

#[test]
fn visibility_round_trips_and_does_not_change_the_selected_theme_or_custom_colors() {
    let mut settings = Settings::default();
    let package = ThemePackage::parse(include_bytes!(
        "../../../plugins/themes/chinese-colors.json"
    ))
    .unwrap();
    let mut registry = ThemeRegistry::default();
    registry.install(package, true).unwrap();
    settings
        .set("themePlugins", serde_json::to_value(registry).unwrap())
        .unwrap();
    settings
        .select_theme_palette("official.chinese-colors", "sea-moonstone")
        .unwrap();
    settings.set("colorTextPrimary", json!("#203040")).unwrap();
    let theme = settings.values["themePlugins"].clone();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.sqlite3");
    for enabled in [true, false] {
        settings.set("showMorePalettes", json!(enabled)).unwrap();
        let store = Store::open(&path).unwrap();
        let revision = store.load_settings().unwrap().revision;
        store.save_settings(&settings, revision).unwrap();
        drop(store);
        let loaded = Store::open(&path).unwrap().load_settings().unwrap();
        let (imported, _) = Settings::from_legacy(&json!(loaded.values)).unwrap();
        assert_eq!(loaded.values["themePlugins"], theme);
        let expected = ThemeRegistry::from_settings(&loaded);
        for actual in [loaded, imported] {
            assert_eq!(actual.bool("showMorePalettes"), enabled);
            let registry = ThemeRegistry::from_settings(&actual);
            assert_eq!(registry.active, expected.active);
            assert_eq!(registry.active_palette(), expected.active_palette());
            assert_eq!(actual.string("colorTextPrimary"), "#203040");
        }
    }
}

#[test]
fn visibility_rejects_non_boolean_values_atomically() {
    let mut settings = Settings::default();
    settings.set("showMorePalettes", json!(true)).unwrap();
    for value in [json!("false"), json!(0), json!(null), json!({})] {
        let before = settings.values.clone();
        assert!(settings.set("showMorePalettes", value).is_err());
        assert_eq!(settings.values, before);
    }
}

#[test]
fn workbench_preserves_visibility_and_older_profiles_use_the_visible_default() {
    let mut settings = Settings::default();
    settings.set("showMorePalettes", json!(true)).unwrap();
    let mut profiles = WorkbenchProfiles::default();
    profiles
        .upsert(
            WorkbenchProfile::capture("colors".into(), "Colors".into(), &settings, vec![]).unwrap(),
        )
        .unwrap();
    let mut imported = WorkbenchProfiles::default();
    imported
        .import(&profiles.export("colors").unwrap())
        .unwrap();
    imported.activate(Some("colors")).unwrap();
    let restored = imported.apply(&Settings::default()).unwrap().settings;
    assert!(restored.bool("showMorePalettes"));
    imported.profiles[0].settings.remove("showMorePalettes");
    assert!(
        imported
            .apply(&restored)
            .unwrap()
            .settings
            .bool("showMorePalettes")
    );
}
