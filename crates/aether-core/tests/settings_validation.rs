use aether_core::{Settings, Store};
use serde_json::json;

#[test]
fn vertical_tab_preferences_default_to_horizontal_and_validate_boolean_values() {
    let defaults = Settings::default();
    assert_eq!(defaults.values.get("verticalTabs"), Some(&json!(false)));
    assert_eq!(
        defaults.values.get("verticalTabsCollapsed"),
        Some(&json!(false))
    );
    assert_eq!(defaults.values.get("verticalTabsWidth"), Some(&json!(180)));
    let (mut previous, _) = Settings::from_legacy(&json!({"enableMultiWindow": false})).unwrap();
    previous.set("verticalTabs", json!(true)).unwrap();
    previous.set("verticalTabsCollapsed", json!(true)).unwrap();
    assert!(previous.bool("verticalTabs"));
    assert!(previous.bool("verticalTabsCollapsed"));
    assert!(!previous.bool("enableMultiWindow"));
    assert!(previous.set("verticalTabs", json!("true")).is_err());
    assert!(previous.set("verticalTabsCollapsed", json!(1)).is_err());
    for width in [json!(119), json!(301), json!(180.5), json!("180")] {
        assert!(previous.set("verticalTabsWidth", width).is_err());
    }
    previous.set("verticalTabsWidth", json!(140)).unwrap();
    assert_eq!(previous.number("verticalTabsWidth"), 140.);
}

#[test]
fn vertical_tab_preferences_survive_public_export_and_confirmed_import() {
    let source = Store::open_memory().unwrap();
    let mut settings = Settings::default();
    settings.set("verticalTabs", json!(true)).unwrap();
    settings.set("verticalTabsCollapsed", json!(true)).unwrap();
    settings.set("verticalTabsWidth", json!(140)).unwrap();
    settings.set("enableMultiWindow", json!(false)).unwrap();
    source.save_settings(&settings, 0).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    std::fs::write(
        &path,
        serde_json::to_vec(&source.export_public().unwrap()).unwrap(),
    )
    .unwrap();
    let destination = Store::open_memory().unwrap();
    let plan = aether_core::import::inspect_import(&destination, &[path]).unwrap();
    aether_core::import::commit_import(&destination, plan.confirm()).unwrap();
    let restored = destination.load_settings().unwrap();
    assert!(restored.bool("verticalTabs"));
    assert!(restored.bool("verticalTabsCollapsed"));
    assert_eq!(restored.number("verticalTabsWidth"), 140.);
    assert!(!restored.bool("enableMultiWindow"));
}

#[test]
fn multi_window_defaults_on_without_overwriting_an_explicit_previous_choice() {
    assert!(Settings::default().bool("enableMultiWindow"));
    let (legacy, _) = Settings::from_legacy(&json!({"enableMultiWindow": false})).unwrap();
    assert!(!legacy.bool("enableMultiWindow"));
}

#[test]
fn permission_onboarding_is_first_launch_only_and_boolean() {
    let mut settings = Settings::default();
    assert!(!settings.bool("permissionOnboardingShown"));
    settings
        .set("permissionOnboardingShown", json!(true))
        .unwrap();
    assert!(settings.bool("permissionOnboardingShown"));
    for value in [json!("true"), json!(0), json!(null), json!({})] {
        let before = settings.values.clone();
        assert!(settings.set("permissionOnboardingShown", value).is_err());
        assert_eq!(settings.values, before);
    }
}

#[test]
fn wallpaper_enabled_defaults_on_and_round_trips_without_losing_wallpaper_preferences() {
    let mut settings = Settings::default();
    assert!(settings.bool("wallpaperEnabled"));
    settings
        .set("wallpaperUrl", json!("/tmp/wallpaper.png"))
        .unwrap();
    settings.set("wallpaperBlur", json!(50)).unwrap();
    settings.set("wallpaperEnabled", json!(false)).unwrap();
    assert!(!settings.bool("wallpaperEnabled"));
    assert_eq!(settings.string("wallpaperUrl"), "/tmp/wallpaper.png");
    assert_eq!(settings.number("wallpaperBlur"), 50.);

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.sqlite3");
    let store = aether_core::Store::open(&path).unwrap();
    store.save_settings(&settings, 0).unwrap();
    drop(store);
    let loaded = aether_core::Store::open(&path)
        .unwrap()
        .load_settings()
        .unwrap();
    let (imported, _) = Settings::from_legacy(&json!(loaded.values)).unwrap();
    for current in [&loaded, &imported] {
        assert!(!current.bool("wallpaperEnabled"));
        assert_eq!(current.string("wallpaperUrl"), "/tmp/wallpaper.png");
        assert_eq!(current.number("wallpaperBlur"), 50.);
    }

    settings.values.remove("wallpaperEnabled");
    let store = aether_core::Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    assert!(store.load_settings().unwrap().bool("wallpaperEnabled"));

    let (legacy, _) = Settings::from_legacy(&json!({
        "wallpaperUrl": "/tmp/legacy.png",
        "wallpaperBlur": 25
    }))
    .unwrap();
    assert!(legacy.bool("wallpaperEnabled"));
    assert_eq!(legacy.string("wallpaperUrl"), "/tmp/legacy.png");
}

