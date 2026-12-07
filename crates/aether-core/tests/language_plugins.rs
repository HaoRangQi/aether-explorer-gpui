use aether_core::{
    Settings, Store,
    language_plugins::{LanguagePackage, install, set_enabled, uninstall},
};
use serde_json::json;

fn package() -> LanguagePackage {
    LanguagePackage::parse(
        &serde_json::to_vec(&json!({
            "schemaVersion":1,"id":"example.french","name":"French","version":"1.0.0",
            "contributes":{"language":{"code":"fr","nativeLabel":"Français",
            "messages":{"设置":"Paramètres","已选择 {count} 项":"{count} éléments sélectionnés"}}}
        }))
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn language_plugin_lifecycle_preserves_builtin_languages_and_survives_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("languages.sqlite3");
    let store = Store::open(&path).unwrap();
    let mut settings = store.load_settings().unwrap();
    install(&mut settings, &package(), false).unwrap();
    assert_eq!(settings.string("language"), "zh");
    settings.set("language", "fr".into()).unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    drop(store);
    let store = Store::open(&path).unwrap();
    let mut settings = store.load_settings().unwrap();
    assert_eq!(settings.string("language"), "fr");
    set_enabled(&mut settings, "example.french", false).unwrap();
    assert_eq!(settings.string("language"), "en");
    set_enabled(&mut settings, "example.french", true).unwrap();
    assert_eq!(settings.string("language"), "en");
    uninstall(&mut settings, "example.french").unwrap();
    assert!(
        settings.values["languageOptions"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    settings.set("language", "zh".into()).unwrap();
}

#[test]
fn conflicting_locale_and_invalid_translation_do_not_replace_installed_data() {
    let mut settings = Settings::default();
    let mut other = package();
    install(&mut settings, &other, false).unwrap();
    let before = settings.values.clone();
    other.id = "example.other-french".into();
    assert!(install(&mut settings, &other, false).is_err());
    assert_eq!(settings.values, before);
    other
        .contributes
        .language
        .messages
        .insert("{count}".into(), "{other}".into());
    assert!(other.validate().is_err());
    other = package();
    other.contributes.language.code = "en".into();
    assert!(other.validate().is_err());
    assert!(uninstall(&mut settings, "missing").is_err());
}

#[test]
fn imported_language_package_cannot_keep_official_authority() {
    let mut settings = Settings::default();
    install(&mut settings, &package(), true).unwrap();
    let (imported, warnings) = Settings::from_legacy(&json!(settings.values)).unwrap();
    assert_eq!(imported.values["languageOptions"][0]["bundled"], false);
    assert!(warnings.iter().any(|w| w.contains("language source")));
}
