use aether_core::{
    AppErrorKind, Settings, Store,
    import::{commit_import, inspect_import},
    theme_plugins::{ThemePackage, ThemeRegistry},
    workbench::{WorkbenchProfile, WorkbenchProfiles},
};
use serde_json::{Value, json};

#[test]
fn surface_seeds_use_the_existing_settings_store_and_public_import() {
    let mut settings = Settings::default();
    settings.set("surfaceSeed", json!("#425066")).unwrap();
    settings
        .set(
            "customColorPalettes",
            json!([{"id":"contrast","name":"Contrast","accentColor":"#C04851",
                "surfaceSeed":"#425066","colors":{"colorIcon":"#12345680"}}]),
        )
        .unwrap();
    let store = Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    let loaded = store.load_settings().unwrap();
    let exported = store.export_public().unwrap();
    let (imported, warnings) = Settings::from_legacy(&exported["settings"]).unwrap();
    assert!(
        !warnings
            .iter()
            .any(|warning| warning.contains("surfaceSeed"))
    );
    for key in ["surfaceSeed", "customColorPalettes"] {
        assert_eq!(loaded.values[key], settings.values[key]);
        assert_eq!(imported.values[key], settings.values[key]);
    }
    let (legacy, _) = Settings::from_legacy(&json!({"accentColor":"#789262"})).unwrap();
    assert!(legacy.values.get("surfaceSeed").is_none_or(Value::is_null));
    settings.set("surfaceSeed", Value::Null).unwrap();
    settings.validate().unwrap();
}

#[test]
fn invalid_surface_seeds_are_rejected_by_set_and_import_atomically() {
    for value in [
        json!("#12345680"),
        json!("#１２３４５６"),
        json!("red"),
        json!(true),
    ] {
        let mut settings = Settings::default();
        let before = settings.values.clone();
        assert!(settings.set("surfaceSeed", value.clone()).is_err());
        assert_eq!(settings.values, before);
        assert!(Settings::from_legacy(&json!({"surfaceSeed":value})).is_err());
        let palette = json!([{"id":"bad","name":"Bad","accentColor":"#789262",
            "surfaceSeed":value,"colors":{}}]);
        assert!(
            settings
                .set("customColorPalettes", palette.clone())
                .is_err()
        );
        assert!(Settings::from_legacy(&json!({"customColorPalettes":palette})).is_err());
    }
}

#[test]
fn saved_palettes_validate_optional_surface_seeds() {
    for surface in [json!("#12345680"), json!("red"), json!(false)] {
        let palettes = json!([{"id":"bad","name":"Bad","accentColor":"#789262",
            "surfaceSeed":surface,"colors":{}}]);
        assert!(
            Settings::default()
                .set("customColorPalettes", palettes)
                .is_err()
        );
    }
}

#[test]
fn explicitly_selecting_base_accent_clears_surface_only_after_validation() {
    let mut settings = Settings::default();
    settings.set("surfaceSeed", json!("#425066")).unwrap();
    let before = settings.values.clone();
    assert!(settings.set("accentColor", json!("invalid")).is_err());
    assert_eq!(settings.values, before);
    settings.set("accentColor", json!("#78D7C1")).unwrap();
    assert!(
        settings
            .values
            .get("surfaceSeed")
            .is_none_or(Value::is_null)
    );
}

#[test]
fn workbench_captures_base_surface_and_old_profiles_clear_it() {
    let mut current = Settings::default();
    current.set("surfaceSeed", json!("#425066")).unwrap();
    let profile = WorkbenchProfile::capture("new".into(), "New".into(), &current, vec![]).unwrap();
    assert_eq!(profile.settings["surfaceSeed"], "#425066");
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile).unwrap();
    profiles.activate(Some("new")).unwrap();
    assert_eq!(
        profiles
            .apply(&Settings::default())
            .unwrap()
            .settings
            .string("surfaceSeed"),
        "#425066"
    );
    let legacy = json!({"schemaVersion":1,"profile":{"id":"old","name":"Old",
        "settings":{"accentColor":"#789262"},"sidebar":null,"commandOrder":[]}});
    profiles
        .import(&serde_json::to_vec(&legacy).unwrap())
        .unwrap();
    for active in [None, Some("old")] {
        profiles.activate(active).unwrap();
        let applied = profiles.apply(&current).unwrap();
        assert!(
            applied
                .settings
                .values
                .get("surfaceSeed")
                .is_none_or(Value::is_null)
        );
    }
}

#[test]
fn missing_workbench_theme_uses_only_its_legacy_main_seed_snapshot() {
    let package = ThemePackage::parse(include_bytes!(
        "../../../plugins/themes/chinese-colors.json"
    ))
    .unwrap();
    let mut themes = ThemeRegistry::default();
    themes.install(package.clone(), true).unwrap();
    themes.set_enabled(&package.id, true).unwrap();
    themes.select(&package.id, "zhuqing-ouhe").unwrap();
    let mut source = Settings::default();
    source.set("surfaceSeed", json!("#425066")).unwrap();
    source
        .set("themePlugins", serde_json::to_value(themes).unwrap())
        .unwrap();
    let mut profiles = WorkbenchProfiles::default();
    profiles
        .upsert(WorkbenchProfile::capture("theme".into(), "Theme".into(), &source, vec![]).unwrap())
        .unwrap();
    profiles.activate(Some("theme")).unwrap();
    let mut current = Settings::default();
    current.set("surfaceSeed", json!("#A7535A")).unwrap();
    let applied = profiles.apply(&current).unwrap();
    assert_eq!(applied.missing_plugins, [package.id]);
    assert_eq!(applied.settings.string("accentColor"), "#257552");
    assert!(
        applied
            .settings
            .values
            .get("surfaceSeed")
            .is_none_or(Value::is_null)
    );
}

