use aether_core::{
    AppErrorKind, Settings, Store,
    theme_plugins::{MAX_THEME_PACKAGE_BYTES, ThemePackage, ThemeReference, ThemeRegistry},
    workbench::{WorkbenchProfile, WorkbenchProfiles},
};
use serde_json::{Value, json};

const OFFICIAL: &[u8] = include_bytes!("../../../plugins/themes/chinese-colors.json");

fn package() -> ThemePackage {
    serde_json::from_slice(OFFICIAL).unwrap()
}

fn saved_registry(settings: &mut Settings, registry: &ThemeRegistry) {
    settings
        .set("themePlugins", serde_json::to_value(registry).unwrap())
        .unwrap();
}

fn active_settings() -> Settings {
    let mut registry = ThemeRegistry::default();
    registry.install(package(), true).unwrap();
    registry
        .set_enabled("official.chinese-colors", true)
        .unwrap();
    registry
        .select("official.chinese-colors", "yanzhi")
        .unwrap();
    let mut settings = Settings::default();
    settings.set("accentColor", json!("#123456")).unwrap();
    saved_registry(&mut settings, &registry);
    settings
}

fn effective_seed(settings: &Settings) -> String {
    ThemeRegistry::from_settings(settings)
        .active_palette()
        .map(|palette| palette.seed.clone())
        .unwrap_or_else(|| settings.string("accentColor").into())
}

