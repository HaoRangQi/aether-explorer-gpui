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
fn inspiration_accepts_three_swatches_and_rejects_out_of_range_counts() {
    for count in [0, 1, 2, 3, 5, 6] {
        let mut value = inspiration();
        value["contributes"]["palettes"][0]["colors"]["swatches"] = json!(vec!["#123456"; count]);
        assert_eq!(
            ThemePackage::parse(&serde_json::to_vec(&value).unwrap()).is_ok(),
            (3..=5).contains(&count),
            "swatch count {count}"
        );
    }
}

#[test]
fn exact_palettes_are_explicit_bounded_and_keep_the_main_color_on_all_surfaces() {
    let mut value = inspiration();
    let colors = &mut value["contributes"]["palettes"][0]["colors"];
    colors["exact"] = json!(true);
    colors["swatches"] = json!(["#DDDAC4", "#789262", "#53589A"]);
    for mode in ["light", "dark"] {
        colors[mode] = json!({
            "colorAppBg":"#DDDAC4", "colorPanelBg":"#DDDAC4", "colorSearchBg":"#DDDAC4",
            "colorTextPrimary":"#53589A", "colorTextSecondary":"#53589A", "colorIcon":"#53589A",
            "colorSelectedBg":"#53589A", "colorSelectedFg":"#DDDAC4", "colorHoverBg":"#DDDAC4",
            "colorHoverFg":"#53589A", "colorBorder":"#789262", "colorDivider":"#789262",
            "colorShadow":"#000000", "colorActiveIconBg":"#789262", "colorTagSelected":"#789262"
        });
    }
    let parse = |v: &Value| ThemePackage::parse(&serde_json::to_vec(v).unwrap());
    let parsed = parse(&value).expect("complete exact palette must be accepted");
    assert_eq!(serde_json::to_value(parsed).unwrap(), value);
    for (pointer, invalid) in [
        ("/exact", json!("true")),
        ("/light/colorAppBg", json!("#123456")),
        ("/dark/colorPanelBg", json!("#53589A")),
        ("/light/colorIcon", json!("#ABCDEF")),
    ] {
        let mut invalid_value = value.clone();
        *invalid_value["contributes"]["palettes"][0]["colors"]
            .pointer_mut(pointer)
            .unwrap() = invalid;
        assert!(parse(&invalid_value).is_err(), "{pointer}");
    }
    let mut incomplete = value.clone();
    incomplete["contributes"]["palettes"][0]["colors"]["light"]
        .as_object_mut()
        .unwrap()
        .remove("colorShadow");
    assert!(parse(&incomplete).is_err());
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

#[test]
fn independent_elegance_package_preserves_ten_reference_trios_and_existing_selection() {
    let package = ThemePackage::parse(include_bytes!(
        "../../../plugins/themes/chinese-elegance-v2.json"
    ))
    .unwrap();
    assert_eq!(package.id, "official.chinese-elegance-v2");
    let expected = [
        ["#BFC9CE", "#718391", "#36434A"],
        ["#DDDAC4", "#789262", "#2F4941"],
        ["#FBDC92", "#944523", "#0D4D76"],
        ["#DDDAC4", "#789262", "#53589A"],
        ["#F3F9F1", "#69B0AC", "#2F4941"],
        ["#CAB49F", "#5A3D21", "#61101C"],
        ["#E5D4C8", "#E36D47", "#435F87"],
        ["#F5E8E3", "#EABD9D", "#7E8283"],
        ["#FCE2C4", "#EFBC83", "#6A4E23"],
        ["#F7EAE2", "#9CA38E", "#2B5A6C"],
    ];
    assert_eq!(package.contributes.palettes.len(), expected.len());
    for (palette, trio) in package.contributes.palettes.iter().zip(expected) {
        let colors = palette.colors.as_ref().unwrap();
        assert_eq!(colors.swatches, trio);
        assert_eq!(colors.light.len(), 15);
        assert_eq!(colors.dark.len(), 15);
        assert!(colors.exact);
        assert_eq!(colors.light, colors.dark);
    }
    let mut registry = ThemeRegistry::default();
    registry
        .install(ThemePackage::parse(OFFICIAL).unwrap(), true)
        .unwrap();
    registry
        .select("official.chinese-colors", "yanzhi")
        .unwrap();
    let old = registry.active.clone();
    registry.install(package, true).unwrap();
    assert_eq!(registry.packages.len(), 2);
    assert_eq!(registry.active, old);
    registry
        .select("official.chinese-elegance-v2", "star-sage")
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
    registry
        .set_enabled("official.chinese-elegance-v2", false)
        .unwrap();
    assert!(registry.active.is_none());
    assert!(
        registry
            .packages
            .iter()
            .find(|p| p.package.id == "official.chinese-colors")
            .unwrap()
            .enabled
    );
}