#[test]
fn native_single_seed_backup_clears_a_later_surface_seed_after_confirmed_import() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("single-seed-backup.json");
    let store = Store::open_memory().unwrap();
    let mut settings = Settings::default();
    settings.set("accentColor", json!("#789262")).unwrap();
    let mut settings = store.save_settings(&settings, 0).unwrap();
    let backup = store.export_public().unwrap();
    assert!(backup["settings"].get("surfaceSeed").is_none());
    std::fs::write(&path, serde_json::to_vec(&backup).unwrap()).unwrap();
    settings.set("surfaceSeed", json!("#425066")).unwrap();
    store.save_settings(&settings, settings.revision).unwrap();

    let plan = inspect_import(&store, &[path]).unwrap();
    let preview = plan.settings_preview().clone();
    assert_eq!(
        store.load_settings().unwrap().string("surfaceSeed"),
        "#425066"
    );
    let report = commit_import(&store, plan.confirm()).unwrap();
    let restored = store.load_settings().unwrap();
    assert!(report.settings_changed);
    assert!(
        restored
            .values
            .get("surfaceSeed")
            .is_none_or(Value::is_null)
    );
    assert!(preview.values.get("surfaceSeed").is_none_or(Value::is_null));
    assert_eq!(restored.string("accentColor"), "#789262");
}

#[test]
fn native_contrast_backup_preserves_its_explicit_surface_seed() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("contrast-backup.json");
    let source = Store::open_memory().unwrap();
    let mut settings = Settings::default();
    settings.set("accentColor", json!("#789262")).unwrap();
    settings.set("surfaceSeed", json!("#A7535A")).unwrap();
    source.save_settings(&settings, 0).unwrap();
    std::fs::write(
        &path,
        serde_json::to_vec(&source.export_public().unwrap()).unwrap(),
    )
    .unwrap();
    let target = Store::open_memory().unwrap();
    settings.set("surfaceSeed", json!("#425066")).unwrap();
    target.save_settings(&settings, 0).unwrap();
    let plan = inspect_import(&target, &[path]).unwrap();
    assert_eq!(plan.settings_preview().string("surfaceSeed"), "#A7535A");
    commit_import(&target, plan.confirm()).unwrap();
    let restored = target.load_settings().unwrap();
    assert_eq!(restored.string("accentColor"), "#789262");
    assert_eq!(restored.string("surfaceSeed"), "#A7535A");
}

#[test]
fn partial_import_without_an_accent_keeps_the_existing_surface_seed() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("font-only.json");
    let store = Store::open_memory().unwrap();
    let mut settings = Settings::default();
    settings.set("surfaceSeed", json!("#425066")).unwrap();
    store.save_settings(&settings, 0).unwrap();
    std::fs::write(
        &path,
        br#"{"format":"aether-gpui","settings":{"fontSize":18}}"#,
    )
    .unwrap();
    let plan = inspect_import(&store, &[path]).unwrap();
    assert_eq!(plan.settings_preview().string("surfaceSeed"), "#425066");
    commit_import(&store, plan.confirm()).unwrap();
    let restored = store.load_settings().unwrap();
    assert_eq!(restored.string("surfaceSeed"), "#425066");
    assert_eq!(
        restored.string("accentColor"),
        settings.string("accentColor")
    );
    assert_eq!(restored.number("fontSize"), 18.);
}

#[test]
fn legacy_accent_only_import_clears_the_existing_surface_seed() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("legacy-theme.json");
    let store = Store::open_memory().unwrap();
    let mut settings = Settings::default();
    settings.set("surfaceSeed", json!("#425066")).unwrap();
    store.save_settings(&settings, 0).unwrap();
    std::fs::write(&path, br##"{"theme":{"accentColor":"#789262"}}"##).unwrap();
    let plan = inspect_import(&store, &[path]).unwrap();
    commit_import(&store, plan.confirm()).unwrap();
    let restored = store.load_settings().unwrap();
    assert_eq!(restored.string("accentColor"), "#789262");
    assert!(
        restored
            .values
            .get("surfaceSeed")
            .is_none_or(Value::is_null)
    );
}

#[test]
fn imported_surface_normalization_respects_review_exclusion_and_settings_cas() {
    for exclude in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("single-seed.json");
        let store = Store::open_memory().unwrap();
        let backup = store.export_public().unwrap();
        std::fs::write(&path, serde_json::to_vec(&backup).unwrap()).unwrap();
        let mut settings = store.load_settings().unwrap();
        settings.set("surfaceSeed", json!("#425066")).unwrap();
        let mut settings = store.save_settings(&settings, settings.revision).unwrap();
        let mut plan = inspect_import(&store, &[path]).unwrap();
        if exclude {
            plan.exclude_settings();
            let report = commit_import(&store, plan.confirm()).unwrap();
            assert!(!report.settings_changed);
        } else {
            settings.set("surfaceSeed", json!("#A7535A")).unwrap();
            store.save_settings(&settings, settings.revision).unwrap();
            assert_eq!(
                commit_import(&store, plan.confirm()).unwrap_err().kind,
                AppErrorKind::Conflict
            );
        }
        assert_eq!(
            store.load_settings().unwrap().string("surfaceSeed"),
            if exclude { "#425066" } else { "#A7535A" }
        );
    }
}
