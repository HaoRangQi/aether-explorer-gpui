use super::{Settings, ThemePackage, ThemeRegistry, refresh_elegance, theme};

const RETIRED: &str = "official.chinese-elegance";

fn current() -> ThemePackage {
    ThemePackage::parse(include_bytes!(
        "../../../../../plugins/themes/chinese-elegance-v2.json"
    ))
    .unwrap()
}

fn prior_settings() -> Settings {
    // 只模拟旧记录与 2.0 的差异，不再依赖旧包文件。
    let mut old = current();
    old.id = RETIRED.into();
    old.version = "1.1.0".into();
    for palette in &mut old.contributes.palettes {
        palette.name = "旧名称".into();
        palette.seed = "#123456".into();
        palette.surface_seed = Some("#234567".into());
        let colors = palette.colors.as_mut().unwrap();
        colors
            .light
            .insert("colorTextPrimary".into(), "#000000".into());
        colors.dark = colors.light.clone();
    }
    let mut registry = ThemeRegistry::default();
    registry.install(old, true).unwrap();
    let mut settings = Settings::default();
    settings
        .set("themePlugins", serde_json::to_value(registry).unwrap())
        .unwrap();
    for (dark, id) in [(false, "tea-celadon"), (true, "star-sage")] {
        settings.select_theme_palette(RETIRED, id).unwrap();
        settings.remember_theme_binding(dark, None).unwrap();
    }
    settings
}

#[test]
fn retired_package_and_both_slots_migrate_once_when_catalog_arrives() {
    let mut settings = prior_settings();
    let current = current();
    let catalog = std::slice::from_ref(&current);
    assert!(!refresh_elegance(&mut settings, &[]).unwrap());
    assert!(refresh_elegance(&mut settings, catalog).unwrap());
    assert!(!theme::supports_theme_plugin(RETIRED));
    let registry = ThemeRegistry::from_settings(&settings);
    assert_eq!(registry.packages.len(), 1);
    assert_eq!(registry.packages[0].package, current);
    assert_eq!(registry.active_palette().unwrap().id, "star-sage");
    for (dark, id) in [(false, "tea-celadon"), (true, "star-sage")] {
        settings.activate_theme_binding(dark).unwrap();
        let palette = theme::active_palette(&settings).unwrap();
        let bindings = settings.theme_bindings().unwrap();
        let binding = bindings.get(dark);
        assert_eq!(palette.id, id);
        assert_eq!(binding.name, palette.name);
        assert_eq!(binding.accent_color, palette.seed);
        assert_eq!(binding.surface_seed, palette.surface_seed);
        assert_eq!(binding.colors, palette.colors.unwrap().light);
    }
    let before = settings.values.clone();
    assert!(!refresh_elegance(&mut settings, catalog).unwrap());
    assert_eq!(settings.values, before);
}

#[test]
fn retiring_an_install_preserves_disabled_v2_and_custom_colors() {
    let mut settings = prior_settings();
    let mut registry = ThemeRegistry::from_settings(&settings);
    registry.install(current(), true).unwrap();
    registry.set_enabled(theme::ELEGANCE_V2_ID, false).unwrap();
    settings
        .set("themePlugins", serde_json::to_value(registry).unwrap())
        .unwrap();
    let mut slots = settings.theme_bindings().unwrap();
    slots
        .light
        .colors
        .insert("colorIcon".into(), "#abcdef".into());
    settings
        .set("themeBindings", serde_json::to_value(&slots).unwrap())
        .unwrap();
    assert!(refresh_elegance(&mut settings, &[current()]).unwrap());
    let registry = ThemeRegistry::from_settings(&settings);
    assert_eq!(registry.packages.len(), 1);
    assert!(!registry.packages[0].enabled);
    assert!(registry.active.is_none());
    let light = settings.theme_bindings().unwrap().light;
    assert!(light.theme.is_none());
    assert_eq!(light.colors, slots.light.colors);
}