#[test]
fn wallpaper_enabled_rejects_non_boolean_values_atomically() {
    let mut settings = Settings::default();
    for value in [json!("false"), json!(0), json!(null), json!({})] {
        let before = settings.values.clone();
        assert!(settings.set("wallpaperEnabled", value).is_err());
        assert_eq!(settings.values, before);
    }
}

#[test]
fn list_columns_order_widths_and_checkboxes_round_trip_and_migrate() {
    let store = aether_core::Store::open_memory().unwrap();
    let mut previous = Settings::default();
    for key in ["listColumns", "listColumnWidths", "listCheckboxes"] {
        previous.values.remove(key);
    }
    store.save_settings(&previous, 0).unwrap();
    let mut settings = store.load_settings().unwrap();
    assert_eq!(
        settings.values["listColumns"],
        json!(["name", "modified", "size", "kind"])
    );
    assert!(settings.bool("listCheckboxes"));
    settings
        .set(
            "listColumns",
            json!([
                "ordinal",
                "created",
                "name",
                "directory",
                "tags",
                "lastOpened"
            ]),
        )
        .unwrap();
    settings
        .set(
            "listColumnWidths",
            json!({"ordinal":64,"name":360,"created":280,"directory":400,"tags":180,"lastOpened":220}),
        )
        .unwrap();
    settings.set("listCheckboxes", json!(false)).unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    let loaded = store.load_settings().unwrap();
    for key in ["listColumns", "listColumnWidths", "listCheckboxes"] {
        assert_eq!(loaded.values[key], settings.values[key]);
    }
    assert_eq!(
        Settings::from_legacy(&json!({})).unwrap().0.values["listColumns"],
        Settings::default().values["listColumns"]
    );
}

#[test]
fn list_column_settings_reject_unknown_duplicate_hidden_name_and_invalid_width_atomically() {
    let mut settings = Settings::default();
    for (key, bad) in [
        ("listColumns", json!([])),
        ("listColumns", json!(["size"])),
        ("listColumns", json!(["name", "name"])),
        ("listColumns", json!(["name", "owner"])),
        ("listColumnWidths", json!({"ordinal":39})),
        ("listColumns", json!(["name", 1])),
        ("listColumnWidths", json!({"name":159})),
        ("listColumnWidths", json!({"size":79})),
        ("listColumnWidths", json!({"size":801})),
        ("listColumnWidths", json!({"name":280.5})),
        ("listColumnWidths", json!({"name":"280"})),
        ("listColumnWidths", json!({"unknown":100})),
        ("listCheckboxes", json!("yes")),
    ] {
        let before = settings.values.clone();
        assert!(settings.set(key, bad).is_err(), "{key}");
        assert_eq!(settings.values, before);
    }
}

#[test]
fn typography_preferences_migrate_persist_and_reject_invalid_numbers_atomically() {
    let mut previous = Settings::default();
    previous.values.remove("fontSize");
    previous.values.remove("fontWeight");
    let store = aether_core::Store::open_memory().unwrap();
    store.save_settings(&previous, 0).unwrap();
    let mut settings = store.load_settings().unwrap();
    assert_eq!(settings.number("fontSize"), 14.);
    assert_eq!(settings.number("fontWeight"), 400.);
    for (key, value, invalid) in [("fontSize", 18, 21), ("fontWeight", 600, 701)] {
        settings.set(key, json!(value)).unwrap();
        for bad in [
            json!(invalid),
            json!(0),
            json!(14.5),
            json!("400"),
            json!(null),
        ] {
            let before = settings.values.clone();
            assert!(settings.set(key, bad).is_err());
            assert_eq!(settings.values, before);
        }
    }
    store.save_settings(&settings, settings.revision).unwrap();
    let loaded = store.load_settings().unwrap();
    assert_eq!(loaded.number("fontSize"), 18.);
    assert_eq!(loaded.number("fontWeight"), 600.);
    assert_eq!(
        Settings::from_legacy(&json!({}))
            .unwrap()
            .0
            .number("fontSize"),
        14.
    );
}

