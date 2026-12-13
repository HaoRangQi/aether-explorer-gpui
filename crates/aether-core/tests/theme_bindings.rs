use aether_core::Settings;
use serde_json::json;

#[test]
fn theme_bindings_default_to_white_and_black_and_system_schedule() {
    let settings = Settings::default();
    assert_eq!(settings.string("mode"), "auto");
    assert_eq!(
        settings.values["themeBindings"]["light"]["accentColor"],
        "#FFFFFF"
    );
    assert_eq!(
        settings.values["themeBindings"]["dark"]["accentColor"],
        "#000000"
    );
    assert_eq!(settings.string("themeLightTime"), "07:00");
    assert_eq!(settings.string("themeDarkTime"), "19:00");
}

#[test]
fn theme_schedule_times_are_strict_and_rejected_atomically() {
    let mut settings = Settings::default();
    settings.set("mode", "schedule".into()).unwrap();
    settings.set("themeLightTime", "22:30".into()).unwrap();
    settings.set("themeDarkTime", "06:15".into()).unwrap();
    let before = settings.values.clone();
    for value in [
        json!("24:00"),
        json!("7:00"),
        json!("00:60"),
        json!("06:15"),
        json!(false),
    ] {
        assert!(settings.set("themeLightTime", value).is_err());
        assert_eq!(settings.values, before);
    }
    let store = aether_core::Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    let loaded = store.load_settings().unwrap();
    assert_eq!(loaded.string("mode"), "schedule");
    assert_eq!(loaded.string("themeLightTime"), "22:30");
    assert_eq!(
        loaded.values["themeBindings"],
        settings.values["themeBindings"]
    );
}

#[test]
fn theme_bindings_reject_unknown_roles_and_invalid_seeds_without_partial_changes() {
    let mut settings = Settings::default();
    let before = settings.values.clone();
    for value in [
        json!({"light":{"name":"Bad","accentColor":"invalid","colors":{}},"dark":{"name":"Black","accentColor":"#000000","colors":{}}}),
        json!({"light":{"name":"Bad","accentColor":"#FFFFFF","colors":{"fontSize":"#FFFFFF"}},"dark":{"name":"Black","accentColor":"#000000","colors":{}}}),
        json!({"light":null,"dark":null}),
    ] {
        assert!(settings.set("themeBindings", value).is_err());
        assert_eq!(settings.values, before);
    }
}

#[test]
fn theme_schedule_covers_boundaries_midnight_reversed_times_and_system_fallback() {
    let mut settings = Settings::default();
    assert!(!settings.resolved_theme_dark(false, 0));
    assert!(settings.resolved_theme_dark(true, 720));
    settings.set("mode", "schedule".into()).unwrap();
    for (minute, dark) in [
        (0, true),
        (419, true),
        (420, false),
        (1139, false),
        (1140, true),
        (1439, true),
    ] {
        assert_eq!(
            settings.resolved_theme_dark(false, minute),
            dark,
            "minute={minute}"
        );
    }
    settings.set("themeLightTime", "22:30".into()).unwrap();
    settings.set("themeDarkTime", "06:15".into()).unwrap();
    for (minute, dark) in [
        (0, false),
        (374, false),
        (375, true),
        (1349, true),
        (1350, false),
        (1439, false),
    ] {
        assert_eq!(
            settings.resolved_theme_dark(true, minute),
            dark,
            "minute={minute}"
        );
    }
}

