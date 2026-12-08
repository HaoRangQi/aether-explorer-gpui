use aether_core::{
    Settings, Store,
    material_plugins::{MaterialPackage, MaterialRegistry},
    plugins::{
        CodePluginRegistry, OfficialPluginCatalog, OfficialPluginChange, PluginPackage,
        PluginRegistry, PluginSource,
    },
    theme_plugins::{ThemePackage, ThemeRegistry},
};
use aether_plugin_protocol::PluginManifest;
use serde_json::json;

#[test]
fn selected_language_and_menu_install_atomically_without_touching_other_settings() {
    use aether_core::{language_plugins, menu_plugins};
    use std::collections::BTreeSet;
    let store = Store::open_memory().unwrap();
    let before = store.load_settings().unwrap();
    let code = store.load_code_plugins().unwrap();
    let catalog = OfficialPluginCatalog {
        menus: vec![menu_plugins::bundled_package()],
        languages: language_plugins::bundled_packages().to_vec(),
        ..Default::default()
    };
    let chosen = BTreeSet::from([
        "official.language-fr".to_owned(),
        "official.system-context-menu".to_owned(),
    ]);
    let review =
        OfficialPluginChange::review_catalog_selection(&code, &before, &catalog, &chosen).unwrap();
    assert_eq!(store.load_settings().unwrap().values, before.values);
    let (code, mut saved) = store.apply_official_plugin_change(&review).unwrap();
    assert!(code.installed.is_empty());
    assert_eq!(language_plugins::options(&saved).len(), 1);
    assert_eq!(language_plugins::options(&saved)[0]["code"], "fr");
    assert!(!saved.bool("useSystemContextMenu"));
    for (key, value) in &before.values {
        if !matches!(
            key.as_str(),
            "languageOptions" | "menuPlugins" | "useSystemContextMenu"
        ) {
            assert_eq!(
                &saved.values[key], value,
                "unselected setting {key} changed"
            );
        }
    }
    saved.set("language", "fr".into()).unwrap();
    let saved = store.save_settings(&saved, saved.revision).unwrap();
    let disable = OfficialPluginChange::review_selection(
        &code,
        &saved,
        false,
        &BTreeSet::from(["official.language-fr".into()]),
    )
    .unwrap();
    let (_, saved) = store.apply_official_plugin_change(&disable).unwrap();
    assert_eq!(saved.string("language"), "en");
    assert!(!saved.bool("useSystemContextMenu"));
}

fn settings() -> Settings {
    let mut settings = Settings::default();
    let sidebar = PluginPackage::parse(include_bytes!(
        "../../../plugins/sidebar-customizer/aether-plugin.json"
    ))
    .unwrap();
    let mut layouts = PluginRegistry::default();
    layouts.install_bundled(sidebar).unwrap();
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
    let mut materials = MaterialRegistry::default();
    for bytes in [
        include_bytes!("../../../plugins/materials/native-glass.json").as_slice(),
        include_bytes!("../../../plugins/materials/wallpaper-refraction.json").as_slice(),
    ] {
        materials
            .install(MaterialPackage::parse(bytes).unwrap(), true)
            .unwrap();
    }
    settings.set("plugins", json!(layouts)).unwrap();
    settings.set("themePlugins", json!(themes)).unwrap();
    settings.set("materialPlugins", json!(materials)).unwrap();
    settings
}

fn code() -> CodePluginRegistry {
    let base = PluginManifest::parse_json(include_bytes!(
        "../../../examples/plugin-checksum/aether-plugin.json"
    ))
    .unwrap();
    let mut code = CodePluginRegistry::default();
    code.install(base.clone(), "a".repeat(64), PluginSource::Official)
        .unwrap();
    let mut local = base;
    local.id = "local.independent".into();
    code.install(local.clone(), "b".repeat(64), PluginSource::Local)
        .unwrap();
    code.grant(&local.id, local.capabilities.clone()).unwrap();
    code.set_enabled(&local.id, true).unwrap();
    code
}

#[test]
fn selected_batch_changes_only_checked_packages_and_keeps_unchecked_permissions() {
    let store = Store::open_memory().unwrap();
    let settings = store.save_settings(&settings(), 0).unwrap();
    let code = store.save_code_plugins(&code(), 0).unwrap();
    let selected = [
        "official.chinese-colors".to_owned(),
        "local.independent".to_owned(),
    ]
    .into_iter()
    .collect();
    let plan = OfficialPluginChange::review_selection(&code, &settings, false, &selected).unwrap();
    assert_eq!(store.load_settings().unwrap().values, settings.values);
    let (saved_code, saved) = store.apply_official_plugin_change(&plan).unwrap();
    assert!(!ThemeRegistry::from_settings(&saved).packages[0].enabled);
    assert_eq!(saved.values["plugins"], settings.values["plugins"]);
    assert_eq!(
        saved.values["materialPlugins"],
        settings.values["materialPlugins"]
    );
    assert_eq!(saved_code.installed[0], code.installed[0]);
    assert!(!saved_code.installed[1].enabled);
    assert!(saved_code.installed[1].granted.is_empty());
    assert!(
        OfficialPluginChange::review_selection(&code, &settings, true, &Default::default())
            .is_err()
    );
    assert!(
        OfficialPluginChange::review_selection(
            &code,
            &settings,
            true,
            &["missing".into()].into_iter().collect()
        )
        .is_err()
    );
}

