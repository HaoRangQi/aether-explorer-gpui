use aether_core::Settings;
use serde_json::json;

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
    assert_eq!(
        settings.string("wallpaperUrl"),
        "/Users/fixture/My Image.png"
    );
    assert!(settings.bool("showHiddenFiles"));
    assert!(warnings.iter().any(|line| line.contains("wallpaper")));
    let (settings, warnings) = Settings::from_legacy(
        &json!({"wallpaperUrl":"asset://unrecognized/value","showHiddenFiles":true}),
    )
    .unwrap();
    assert!(settings.string("wallpaperUrl").is_empty());
    assert!(settings.bool("showHiddenFiles"));
    assert!(warnings.iter().any(|line| line.contains("reselect")));
}

#[test]
fn local_file_urls_preserve_non_utf8_preference_paths() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};
    let path = PathBuf::from(OsString::from_vec(
        b"/tmp/aether-\xff wallpaper.png".to_vec(),
    ));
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
