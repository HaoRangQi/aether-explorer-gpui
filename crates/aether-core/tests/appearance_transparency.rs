use aether_core::{Settings, Store};
use serde_json::json;

const COLORS: &[&str] = &[
    "colorIcon",
    "colorSelectedFg",
    "colorSelectedBg",
    "colorHoverFg",
    "colorHoverBg",
    "colorPanelBg",
    "colorTextPrimary",
    "colorTextSecondary",
    "colorBorder",
    "colorDivider",
    "colorShadow",
    "colorActiveIconBg",
    "colorTagSelected",
    "colorSearchBg",
    "colorAppBg",
];

#[test]
fn automatic_glass_contrast_is_an_explicit_opt_in() {
    let mut settings = Settings::default();
    assert!(!settings.bool("liquidGlassAutoContrast"));
    settings
        .set("liquidGlassAutoContrast", json!(true))
        .unwrap();
    settings
        .set("liquidGlassAutoContrast", json!(false))
        .unwrap();
    assert!(
        settings
            .set("liquidGlassAutoContrast", json!("false"))
            .is_err()
    );
}

#[test]
fn every_advanced_color_accepts_transparency_and_theme_reset() {
    let mut settings = Settings::default();
    for key in COLORS {
        for color in ["#123456", "#12345600", "#12345680", "#abcdefFF"] {
            settings.set(key, json!(color)).unwrap();
            assert_eq!(settings.string(key), color);
        }
        settings.set(key, json!(null)).unwrap();
        assert!(settings.values[*key].is_null());
    }
}

#[test]
fn translucent_colors_survive_store_export_import_and_saved_palettes() {
    let mut settings = Settings::default();
    settings.set("colorPanelBg", json!("#FEF7FF33")).unwrap();
    settings.set("colorAppBg", json!("#F3EBF600")).unwrap();
    settings
        .set(
            "customColorPalettes",
            json!([
                {"id":"glass", "name":"Glass", "accentColor":"#78D7C1",
                 "colors":{"colorPanelBg":"#FEF7FF33", "colorAppBg":"#F3EBF600"}}
            ]),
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
            .any(|warning| warning.contains("color") || warning.contains("Color"))
    );
    for key in ["colorPanelBg", "colorAppBg", "customColorPalettes"] {
        assert_eq!(loaded.values[key], settings.values[key]);
        assert_eq!(imported.values[key], settings.values[key]);
    }
}

#[test]
fn invalid_alpha_and_translucent_accent_seeds_are_rejected_atomically() {
    let mut settings = Settings::default();
    for color in [
        "#1234567",
        "#123456789",
        "#123456GG",
        "#１２３４５６",
        "transparent",
    ] {
        let before = settings.values.clone();
        assert!(settings.set("colorPanelBg", json!(color)).is_err());
        assert_eq!(settings.values, before);
    }
    assert!(settings.set("accentColor", json!("#12345680")).is_err());
    assert!(
        settings
            .set(
                "customColorPalettes",
                json!([
                    {"id":"bad", "name":"Bad", "accentColor":"#12345680", "colors":{}}
                ])
            )
            .is_err()
    );
}