#[test]
fn file_view_zoom_defaults_and_previous_settings_use_one_hundred_percent() {
    let mut previous = Settings::default();
    let (legacy, _) = Settings::from_legacy(&json!({"gridWidth": 220})).unwrap();
    for key in ["listZoom", "gridZoom", "columnZoom"] {
        assert_eq!(previous.number(key), 100.);
        assert_eq!(legacy.number(key), 100.);
        previous.values.remove(key);
    }
    let store = aether_core::Store::open_memory().unwrap();
    store.save_settings(&previous, 0).unwrap();
    let loaded = store.load_settings().unwrap();
    for key in ["listZoom", "gridZoom", "columnZoom"] {
        assert_eq!(loaded.number(key), 100.);
    }
}

#[test]
fn file_view_zoom_is_independent_persisted_and_validated_atomically() {
    let mut settings = Settings::default();
    for (key, value) in [("listZoom", 50), ("gridZoom", 130), ("columnZoom", 200)] {
        settings.set(key, json!(value)).unwrap();
        let before = serde_json::to_value(&settings).unwrap();
        for invalid in [
            json!(if key == "columnZoom" { 69 } else { 49 }),
            json!(201),
            json!(100.5),
            json!("110"),
            json!(null),
        ] {
            assert!(settings.set(key, invalid).is_err(), "{key}");
            assert_eq!(serde_json::to_value(&settings).unwrap(), before);
        }
    }
    let store = aether_core::Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    let loaded = store.load_settings().unwrap();
    assert_eq!(loaded.number("listZoom"), 50.);
    assert_eq!(loaded.number("gridZoom"), 130.);
    assert_eq!(loaded.number("columnZoom"), 200.);
    assert_eq!(loaded.number("gridWidth"), 144.);
    assert_eq!(loaded.number("columnHeight"), 44.);
    assert_eq!(loaded.string("listDensity"), "normal");
}

#[test]
fn file_view_list_and_grid_zoom_allow_fifty_percent_without_widening_columns() {
    let mut settings = Settings::default();
    settings.set("gridZoom", json!(50)).unwrap();
    assert!(settings.set("gridZoom", json!(49)).is_err());
    for value in [50, 60, 70] {
        settings.set("listZoom", json!(value)).unwrap();
    }
    assert!(settings.set("listZoom", json!(49)).is_err());
    assert!(settings.set("columnZoom", json!(69)).is_err());
    settings.set("columnZoom", json!(70)).unwrap();

    let (legacy, warnings) =
        Settings::from_legacy(&json!({"gridZoom": 50, "listZoom": 50})).unwrap();
    assert_eq!(legacy.number("gridZoom"), 50.);
    assert_eq!(legacy.number("listZoom"), 50.);
    assert!(warnings.is_empty());

    let store = aether_core::Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    assert_eq!(store.load_settings().unwrap().number("gridZoom"), 50.);
}

#[test]
fn alternating_file_rows_is_enabled_by_default_and_old_settings_keep_it_enabled() {
    let defaults = Settings::default();
    assert!(defaults.bool("alternatingFileRows"));

    let (legacy, _) = Settings::from_legacy(&json!({"showHiddenFiles": true})).unwrap();
    assert!(legacy.bool("alternatingFileRows"));

    let mut previous_native = defaults.clone();
    previous_native.values.remove("alternatingFileRows");
    let previous_store = aether_core::Store::open_memory().unwrap();
    previous_store.save_settings(&previous_native, 0).unwrap();
    assert!(
        previous_store
            .load_settings()
            .unwrap()
            .bool("alternatingFileRows")
    );

    let mut settings = defaults;
    settings.set("alternatingFileRows", json!(false)).unwrap();
    assert!(!settings.bool("alternatingFileRows"));
    let store = aether_core::Store::open_memory().unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    assert!(!store.load_settings().unwrap().bool("alternatingFileRows"));
    assert!(settings.set("alternatingFileRows", json!("yes")).is_err());
}

