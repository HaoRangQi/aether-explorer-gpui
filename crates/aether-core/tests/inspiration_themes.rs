use aether_core::{
    Settings, Store,
    theme_plugins::{ThemePackage, ThemeRegistry},
};
use serde_json::{Value, json};

const OFFICIAL: &[u8] = include_bytes!("../../../plugins/themes/chinese-colors.json");
const FROZEN: &[u8] = include_bytes!("fixtures/chinese-colors-v0.3.0.json");

fn inspiration() -> Value {
    json!({
        "schemaVersion":1,"id":"example.inspiration","name":"五色主题","version":"1.0.0","description":"",
        "contributes":{"palettes":[{
            "id":"sea","name":"海盐月石","seed":"#5399A0","surfaceSeed":"#E0D7C7",
            "category":"inspiration","colors":{
                "swatches":["#E0D7C7","#BE9F89","#98C3C7","#5399A0","#1B2A31"],
                "light":{"colorAppBg":"#E0D7C7","colorTextPrimary":"#1B2A31"},
                "dark":{"colorAppBg":"#1B2A31","colorTextPrimary":"#E0D7C7"}
            }
        }]}
    })
}

#[test]
fn inspiration_json_accepts_five_swatches_and_both_appearances() {
    let value = inspiration();
    let package = ThemePackage::parse(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(serde_json::to_value(package).unwrap(), value);
}

#[test]
fn inspiration_rejects_unbounded_colors_and_arbitrary_settings() {
    for (pointer, invalid) in [
        ("/colors/swatches", json!(["#123456"])),
        ("/colors/swatches/0", json!("#12345680")),
        ("/colors/light/colorAppBg", json!("red")),
        ("/colors/dark/colorAppBg", json!("#GG0000")),
        ("/colors/light", json!({"fontSize":"#123456"})),
        ("/colors/dark", json!({})),
        ("/colors", Value::Null),
        ("/category", json!("traditional")),
        ("/category", json!("contrast")),
    ] {
        let mut value = inspiration();
        *value["contributes"]["palettes"][0]
            .pointer_mut(pointer)
            .unwrap() = invalid;
        assert!(
            ThemePackage::parse(&serde_json::to_vec(&value).unwrap()).is_err(),
            "{pointer}"
        );
    }
    for key in ["light", "dark"] {
        let mut value = inspiration();
        value["contributes"]["palettes"][0]["colors"]
            .as_object_mut()
            .unwrap()
            .remove(key);
        assert!(ThemePackage::parse(&serde_json::to_vec(&value).unwrap()).is_err());
    }
}

#[test]
fn official_adds_six_inspiration_palettes_without_changing_frozen_twenty_four() {
    let frozen: Value = serde_json::from_slice(FROZEN).unwrap();
    let current: Value = serde_json::from_slice(OFFICIAL).unwrap();
    let old = frozen["contributes"]["palettes"].as_array().unwrap();
    let palettes = current["contributes"]["palettes"].as_array().unwrap();
    assert_eq!(&palettes[..24], old);
    assert_eq!(palettes.len(), 30);
    assert_eq!(current["version"], "0.4.1");
    for palette in &palettes[24..] {
        assert_eq!(palette["category"], "inspiration");
        assert_eq!(palette["colors"]["swatches"].as_array().unwrap().len(), 5);
    }
    ThemePackage::parse(OFFICIAL).unwrap();
}

#[test]
fn explicit_upgrade_keeps_existing_selection_and_persists_new_palette() {
    let mut registry = ThemeRegistry::default();
    registry
        .install(ThemePackage::parse(FROZEN).unwrap(), true)
        .unwrap();
    registry
        .select("official.chinese-colors", "yanzhi-dailan")
        .unwrap();
    let original = registry.active_palette().unwrap().clone();
    registry
        .install(ThemePackage::parse(OFFICIAL).unwrap(), true)
        .unwrap();
    assert_eq!(registry.active_palette(), Some(&original));
    registry
        .select("official.chinese-colors", "sea-moonstone")
        .unwrap();
    let mut settings = Settings::default();
    settings
        .set("themePlugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    let store = Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    assert_eq!(
        ThemeRegistry::from_settings(&store.load_settings().unwrap()),
        registry
    );
}
