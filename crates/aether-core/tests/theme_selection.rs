use aether_core::Settings;

#[test]
fn selecting_plugin_palette_clears_details_atomically_and_rejected_choice_preserves_them() {
    use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};
    let mut settings = Settings::default();
    let mut themes = ThemeRegistry::default();
    themes
        .install(
            ThemePackage::parse(include_bytes!(
                "../../../plugins/themes/chinese-colors.json"
            ))
            .unwrap(),
            true,
        )
        .unwrap();
    settings
        .set("themePlugins", serde_json::to_value(themes).unwrap())
        .unwrap();
    settings.set("colorPanelBg", "#F7F9EB".into()).unwrap();
    assert!(
        settings
            .select_theme_palette("official.chinese-colors", "missing")
            .is_err()
    );
    assert_eq!(settings.string("colorPanelBg"), "#F7F9EB");
    settings
        .select_theme_palette("official.chinese-colors", "yanzhi")
        .unwrap();
    assert!(settings.values.get("colorPanelBg").is_none());
    settings.set("colorPanelBg", "#FFEEDD".into()).unwrap();
    settings
        .select_theme_palette("official.chinese-colors", "yanzhi")
        .unwrap();
    assert!(settings.values.get("colorPanelBg").is_none());
}

#[test]
fn selecting_base_color_replaces_previous_detail_overrides_but_later_edits_still_work() {
    let mut settings = Settings::default();
    settings.set("colorPanelBg", "#F7F9EB".into()).unwrap();
    settings.set("colorAppBg", "#AABBCC".into()).unwrap();
    settings.set("colorIcon", "#123456".into()).unwrap();
    settings.set("showHiddenFiles", true.into()).unwrap();
    settings.set("accentColor", "#123ABC".into()).unwrap();
    for key in ["colorPanelBg", "colorAppBg", "colorIcon"] {
        assert!(
            settings.values.get(key).is_none_or(|value| value.is_null()),
            "{key} masks the new theme"
        );
    }
    assert!(settings.bool("showHiddenFiles"));
    settings.set("colorPanelBg", "#FFEEDD".into()).unwrap();
    settings.set("mode", "dark".into()).unwrap();
    assert_eq!(settings.string("colorPanelBg"), "#FFEEDD");
}