#[test]
fn selected_first_install_does_not_install_or_enable_unchecked_catalog_entries() {
    use aether_core::plugins::OfficialPluginCatalog;
    let store = Store::open_memory().unwrap();
    let settings = store.save_settings(&settings(), 0).unwrap();
    let selected = ["official.system-context-menu".to_owned()]
        .into_iter()
        .collect();
    let catalog = OfficialPluginCatalog {
        menus: vec![aether_core::menu_plugins::bundled_package()],
        ..Default::default()
    };
    let plan = OfficialPluginChange::review_catalog_selection(
        &CodePluginRegistry::default(),
        &settings,
        &catalog,
        &selected,
    )
    .unwrap();
    let (_, saved) = store.apply_official_plugin_change(&plan).unwrap();
    assert!(!saved.bool("useSystemContextMenu"));
    assert_eq!(
        saved.values["themePlugins"],
        settings.values["themePlugins"]
    );
    assert_eq!(
        saved.values["materialPlugins"],
        settings.values["materialPlugins"]
    );
    assert_eq!(
        plan.declarative_installs(),
        &["official.system-context-menu"]
    );
}

#[test]
fn first_run_bulk_enable_installs_missing_official_packages_in_one_review() {
    use aether_core::plugins::OfficialPluginCatalog;
    let store = Store::open_memory().unwrap();
    let settings = store.load_settings().unwrap();
    let code = store.load_code_plugins().unwrap();
    let fixture = self::settings();
    let manifest = self::code().installed[0].manifest.clone();
    let catalog = OfficialPluginCatalog {
        sidebar: PluginRegistry::from_settings(&fixture).packages,
        themes: ThemeRegistry::from_settings(&fixture)
            .packages
            .into_iter()
            .map(|p| p.package)
            .collect(),
        materials: MaterialRegistry::from_settings(&fixture)
            .packages
            .into_iter()
            .map(|p| p.package)
            .collect(),
        code: vec![(manifest.clone(), "a".repeat(64))],
        menus: vec![aether_core::menu_plugins::bundled_package()],
        languages: vec![],
        icons: vec![],
    };
    let plan = OfficialPluginChange::review_catalog(&code, &settings, &catalog).unwrap();
    assert_eq!(plan.declarative_installs().len(), 5);
    assert!(!settings.bool("useSystemContextMenu"));
    assert!(store.load_code_plugins().unwrap().installed.is_empty());
    assert_eq!(store.load_settings().unwrap().values, settings.values);
    let (saved, settings) = store.apply_official_plugin_change(&plan).unwrap();
    assert_eq!(saved.installed.len(), 1);
    assert!(!settings.bool("useSystemContextMenu"));
    assert!(aether_core::menu_plugins::MenuRegistry::from_settings(&settings).uses_system_menu());
    assert!(saved.installed[0].enabled);
    assert_eq!(saved.installed[0].granted, manifest.capabilities);
    assert_eq!(saved.installed[0].source, PluginSource::Official);
    assert!(PluginRegistry::from_settings(&settings).active.is_some());
    assert!(ThemeRegistry::from_settings(&settings).packages[0].enabled);
    assert!(
        MaterialRegistry::from_settings(&settings)
            .packages
            .iter()
            .all(|p| p.enabled)
    );
    let repeat = OfficialPluginChange::review_catalog(&saved, &settings, &catalog).unwrap();
    assert!(repeat.declarative_installs().is_empty());
    assert!(
        repeat
            .code_plan()
            .actions()
            .iter()
            .all(|p| !matches!(p, aether_core::plugins::PluginChange::Install { .. }))
    );
    let mut local = PluginRegistry::from_settings(&settings);
    local.install(local.packages[0].clone()).unwrap();
    let mut occupied = settings;
    occupied.set("plugins", json!(local)).unwrap();
    assert!(
        OfficialPluginChange::review_catalog(&saved, &occupied, &catalog).is_err(),
        "bulk install must not claim a locally installed same-id package"
    );
}

#[test]
fn declarative_installs_and_reinstalls_enable_by_default() {
    let settings = settings();
    let mut layouts = PluginRegistry::from_settings(&settings);
    assert_eq!(layouts.active.as_deref(), Some("aether.sidebar-customizer"));
    layouts.activate(None).unwrap();
    layouts.install(layouts.packages[0].clone()).unwrap();
    assert_eq!(layouts.active.as_deref(), Some("aether.sidebar-customizer"));
    let mut themes = ThemeRegistry::from_settings(&settings);
    assert!(themes.packages[0].enabled);
    themes
        .set_enabled("official.chinese-colors", false)
        .unwrap();
    themes
        .install(themes.packages[0].package.clone(), false)
        .unwrap();
    assert!(themes.packages[0].enabled);
    let materials = MaterialRegistry::from_settings(&settings);
    assert!(materials.packages.iter().all(|p| p.enabled));
}