#[test]
fn command_wheel_zoom_is_enabled_by_default_and_survives_settings_roundtrip() {
    let mut settings = Settings::default();
    assert!(settings.bool("wheelZoomEnabled"));

    let (legacy, _) = Settings::from_legacy(&json!({"showHiddenFiles": true})).unwrap();
    assert!(legacy.bool("wheelZoomEnabled"));

    settings.set("wheelZoomEnabled", json!(false)).unwrap();
    let store = aether_core::Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    let mut loaded = store.load_settings().unwrap();
    assert!(!loaded.bool("wheelZoomEnabled"));
    assert!(loaded.set("wheelZoomEnabled", json!("yes")).is_err());
}

#[test]
fn provider_objects_have_unique_ids_and_safe_endpoints() {
    for providers in [
        json!([{"id":"a","name":"A","type":"openai","enabled":"false"}]),
        json!([{"id":"a","name":"A","type":"openai","enabled":true,"baseUrl":"javascript:bad"}]),
        json!([{"id":"a","name":"A","type":"openai","enabled":true,"baseUrl":"https://user:secret@example.invalid"}]),
        json!([{"id":"a","name":"A","type":"openai","enabled":true},{"id":"a","name":"B","type":"ollama","enabled":true}]),
    ] {
        assert!(Settings::default().set("aiProviders", providers).is_err());
    }
    let mut settings = Settings::default();
    settings.set("aiProviders", json!([{"id":"local","name":"Local","type":"ollama","enabled":true,"baseUrl":"http://127.0.0.1:11434","model":"test"}])).unwrap();
    settings.set("aiActiveProvider", json!("local")).unwrap();
    assert!(settings.set("aiActiveProvider", json!("missing")).is_err());
}

#[test]
fn palettes_validate_every_color_and_capacity() {
    let mut settings = Settings::default();
    assert!(settings.set("customColorPalettes", json!([{"id":"a","name":"A","accentColor":"#789262","colors":{"colorUnknown":"#ffffff"}}])).is_err());
    assert!(settings.set("customColorPalettes", json!([{"id":"a","name":"A","accentColor":"#789262","colors":{"colorIcon":"url(x)"}}])).is_err());
    let too_many: Vec<_> = (0..25)
        .map(|i| json!({"id":i.to_string(),"name":"A","accentColor":"#789262","colors":{}}))
        .collect();
    assert!(
        settings
            .set("customColorPalettes", json!(too_many))
            .is_err()
    );
    settings
        .set(
            "customColorPalettes",
            json!([{"id":"a","name":"A","accentColor":"#789262","colors":{"colorIcon":"#abcdef"}}]),
        )
        .unwrap();
}

#[test]
fn imported_scripts_and_extensions_cannot_execute_before_review() {
    let (settings, _) = Settings::from_legacy(&json!({
        "terminalScripts":["echo fixture"],
        "contextMenuExtensions":[{"id":"custom","label":"Custom","enabled":true,"actionType":"shell","command":"echo fixture","confirmExecution":false}]
    })).unwrap();
    assert_eq!(
        settings.values["terminalScripts"][0]["script"],
        "echo fixture"
    );
    assert_eq!(settings.values["terminalScripts"][0]["enabled"], false);
    assert_eq!(
        settings.values["contextMenuExtensions"][0]["pendingReview"],
        true
    );
    assert_eq!(
        settings.values["contextMenuExtensions"][0]["confirmExecution"],
        true
    );
    assert!(!settings.bool("terminalCommandsEnabled"));
}

#[test]
fn nested_action_types_and_bounds_are_enforced() {
    let mut settings = Settings::default();
    assert!(
        settings
            .set(
                "contextMenuExtensions",
                json!([{"id":"x","label":"X","enabled":true,"actionType":"unknown"}])
            )
            .is_err()
    );
    assert!(settings.set("contextMenuExtensions", json!([{"id":"x","label":"X","enabled":true,"actionType":"url","urlTemplate":"javascript:alert(1)"}])).is_err());
    assert!(
        settings
            .set(
                "terminalScripts",
                json!([{"script":"echo test","enabled":true,"pendingReview":true}])
            )
            .is_err()
    );
    assert!(settings.set("fontFamily", json!(false)).is_err());
    assert!(
        settings
            .set("wallpaperUrl", json!("javascript:bad"))
            .is_err()
    );
    assert!(settings.set("gridWidth", json!(100.5)).is_err());
    settings.set("mediaGridWidth", json!(800)).unwrap();
}