#[test]
fn official_data_has_twelve_traditional_and_twelve_contrast_palettes() {
    let package = ThemePackage::parse(OFFICIAL).unwrap();
    assert_eq!(package.id, "official.chinese-colors");
    assert_eq!(package.contributes.palettes.len(), 30);
    let document: Value = serde_json::from_slice(OFFICIAL).unwrap();
    for category in ["traditional", "contrast"] {
        assert_eq!(
            document["contributes"]["palettes"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|palette| palette["category"] == category)
                .count(),
            12
        );
    }
    for palette in document["contributes"]["palettes"].as_array().unwrap() {
        if palette["category"] == "contrast" {
            assert_ne!(palette["seed"], palette["surfaceSeed"]);
            assert!(
                palette["surfaceSeed"]
                    .as_str()
                    .is_some_and(|seed| seed.len() == 7)
            );
        }
    }
    let first = package.contributes.palettes[..8]
        .iter()
        .map(|palette| {
            (
                palette.id.as_str(),
                palette.name.as_str(),
                palette.seed.as_str(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        first,
        [
            ("yanzhi", "胭脂", "#C04851"),
            ("dailan", "黛蓝", "#284877"),
            ("zhuqing", "竹青", "#257552"),
            ("xiangye", "缃叶", "#E5CA73"),
            ("jiqing", "霁青", "#63BBD0"),
            ("zitang", "紫棠", "#6C3B8C"),
            ("ouhe", "藕荷", "#D7A3B4"),
            ("qiuxiang", "秋香", "#6F7A35"),
        ]
    );
}

#[test]
fn optional_theme_category_and_surface_seed_are_typed_and_validated() {
    let mut value: Value = serde_json::from_slice(OFFICIAL).unwrap();
    let palette = &mut value["contributes"]["palettes"][0];
    palette["category"] = json!("contrast");
    palette["surfaceSeed"] = json!("#284877");
    assert!(ThemePackage::parse(&serde_json::to_vec(&value).unwrap()).is_ok());
    for (key, invalid) in [
        ("category", json!("rainbow")),
        ("surfaceSeed", json!("red")),
        ("surfaceSeed", json!("#12345678")),
        ("surfaceSeed", json!("#C04851")),
    ] {
        let mut bad = value.clone();
        bad["contributes"]["palettes"][0][key] = invalid;
        assert!(
            ThemePackage::parse(&serde_json::to_vec(&bad).unwrap()).is_err(),
            "{key}"
        );
    }
    value["contributes"]["palettes"][0]
        .as_object_mut()
        .unwrap()
        .remove("surfaceSeed");
    assert!(ThemePackage::parse(&serde_json::to_vec(&value).unwrap()).is_err());
    for palette in value["contributes"]["palettes"].as_array_mut().unwrap() {
        palette.as_object_mut().unwrap().remove("category");
        palette.as_object_mut().unwrap().remove("surfaceSeed");
        palette.as_object_mut().unwrap().remove("colors");
    }
    assert!(
        ThemePackage::parse(&serde_json::to_vec(&value).unwrap()).is_ok(),
        "legacy seed-only JSON must remain valid"
    );
}

#[test]
fn parser_rejects_unknown_fields_and_other_plugin_formats() {
    for pointer in [
        "/script",
        "/bundled",
        "/contributes/sidebar",
        "/contributes/palettes/0/command",
    ] {
        let mut value: Value = serde_json::from_slice(OFFICIAL).unwrap();
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        value
            .pointer_mut(parent)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert(key.into(), json!(true));
        assert!(
            ThemePackage::parse(&serde_json::to_vec(&value).unwrap()).is_err(),
            "accepted {pointer}"
        );
    }
    assert!(
        ThemePackage::parse(include_bytes!(
            "../../../plugins/sidebar-customizer/aether-plugin.json"
        ))
        .is_err()
    );
    assert!(
        ThemePackage::parse(include_bytes!(
            "../../../examples/plugin-checksum/aether-plugin.json"
        ))
        .is_err()
    );
}

#[test]
fn invalid_identity_version_seed_palette_count_and_duplicates_are_rejected() {
    for (pointer, value) in [
        ("/schemaVersion", json!(2)),
        ("/id", json!("../theme")),
        ("/name", json!("")),
        ("/name", json!("line\nbreak")),
        ("/version", json!("1.0")),
        ("/description", json!("x".repeat(2049))),
        ("/contributes/palettes", json!([])),
        ("/contributes/palettes/0/id", json!("")),
        ("/contributes/palettes/0/name", json!("x".repeat(121))),
        ("/contributes/palettes/0/seed", json!("#12345678")),
        ("/contributes/palettes/0/seed", json!("#GG0000")),
        ("/contributes/palettes/0/seed", json!("red")),
    ] {
        let mut document: Value = serde_json::from_slice(OFFICIAL).unwrap();
        *document.pointer_mut(pointer).unwrap() = value;
        assert!(
            ThemePackage::parse(&serde_json::to_vec(&document).unwrap()).is_err(),
            "accepted {pointer}"
        );
    }
    let mut duplicate = package();
    duplicate
        .contributes
        .palettes
        .push(duplicate.contributes.palettes[0].clone());
    assert!(duplicate.validate().is_err());
    let mut too_many = package();
    too_many.contributes.palettes = (0..129)
        .map(|index| {
            let mut palette = too_many.contributes.palettes[0].clone();
            palette.id = format!("color-{index}");
            palette
        })
        .collect();
    assert!(too_many.validate().is_err());
    assert!(
        ThemePackage::parse(&vec![b' '; MAX_THEME_PACKAGE_BYTES + 1])
            .unwrap_err()
            .detail
            .contains("256 KiB")
    );
    let mut exact = OFFICIAL.to_vec();
    exact.resize(MAX_THEME_PACKAGE_BYTES, b' ');
    assert!(ThemePackage::parse(&exact).is_ok());
}

#[test]
fn enabling_disabling_and_uninstalling_preserve_the_base_accent() {
    let mut settings = Settings::default();
    settings.set("accentColor", json!("#123456")).unwrap();
    let mut registry = ThemeRegistry::from_settings(&settings);
    registry.install(package(), true).unwrap();
    assert!(registry.packages[0].enabled);
    registry
        .set_enabled("official.chinese-colors", false)
        .unwrap();
    assert!(
        registry
            .select("official.chinese-colors", "yanzhi")
            .is_err()
    );
    registry
        .set_enabled("official.chinese-colors", true)
        .unwrap();
    registry
        .select("official.chinese-colors", "yanzhi")
        .unwrap();
    saved_registry(&mut settings, &registry);
    assert_eq!(effective_seed(&settings), "#C04851");
    assert_eq!(settings.string("accentColor"), "#123456");
    registry
        .set_enabled("official.chinese-colors", false)
        .unwrap();
    assert!(registry.active.is_none());
    saved_registry(&mut settings, &registry);
    assert_eq!(effective_seed(&settings), "#123456");
    registry
        .set_enabled("official.chinese-colors", true)
        .unwrap();
    assert!(registry.active.is_none());
    registry
        .select("official.chinese-colors", "dailan")
        .unwrap();
    registry.uninstall("official.chinese-colors").unwrap();
    saved_registry(&mut settings, &registry);
    assert_eq!(effective_seed(&settings), "#123456");
    assert!(registry.packages.is_empty());
    assert!(registry.active.is_none());
}

#[test]
fn updating_retains_enablement_replaces_host_source_and_clears_removed_palettes() {
    let mut registry = ThemeRegistry::from_settings(&active_settings());
    let mut update = package();
    update.version = "0.2.0".into();
    update.contributes.palettes[0].seed = "#112233".into();
    registry.install(update.clone(), false).unwrap();
    assert!(registry.packages[0].enabled);
    assert!(!registry.packages[0].bundled);
    assert_eq!(registry.active_palette().unwrap().seed, "#112233");
    update.contributes.palettes.remove(0);
    registry.install(update, true).unwrap();
    assert!(registry.active.is_none());
    assert!(registry.packages[0].bundled);
    let before = registry.clone();
    let mut bad = package();
    bad.version = "invalid".into();
    assert!(registry.install(bad, false).is_err());
    assert_eq!(registry, before);
    assert!(registry.set_enabled("missing", true).is_err());
    assert!(
        registry
            .select("official.chinese-colors", "missing")
            .is_err()
    );
    assert!(registry.uninstall("missing").is_err());
    assert_eq!(registry, before);
}

#[test]
fn registry_rejects_duplicates_invalid_active_and_oversized_libraries() {
    let registry = ThemeRegistry::from_settings(&active_settings());
    for kind in 0..4 {
        let mut bad = registry.clone();
        match kind {
            0 => bad.packages.push(bad.packages[0].clone()),
            1 => bad.active.as_mut().unwrap().palette_id = "missing".into(),
            2 => bad.active.as_mut().unwrap().plugin_id = "missing".into(),
            _ => bad.packages[0].enabled = false,
        }
        assert!(bad.validate().is_err());
        assert!(
            Settings::default()
                .set("themePlugins", serde_json::to_value(bad).unwrap())
                .is_err()
        );
    }
    let mut bounded = ThemeRegistry::default();
    for index in 0..16 {
        let mut package = package();
        package.id = format!("example.theme-{index}");
        bounded.install(package, false).unwrap();
    }
    let before = bounded.clone();
    let mut overflow = package();
    overflow.id = "example.overflow".into();
    assert!(bounded.install(overflow, false).is_err());
    assert_eq!(bounded, before);
}

#[test]
fn activation_and_clear_validate_references_without_changing_the_library() {
    let mut registry = ThemeRegistry::from_settings(&active_settings());
    let packages = registry.packages.clone();
    registry.activate(None).unwrap();
    assert!(registry.active_palette().is_none());
    registry
        .activate(Some(ThemeReference {
            plugin_id: "official.chinese-colors".into(),
            palette_id: "dailan".into(),
        }))
        .unwrap();
    assert_eq!(registry.active_palette().unwrap().seed, "#284877");
    let before = registry.clone();
    assert!(
        registry
            .activate(Some(ThemeReference {
                plugin_id: "missing".into(),
                palette_id: "missing".into()
            }))
            .is_err()
    );
    assert_eq!(registry, before);
    registry.clear();
    assert!(registry.active.is_none());
    assert_eq!(registry.packages, packages);
}

#[test]
fn settings_roundtrip_uses_the_existing_cas_and_import_removes_bundled_authority() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("themes.sqlite3");
    let store = Store::open(&path).unwrap();
    let settings = active_settings();
    let saved = store.save_settings(&settings, 0).unwrap();
    assert_eq!(saved.revision, 1);
    assert_eq!(
        store.save_settings(&settings, 0).unwrap_err().kind,
        AppErrorKind::Conflict
    );
    drop(store);
    let reopened = Store::open(&path).unwrap();
    let loaded = reopened.load_settings().unwrap();
    assert_eq!(
        ThemeRegistry::from_settings(&loaded),
        ThemeRegistry::from_settings(&settings)
    );
    let exported = reopened.export_public().unwrap();
    let (imported, warnings) = Settings::from_legacy(&exported["settings"]).unwrap();
    let imported = ThemeRegistry::from_settings(&imported);
    assert!(!imported.packages[0].bundled);
    assert!(imported.packages[0].enabled && imported.active.is_some());
    assert!(warnings.iter().any(|warning| warning.contains("theme")));
    let file = directory.path().join("theme-settings.json");
    std::fs::write(&file, serde_json::to_vec(&exported).unwrap()).unwrap();
    let target = Store::open_memory().unwrap();
    let plan = aether_core::import::inspect_import(&target, &[file]).unwrap();
    aether_core::import::commit_import(&target, plan.confirm()).unwrap();
    assert!(!ThemeRegistry::from_settings(&target.load_settings().unwrap()).packages[0].bundled);
    let database = rusqlite::Connection::open(path).unwrap();
    let payload: String = database
        .query_row("SELECT payload_json FROM settings WHERE id=1", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert!(
        serde_json::from_str::<Value>(&payload)
            .unwrap()
            .get("themePlugins")
            .is_some()
    );
}

#[test]
fn settings_without_the_new_field_keep_the_old_base_color() {
    let mut settings = Settings::default();
    settings.values.remove("themePlugins");
    settings.validate().unwrap();
    assert!(ThemeRegistry::from_settings(&settings).packages.is_empty());
    assert_eq!(effective_seed(&settings), settings.string("accentColor"));
}

#[test]
fn explicit_base_accent_even_the_same_value_clears_theme_only_after_validation() {
    for accent in ["#123456", "#ABCDEF"] {
        let mut settings = active_settings();
        let packages = ThemeRegistry::from_settings(&settings).packages;
        let before = settings.values.clone();
        assert!(settings.set("accentColor", json!("invalid")).is_err());
        assert_eq!(settings.values, before);
        settings.set("accentColor", json!(accent)).unwrap();
        let registry = ThemeRegistry::from_settings(&settings);
        assert!(registry.active.is_none());
        assert_eq!(registry.packages, packages);
        assert_eq!(effective_seed(&settings), accent);
    }
}

#[test]
fn workbench_captures_theme_reference_and_restores_installed_theme_in_one_transaction() {
    let store = Store::open_memory().unwrap();
    let mut settings = active_settings();
    let profile =
        WorkbenchProfile::capture("themed".into(), "Themed".into(), &settings, vec![]).unwrap();
    let encoded = serde_json::to_value(&profile).unwrap();
    assert_eq!(
        encoded["theme"],
        json!({"pluginId":"official.chinese-colors","paletteId":"yanzhi","seed":"#C04851"})
    );
    assert_eq!(profile.settings["accentColor"], "#123456");
    assert!(!profile.settings.contains_key("themePlugins"));
    let mut registry = ThemeRegistry::from_settings(&settings);
    registry
        .select("official.chinese-colors", "dailan")
        .unwrap();
    let packages = registry.packages.clone();
    saved_registry(&mut settings, &registry);
    let settings = store.save_settings(&settings, 0).unwrap();
    let mut profiles = store.load_workbench_profiles().unwrap();
    profiles.upsert(profile).unwrap();
    let profiles = store.save_workbench_profiles(&profiles, 0).unwrap();
    let (_, applied) = store
        .apply_workbench_profile(Some("themed"), profiles.revision, settings.revision)
        .unwrap();
    assert_eq!(effective_seed(&applied.settings), "#C04851");
    assert_eq!(applied.settings.string("accentColor"), "#123456");
    assert!(applied.missing_plugins.is_empty());
    assert_eq!(
        ThemeRegistry::from_settings(&applied.settings).packages,
        packages
    );
    assert_eq!(effective_seed(&store.load_settings().unwrap()), "#C04851");
}

#[test]
fn missing_disabled_or_removed_palette_uses_snapshot_without_installing_or_enabling() {
    let source = active_settings();
    let mut profiles = WorkbenchProfiles::default();
    profiles
        .upsert(
            WorkbenchProfile::capture("portable".into(), "Portable".into(), &source, vec![])
                .unwrap(),
        )
        .unwrap();
    let exported = profiles.export("portable").unwrap();
    let mut imported = WorkbenchProfiles::default();
    imported.import(&exported).unwrap();
    imported.activate(Some("portable")).unwrap();
    for mode in 0..3 {
        let mut current = Settings::default();
        let mut registry = ThemeRegistry::default();
        if mode > 0 {
            let mut package = package();
            if mode == 2 {
                package.contributes.palettes.remove(0);
            }
            registry.install(package, false).unwrap();
            registry
                .set_enabled("official.chinese-colors", mode == 2)
                .unwrap();
        }
        let packages = registry.packages.clone();
        saved_registry(&mut current, &registry);
        let applied = imported.apply(&current).unwrap();
        assert_eq!(applied.missing_plugins, ["official.chinese-colors"]);
        assert_eq!(applied.settings.string("accentColor"), "#C04851");
        let registry = ThemeRegistry::from_settings(&applied.settings);
        assert_eq!(registry.packages, packages);
        assert!(registry.active.is_none());
    }
}

#[test]
fn default_and_old_profiles_clear_active_theme_and_keep_the_installed_library() {
    let current = active_settings();
    let packages = ThemeRegistry::from_settings(&current).packages;
    let profiles = WorkbenchProfiles::default();
    let applied = profiles.apply(&current).unwrap();
    let registry = ThemeRegistry::from_settings(&applied.settings);
    assert!(registry.active.is_none());
    assert_eq!(registry.packages, packages);
    let legacy = json!({"schemaVersion":1,"profile":{"id":"old","name":"Old","settings":{"accentColor":"#ABCDEF"},"sidebar":null,"commandOrder":[]}});
    let mut profiles = WorkbenchProfiles::default();
    profiles
        .import(&serde_json::to_vec(&legacy).unwrap())
        .unwrap();
    profiles.activate(Some("old")).unwrap();
    let applied = profiles.apply(&current).unwrap();
    assert_eq!(effective_seed(&applied.settings), "#ABCDEF");
    assert!(
        ThemeRegistry::from_settings(&applied.settings)
            .active
            .is_none()
    );
    assert_eq!(
        ThemeRegistry::from_settings(&applied.settings).packages,
        packages
    );
}

#[test]
fn theme_settings_reject_unknown_fields_and_invalid_shapes_atomically() {
    let mut settings = active_settings();
    let before = settings.values.clone();
    for bad in [
        Value::Null,
        json!({"packages":[],"active":null,"source":"official"}),
        {
            let mut value = settings.values["themePlugins"].clone();
            value["packages"][0]["granted"] = json!(["selected-files.read"]);
            value
        },
    ] {
        assert!(settings.set("themePlugins", bad).is_err());
        assert_eq!(settings.values, before);
    }
    let duplicate = br##"{"schemaVersion":1,"id":"example.colors","name":"Colors","version":"1.0.0","contributes":{"palettes":[{"id":"one","name":"One","seed":"#123456","seed":"#ABCDEF"}]}}"##;
    assert!(ThemePackage::parse(duplicate).is_err());
}

#[test]
fn theme_profile_rejects_bad_fallbacks_and_package_payloads_without_changing_profiles() {
    let current = active_settings();
    let profile =
        WorkbenchProfile::capture("portable".into(), "Portable".into(), &current, vec![]).unwrap();
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile.clone()).unwrap();
    let before = profiles.clone();
    for (pointer, value) in [
        ("/theme/seed", json!("#12345678")),
        ("/theme/pluginId", json!("../theme")),
        ("/theme/paletteId", json!("")),
    ] {
        let mut profile = serde_json::to_value(&profile).unwrap();
        *profile.pointer_mut(pointer).unwrap() = value;
        assert!(
            profiles
                .import(&serde_json::to_vec(&json!({"schemaVersion":1,"profile":profile})).unwrap())
                .is_err()
        );
        assert_eq!(profiles, before);
    }
    let mut bad = profile.clone();
    bad.settings.insert(
        "themePlugins".into(),
        current.values["themePlugins"].clone(),
    );
    assert!(profiles.upsert(bad).is_err());
    let mut payload = serde_json::to_value(profile).unwrap();
    payload["theme"]["bundled"] = json!(true);
    assert!(
        profiles
            .import(&serde_json::to_vec(&json!({"schemaVersion":1,"profile":payload})).unwrap())
            .is_err()
    );
    assert_eq!(profiles, before);
}

#[test]
fn workbench_uses_the_installed_palette_after_an_update_and_keeps_snapshot_for_missing_package() {
    let mut settings = active_settings();
    let mut profiles = WorkbenchProfiles::default();
    profiles
        .upsert(
            WorkbenchProfile::capture("portable".into(), "Portable".into(), &settings, vec![])
                .unwrap(),
        )
        .unwrap();
    profiles.activate(Some("portable")).unwrap();
    let mut registry = ThemeRegistry::from_settings(&settings);
    let mut updated = package();
    updated.version = "0.2.0".into();
    updated.contributes.palettes[0].seed = "#112233".into();
    registry.install(updated, true).unwrap();
    saved_registry(&mut settings, &registry);
    let applied = profiles.apply(&settings).unwrap();
    assert_eq!(effective_seed(&applied.settings), "#112233");
    assert_eq!(applied.settings.string("accentColor"), "#123456");
    registry.uninstall("official.chinese-colors").unwrap();
    saved_registry(&mut settings, &registry);
    assert_eq!(
        effective_seed(&profiles.apply(&settings).unwrap().settings),
        "#C04851"
    );
}

#[test]
fn importing_unrelated_preferences_preserves_the_existing_trusted_theme_library() {
    let store = Store::open_memory().unwrap();
    let settings = active_settings();
    store.save_settings(&settings, 0).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("settings.json");
    std::fs::write(
        &file,
        serde_json::to_vec(&json!({"format":"aether-gpui","settings":{"fontSize":18}})).unwrap(),
    )
    .unwrap();
    let plan = aether_core::import::inspect_import(&store, &[file]).unwrap();
    aether_core::import::commit_import(&store, plan.confirm()).unwrap();
    let current = store.load_settings().unwrap();
    assert_eq!(current.number("fontSize"), 18.);
    assert_eq!(
        ThemeRegistry::from_settings(&current),
        ThemeRegistry::from_settings(&settings)
    );
}