#[test]
fn official_change_commits_all_kinds_and_preserves_local_plugins() {
    let store = Store::open_memory().unwrap();
    let settings = store.save_settings(&settings(), 0).unwrap();
    let code = store.save_code_plugins(&code(), 0).unwrap();
    let enable = OfficialPluginChange::review(&code, &settings, true).unwrap();
    // 审阅和取消不会写入，所有授权变化可从原审阅计划读回。
    assert_eq!(store.load_settings().unwrap().values, settings.values);
    assert_eq!(store.load_code_plugins().unwrap(), code);
    assert!(enable.code_plan().affected_packages().iter().any(|p| {
        p.plugin_id == "example.checksum" && p.after.as_ref().is_some_and(|p| p.enabled)
    }));
    let (enabled, settings) = store.apply_official_plugin_change(&enable).unwrap();
    assert!(enabled.installed.iter().all(|p| p.enabled));
    let local = enabled.installed[1].clone();
    let disable = OfficialPluginChange::review(&enabled, &settings, false).unwrap();
    let (disabled, settings) = store.apply_official_plugin_change(&disable).unwrap();
    assert!(!disabled.installed[0].enabled && disabled.installed[0].granted.is_empty());
    assert_eq!(disabled.installed[1], local);
    assert!(PluginRegistry::from_settings(&settings).active.is_none());
    assert!(
        ThemeRegistry::from_settings(&settings)
            .packages
            .iter()
            .all(|p| !p.enabled)
    );
    assert!(
        MaterialRegistry::from_settings(&settings)
            .packages
            .iter()
            .all(|p| !p.enabled)
    );
    let enable = OfficialPluginChange::review(&disabled, &settings, true).unwrap();
    let (_, restored) = store.apply_official_plugin_change(&enable).unwrap();
    assert!(
        MaterialRegistry::from_settings(&restored)
            .packages
            .iter()
            .all(|p| p.enabled)
    );
    assert!(ThemeRegistry::from_settings(&restored).active.is_none());
    assert_eq!(
        restored.values["enableLiquidGlass"],
        settings.values["enableLiquidGlass"]
    );
}

#[test]
fn official_change_rejects_either_stale_revision_without_partial_writes() {
    for stale_settings in [true, false] {
        let store = Store::open_memory().unwrap();
        let settings = store.save_settings(&settings(), 0).unwrap();
        let code = store.save_code_plugins(&code(), 0).unwrap();
        let plan = OfficialPluginChange::review(&code, &settings, false).unwrap();
        if stale_settings {
            store.save_settings(&settings, settings.revision).unwrap();
        } else {
            store.save_code_plugins(&code, code.revision).unwrap();
        }
        let before = (
            store.load_code_plugins().unwrap(),
            store.load_settings().unwrap().values,
        );
        assert!(store.apply_official_plugin_change(&plan).is_err());
        assert_eq!(
            (
                store.load_code_plugins().unwrap(),
                store.load_settings().unwrap().values
            ),
            before
        );
    }
}

#[test]
fn official_disable_keeps_all_local_declarative_states_and_enable_reports_sidebar_conflict() {
    let mut settings = settings();
    let mut sidebar = PluginRegistry::from_settings(&settings);
    let mut local = sidebar.packages[0].clone();
    local.id = "local.sidebar".into();
    sidebar.install(local).unwrap();
    settings.set("plugins", json!(sidebar)).unwrap();
    assert!(OfficialPluginChange::review(&code(), &settings, true).is_err());
    let mut themes = ThemeRegistry::from_settings(&settings);
    themes
        .install(themes.packages[0].package.clone(), false)
        .unwrap();
    settings.set("themePlugins", json!(themes)).unwrap();
    let mut materials = MaterialRegistry::from_settings(&settings);
    for installed in materials.packages.clone() {
        materials.install(installed.package, false).unwrap();
    }
    settings.set("materialPlugins", json!(materials)).unwrap();
    let store = Store::open_memory().unwrap();
    let settings = store.save_settings(&settings, 0).unwrap();
    let plan =
        OfficialPluginChange::review(&CodePluginRegistry::default(), &settings, false).unwrap();
    let (_, saved) = store.apply_official_plugin_change(&plan).unwrap();
    assert_eq!(saved.values, settings.values);
    assert!(store.load_code_plugins().unwrap().installed.is_empty());
}

#[test]
fn official_enable_does_not_silently_disable_conflicting_third_party() {
    let settings = settings();
    let mut code = code();
    code.installed[1].manifest.manifest_version = 2;
    code.installed[1].manifest.conflicts = vec!["example.checksum".into()];
    assert!(OfficialPluginChange::review(&code, &settings, true).is_err());
    let mut settings = settings;
    let mut material = MaterialRegistry::from_settings(&settings);
    material
        .set_enabled("official.native-glass", false)
        .unwrap();
    let mut local = material.packages[0].package.clone();
    local.id = "local.native-glass".into();
    material.install(local, false).unwrap();
    settings.set("materialPlugins", json!(material)).unwrap();
    assert!(OfficialPluginChange::review(&CodePluginRegistry::default(), &settings, true).is_err());
}