#[test]
fn invalid_set_is_atomic_and_nested_secrets_are_rejected() {
    let mut settings = Settings::default();
    let original = serde_json::to_value(&settings).unwrap();
    assert!(settings.set("languageOptions", json!([{"code":"en","label":"English","nativeLabel":"English","source":"imported","completeness":101,"enabled":true}])).is_err());
    assert_eq!(serde_json::to_value(&settings).unwrap(), original);
    assert!(settings.set("aiProviders", json!([{"id":"a","name":"A","type":"openai","enabled":true,"apiKey":"synthetic-sentinel"}])).is_err());
}

#[test]
fn imported_public_config_cannot_rebind_existing_secret_ids() {
    let (settings, warnings) = Settings::from_legacy(&json!({
        "aiProviders": [{"id":"different","name":"Imported","type":"openai","enabled":true,
            "baseUrl":"https://example.invalid","secretId":"ai:another:api-key:revision","revision":99}]
    })).unwrap();
    assert!(settings.values["aiProviders"][0].get("secretId").is_none());
    assert_eq!(settings.values["aiProviders"][0]["revision"], 0);
    assert!(warnings.iter().any(|line| line.contains("reference")));
}

#[test]
fn legacy_webview_wallpaper_is_converted_without_losing_other_settings() {
    let (settings, warnings) = Settings::from_legacy(&json!({
        "wallpaperUrl":"asset://localhost/%2FUsers%2Ffixture%2FMy%20Image.png",
        "showHiddenFiles":true
    }))
    .unwrap();
    #[cfg(unix)]
    assert_eq!(
        settings.string("wallpaperUrl"),
        "/Users/fixture/My Image.png"
    );
    assert!(settings.bool("showHiddenFiles"));
    #[cfg(unix)]
    assert!(warnings.iter().any(|line| line.contains("wallpaper")));
    #[cfg(windows)]
    {
        assert!(settings.string("wallpaperUrl").is_empty());
        assert!(warnings.iter().any(|line| line.contains("reselect")));
    }
    let (settings, warnings) = Settings::from_legacy(
        &json!({"wallpaperUrl":"asset://unrecognized/value","showHiddenFiles":true}),
    )
    .unwrap();
    assert!(settings.string("wallpaperUrl").is_empty());
    assert!(settings.bool("showHiddenFiles"));
    assert!(warnings.iter().any(|line| line.contains("reselect")));
}

#[test]
#[cfg(unix)]
fn local_file_urls_preserve_non_utf8_preference_paths() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};
    let path = PathBuf::from(OsString::from_vec(
        b"/tmp/aether-\xff wallpaper.png".to_vec(),
    ));
    assert_local_preference_paths_roundtrip(path);
}

#[test]
#[cfg(windows)]
fn local_file_urls_preserve_windows_preference_paths() {
    assert_local_preference_paths_roundtrip(std::path::PathBuf::from(
        r"C:\Users\fixture\中文 wallpaper.png",
    ));
}

fn assert_local_preference_paths_roundtrip(path: std::path::PathBuf) {
    let encoded = url::Url::from_file_path(&path).unwrap().to_string();
    let mut settings = Settings::default();
    settings.set("wallpaperUrl", json!(encoded)).unwrap();
    settings.set("defaultHomePath", json!(encoded)).unwrap();
    let store = aether_core::Store::open_memory().unwrap();
    let saved = store.save_settings(&settings, 0).unwrap();
    assert_eq!(
        url::Url::parse(saved.string("wallpaperUrl"))
            .unwrap()
            .to_file_path()
            .unwrap(),
        path
    );
    assert_eq!(
        url::Url::parse(saved.string("defaultHomePath"))
            .unwrap()
            .to_file_path()
            .unwrap(),
        path
    );
    assert!(
        settings
            .set("wallpaperUrl", json!("file://remote.example/tmp/image.png"))
            .is_err()
    );
    assert!(
        settings
            .set("defaultHomePath", json!("file://remote.example/tmp"))
            .is_err()
    );
}

#[test]
fn language_pack_messages_are_bounded_plain_text() {
    let language = json!({"code":"ja","label":"Japanese","nativeLabel":"日本語","source":"imported","completeness":1,"enabled":true,"messages":{"设置":"設定"}});
    let mut settings = Settings::default();
    settings
        .set("languageOptions", json!([language.clone()]))
        .unwrap();
    for invalid in [
        json!([]),
        json!({"设置":true}),
        json!({"设置":"x".repeat(16385)}),
    ] {
        let mut language = language.clone();
        language["messages"] = invalid;
        assert!(settings.set("languageOptions", json!([language])).is_err());
    }
}