#[test]
fn theme_binding_round_trip_preserves_both_palettes_and_unrelated_preferences() {
    let mut settings = Settings::default();
    settings.set("listZoom", 50.into()).unwrap();
    settings.set("accentColor", "#C7EDCC".into()).unwrap();
    settings
        .remember_theme_binding(false, Some("豆芽绿"))
        .unwrap();
    settings.activate_theme_binding(true).unwrap();
    assert_eq!(settings.string("accentColor"), "#000000");
    settings.set("accentColor", "#73817A".into()).unwrap();
    settings.set("colorTextPrimary", "#FFFFFF".into()).unwrap();
    settings.remember_theme_binding(true, Some("石墨")).unwrap();
    settings.activate_theme_binding(false).unwrap();
    assert_eq!(settings.string("accentColor"), "#C7EDCC");
    assert_eq!(settings.string("colorTextPrimary"), "");
    let store = aether_core::Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    let mut loaded = store.load_settings().unwrap();
    loaded.activate_theme_binding(true).unwrap();
    assert_eq!(loaded.string("accentColor"), "#73817A");
    assert_eq!(loaded.string("colorTextPrimary"), "#FFFFFF");
    assert_eq!(loaded.number("listZoom"), 50.);
}

#[test]
fn workbench_export_and_apply_preserve_theme_bindings_and_schedule() {
    use aether_core::workbench::{WorkbenchProfile, WorkbenchProfiles};

    let mut settings = Settings::default();
    settings.set("mode", "schedule".into()).unwrap();
    settings.set("themeLightTime", "22:30".into()).unwrap();
    settings.set("themeDarkTime", "06:15".into()).unwrap();
    settings.set("accentColor", "#C7EDCC".into()).unwrap();
    settings
        .remember_theme_binding(false, Some("豆芽绿"))
        .unwrap();
    settings.set("accentColor", "#73817A".into()).unwrap();
    settings.remember_theme_binding(true, Some("石墨")).unwrap();

    let profile = WorkbenchProfile::capture(
        "theme-schedule".into(),
        "Theme schedule".into(),
        &settings,
        vec![],
    )
    .unwrap();
    let mut source = WorkbenchProfiles::default();
    source.upsert(profile).unwrap();
    let exported = source.export("theme-schedule").unwrap();
    let mut imported = WorkbenchProfiles::default();
    imported.import(&exported).unwrap();
    imported.activate(Some("theme-schedule")).unwrap();

    let applied = imported.apply(&Settings::default()).unwrap().settings;
    assert_eq!(applied.string("mode"), "schedule");
    assert_eq!(applied.string("themeLightTime"), "22:30");
    assert_eq!(applied.string("themeDarkTime"), "06:15");
    assert_eq!(
        applied.values["themeBindings"],
        settings.values["themeBindings"]
    );
}

#[test]
fn old_profile_adopts_existing_palette_without_losing_the_other_default() {
    let (mut settings, _) =
        Settings::from_legacy(&json!({"accentColor":"#123456","colorAppBg":"#223344"})).unwrap();
    assert!(!settings.values.contains_key("themeBindings"));
    settings.ensure_theme_bindings(true).unwrap();
    settings.activate_theme_binding(false).unwrap();
    assert_eq!(settings.string("accentColor"), "#FFFFFF");
    settings.activate_theme_binding(true).unwrap();
    assert_eq!(settings.string("accentColor"), "#123456");
    assert_eq!(settings.string("colorAppBg"), "#223344");
}

#[test]
fn plugin_binding_restores_exact_colors_even_when_its_package_is_unavailable() {
    use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};
    let mut registry = ThemeRegistry::default();
    registry
        .install(
            ThemePackage::parse(include_bytes!(
                "../../../plugins/themes/chinese-elegance-v2.json"
            ))
            .unwrap(),
            true,
        )
        .unwrap();
    let mut settings = Settings::default();
    settings
        .set("themePlugins", serde_json::to_value(registry).unwrap())
        .unwrap();
    settings
        .select_theme_palette("official.chinese-elegance-v2", "star-sage")
        .unwrap();
    settings.remember_theme_binding(true, None).unwrap();
    let snapshot = settings.theme_bindings().unwrap().dark;
    settings.activate_theme_binding(false).unwrap();
    settings
        .set("themePlugins", json!({"packages":[],"active":null}))
        .unwrap();
    settings.activate_theme_binding(true).unwrap();
    assert!(settings.bool("exactPaletteColors"));
    assert_eq!(settings.string("colorAppBg"), snapshot.colors["colorAppBg"]);
    assert_eq!(settings.string("accentColor"), snapshot.accent_color);
}
