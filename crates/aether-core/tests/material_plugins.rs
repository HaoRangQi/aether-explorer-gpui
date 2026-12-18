use aether_core::material_plugins::{
    MAX_MATERIAL_PACKAGE_BYTES, MaterialPackage, MaterialRegistry, MaterialSource,
};
use aether_core::{Settings, Store};
use serde_json::json;

fn material_value() -> serde_json::Value {
    json!({"packages":[{"package":{
        "schemaVersion":1,"id":"example.native-glass","name":"Native glass",
        "version":"1.0.0","description":"Native surface",
        "contributes":{"material":{"source":"native"}}
    },"enabled":false,"bundled":false}]})
}

fn package() -> MaterialPackage {
    serde_json::from_value(material_value()["packages"][0]["package"].clone()).unwrap()
}

#[test]
fn toolbar_backdrop_is_opt_in_and_strictly_typed() {
    let bytes = include_bytes!("../../../plugins/materials/toolbar-glass.json");
    let mut value: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    value["contributes"]["material"]["style"]
        .as_object_mut()
        .unwrap()
        .remove("backdropRefraction");
    let legacy = MaterialPackage::parse(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert!(
        !legacy
            .contributes
            .material
            .style
            .unwrap()
            .backdrop_refraction
    );
    value["contributes"]["material"]["style"]["backdropRefraction"] = json!(true);
    let requested = MaterialPackage::parse(&serde_json::to_vec(&value).unwrap())
        .expect("toolbar materials must accept explicit backdrop refraction");
    assert!(
        requested
            .contributes
            .material
            .style
            .unwrap()
            .backdrop_refraction
    );
    value["contributes"]["material"]["style"]["backdropRefraction"] = json!("true");
    assert!(MaterialPackage::parse(&serde_json::to_vec(&value).unwrap()).is_err());
}

#[test]
fn service_and_nested_slots_resolve_from_enabled_packages_in_any_order() {
    use aether_core::plugins::{CodePluginRegistry, PluginSource};
    let mut settings = Settings::default();
    settings
        .set("liquidGlassSource", json!("wallpaper"))
        .unwrap();
    let mut materials = MaterialRegistry::default();
    let mut code = CodePluginRegistry::default();
    let root = MaterialPackage::parse(include_bytes!(
        "../../../plugins/materials/wallpaper-refraction.json"
    ))
    .unwrap();
    let extension = |id: &str, parent: &str, slot: &str| {
        MaterialPackage::parse(&serde_json::to_vec(&json!({
            "schemaVersion":2,"id":id,"version":"1.0.0","name":id,
            "contributes":{"material":{"source":"backgroundPresets","presetSlot":"more",
                "extends":{"pluginId":parent,"slot":slot},"colorPresets":[{"id":"ink","label":"墨","english":"Ink","alpha":32}]}}
        })).unwrap()).unwrap()
    };
    materials
        .install(extension("example.leaf", "example.parent", "more"), false)
        .unwrap();
    materials
        .install(extension("example.parent", &root.id, "tints"), false)
        .unwrap();
    materials
        .install(extension("example.sibling", &root.id, "wrong"), false)
        .unwrap();
    materials.install(root, true).unwrap();
    assert!(!materials.effective(&settings, &code).has_window_material());
    let manifest = aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
        "../../../examples/plugin-refraction/aether-plugin.json"
    ))
    .unwrap();
    code.install(manifest.clone(), "a".repeat(64), PluginSource::Local)
        .unwrap();
    assert!(!materials.effective(&settings, &code).has_window_material());
    code.set_enabled(&manifest.id, true).unwrap();
    let count = |m: &MaterialRegistry, c: &CodePluginRegistry| {
        m.effective(&settings, c)
            .selected_color_presets(&settings)
            .map(|p| p.len())
    };
    assert_eq!(count(&materials, &code), Some(3));
    materials.set_enabled("example.parent", false).unwrap();
    assert_eq!(count(&materials, &code), Some(1));
    materials.set_enabled("example.parent", true).unwrap();
    code.set_enabled(&manifest.id, false).unwrap();
    assert_eq!(count(&materials, &code), None);
    code.set_enabled(&manifest.id, true).unwrap();
    assert_eq!(count(&materials, &code), Some(3));
    let mut replacement = manifest.clone();
    replacement.contributes.surface_field.as_mut().unwrap().id = "different".into();
    code.install(replacement, "b".repeat(64), PluginSource::Local)
        .unwrap();
    code.set_enabled(&manifest.id, true).unwrap();
    assert_eq!(count(&materials, &code), None);
    code.rollback(&manifest.id).unwrap();
    code.set_enabled(&manifest.id, true).unwrap();
    materials
        .install(extension("example.parent", "example.leaf", "more"), false)
        .unwrap();
    assert_eq!(count(&materials, &code), Some(1));
    materials
        .uninstall("official.wallpaper-refraction")
        .unwrap();
    assert_eq!(count(&materials, &code), None);
}

#[test]
fn public_material_schema_is_small_strict_data_without_host_authority() {
    let good = material_value()["packages"][0]["package"].clone();
    assert_eq!(
        MaterialPackage::parse(&serde_json::to_vec(&good).unwrap()).unwrap(),
        package()
    );
    for (pointer, value) in [
        ("/schemaVersion", json!(2)),
        ("/id", json!("../invalid")),
        ("/name", json!("\n")),
        ("/version", json!("1.0")),
        ("/version", json!("1.0.beta")),
        ("/description", json!("x".repeat(2049))),
        ("/contributes/material/source", json!("code")),
        ("/contributes/material/source", json!(null)),
    ] {
        let mut bad = good.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        assert!(
            MaterialPackage::parse(&serde_json::to_vec(&bad).unwrap()).is_err(),
            "{pointer}"
        );
    }
    for pointer in ["", "/contributes", "/contributes/material"] {
        for key in [
            "script",
            "permissions",
            "capabilities",
            "enabled",
            "bundled",
            "shader",
            "palettes",
            "sidebar",
        ] {
            let mut bad = good.clone();
            bad.pointer_mut(pointer)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .insert(key.into(), json!(true));
            assert!(
                MaterialPackage::parse(&serde_json::to_vec(&bad).unwrap()).is_err(),
                "{pointer}/{key}"
            );
        }
    }
    let duplicate = br#"{"schemaVersion":1,"id":"x","name":"X","version":"1.0.0","contributes":{"material":{"source":"native","source":"wallpaper"}}}"#;
    assert!(MaterialPackage::parse(duplicate).is_err());
    let mut exact = serde_json::to_vec(&good).unwrap();
    exact.resize(MAX_MATERIAL_PACKAGE_BYTES, b' ');
    assert!(MaterialPackage::parse(&exact).is_ok());
    exact.push(b' ');
    assert!(MaterialPackage::parse(&exact).is_err());
}

#[test]
fn install_enable_disable_uninstall_and_not_found_are_explicit() {
    let mut registry = MaterialRegistry::default();
    assert!(!registry.has_installed());
    registry.install(package(), true).unwrap();
    assert!(registry.has_installed());
    assert!(registry.has_window_material());
    assert!(registry.is_source_installed(MaterialSource::Native));
    assert!(registry.is_source_enabled(MaterialSource::Native));
    assert!(!registry.is_source_installed(MaterialSource::Wallpaper));
    assert!(registry.packages[0].bundled);
    registry.set_enabled("example.native-glass", true).unwrap();
    assert!(registry.is_source_enabled(MaterialSource::Native));
    registry.set_enabled("example.native-glass", false).unwrap();
    assert!(!registry.is_source_enabled(MaterialSource::Native));
    assert!(registry.is_source_installed(MaterialSource::Native));
    assert!(!registry.has_window_material());
    registry.set_enabled("example.native-glass", true).unwrap();
    registry.uninstall("example.native-glass").unwrap();
    assert!(!registry.has_installed());
    assert!(registry.set_enabled("missing", true).is_err());
    assert!(registry.uninstall("missing").is_err());
}

fn toolbar_package() -> MaterialPackage {
    MaterialPackage::parse(include_bytes!(
        "../../../plugins/materials/toolbar-glass.json"
    ))
    .unwrap()
}

#[test]
fn toolbar_requires_a_bounded_style_and_window_sources_reject_it() {
    let mut empty = material_value()["packages"][0]["package"].clone();
    empty["contributes"]["material"]["source"] = json!("toolbar");
    assert!(MaterialPackage::parse(&serde_json::to_vec(&empty).unwrap()).is_err());
    let good = serde_json::to_value(toolbar_package()).unwrap();
    for (path, bad) in [
        ("/source", json!("native")),
        ("/style", json!(null)),
        ("/style/light/container/top/color", json!("unknown")),
        ("/style/light/container/top/opacity", json!(101)),
        ("/style/dark/selected/bottom/lighten", json!(101)),
        ("/style/light/container/shadows/0/blur", json!(255)),
        ("/style/light/container/shadows", json!([{}, {}, {}, {}])),
        ("/style/dark/selected/radius", json!(255)),
    ] {
        let mut value = good.clone();
        *value["contributes"]["material"].pointer_mut(path).unwrap() = bad;
        assert!(
            MaterialPackage::parse(&serde_json::to_vec(&value).unwrap()).is_err(),
            "{path}"
        );
    }
}

#[test]
fn toolbar_glass_is_an_independent_toggleable_material_provider() {
    let package = toolbar_package();
    let mut registry = MaterialRegistry::default();

    registry.install(package, true).unwrap();
    assert!(!registry.has_window_material());
    assert!(registry.is_source_installed(MaterialSource::Toolbar));
    assert!(registry.is_source_enabled(MaterialSource::Toolbar));
    assert!(registry.toolbar_style().is_some());
    assert!(!registry.is_source_installed(MaterialSource::Native));
    assert!(!registry.is_source_installed(MaterialSource::Wallpaper));

    registry
        .set_enabled("official.toolbar-glass", false)
        .unwrap();
    assert!(registry.toolbar_style().is_none());
    assert!(registry.validate().is_ok());
}

#[test]
fn fresh_profile_gets_toolbar_glass_once_without_overwriting_existing_material_choices() {
    let mut fresh = Settings::default();
    assert!(aether_core::material_plugins::install_default_toolbar(&mut fresh).unwrap());
    let registry = MaterialRegistry::from_settings(&fresh);
    assert_eq!(registry.packages.len(), 1);
    assert_eq!(registry.packages[0].package.id, "official.toolbar-glass");
    assert!(registry.packages[0].enabled);
    assert!(registry.packages[0].bundled);
    assert!(!aether_core::material_plugins::install_default_toolbar(&mut fresh).unwrap());

    let mut existing = Settings::default();
    let mut registry = MaterialRegistry::default();
    registry
        .install(
            MaterialPackage::parse(include_bytes!(
                "../../../plugins/materials/native-glass.json"
            ))
            .unwrap(),
            true,
        )
        .unwrap();
    existing
        .set(
            "materialPlugins",
            serde_json::to_value(registry.clone()).unwrap(),
        )
        .unwrap();
    assert!(!aether_core::material_plugins::install_default_toolbar(&mut existing).unwrap());
    assert_eq!(MaterialRegistry::from_settings(&existing), registry);
}

#[test]
fn toolbar_glass_conflicts_are_atomic_and_do_not_disable_other_sources() {
    let mut registry = MaterialRegistry::default();
    let glass = toolbar_package();
    registry.install(glass.clone(), true).unwrap();
    registry.install(package(), true).unwrap();
    assert!(registry.has_window_material());
    let before = registry.clone();

    let mut competing = glass;
    competing.id = "example.toolbar-glass".into();
    let error = registry.install(competing, false).unwrap_err();
    assert_eq!(error.code, "material.conflict");
    assert_eq!(registry, before);
    assert!(registry.is_source_enabled(MaterialSource::Toolbar));
}

#[test]
fn material_json_schema_accepts_the_official_toolbar_glass_provider() {
    let parsed = toolbar_package();
    assert_eq!(parsed.id, "official.toolbar-glass");
    assert_eq!(parsed.contributes.material.source.id(), "toolbar");
    let style = parsed.contributes.material.style.unwrap();
    assert_ne!(style.light, style.dark);
    assert_ne!(style.light.container, style.light.selected);
}

#[test]
fn only_one_provider_per_source_may_be_enabled_and_conflict_is_atomic() {
    let mut registry = MaterialRegistry::default();
    registry.install(package(), true).unwrap();
    let mut local = package();
    local.id = "example.local-glass".into();
    let before = registry.clone();
    assert!(registry.install(local.clone(), false).is_err());
    assert_eq!(registry, before);
    registry.set_enabled("example.native-glass", false).unwrap();
    registry.install(local, false).unwrap();
    registry.set_enabled("example.local-glass", false).unwrap();
    let mut wallpaper = package();
    wallpaper.id = "example.wallpaper".into();
    wallpaper.contributes.material.source = MaterialSource::Wallpaper;
    registry.install(wallpaper, true).unwrap();
    registry.set_enabled("example.native-glass", true).unwrap();
    registry.set_enabled("example.wallpaper", true).unwrap();
    let before = registry.clone();
    let error = registry
        .set_enabled("example.local-glass", true)
        .unwrap_err();
    assert_eq!(error.code, "material.conflict");
    assert!(error.detail.contains("example.native-glass"));
    assert_eq!(registry, before);
    registry.set_enabled("example.native-glass", false).unwrap();
    registry.set_enabled("example.local-glass", true).unwrap();
    assert!(registry.is_source_enabled(MaterialSource::Native));
    assert!(registry.is_source_enabled(MaterialSource::Wallpaper));
}

#[test]
fn replacement_enables_the_new_source_without_inheriting_host_provenance() {
    let mut registry = MaterialRegistry::default();
    registry.install(package(), true).unwrap();
    registry.set_enabled("example.native-glass", true).unwrap();
    registry.install(package(), false).unwrap();
    assert!(registry.packages[0].enabled && !registry.packages[0].bundled);
    registry.set_enabled("example.native-glass", true).unwrap();
    let mut update = package();
    update.version = "1.1.0".into();
    update.contributes.material.source = MaterialSource::Wallpaper;
    registry.install(update, false).unwrap();
    assert!(registry.is_source_enabled(MaterialSource::Wallpaper));
    assert!(!registry.is_source_installed(MaterialSource::Native));
    assert_eq!(registry.packages.len(), 1);
}

#[test]
fn malformed_registry_and_install_limits_cannot_mutate_settings() {
    let mut settings = Settings::default();
    settings.set("materialPlugins", material_value()).unwrap();
    let before = settings.values.clone();
    let mut duplicate = material_value();
    let repeated = duplicate["packages"][0].clone();
    duplicate["packages"].as_array_mut().unwrap().push(repeated);
    let mut conflict = material_value();
    conflict["packages"][0]["enabled"] = json!(true);
    let mut second = conflict["packages"][0].clone();
    second["package"]["id"] = json!("example.other-native");
    conflict["packages"].as_array_mut().unwrap().push(second);
    let mut unknown = material_value();
    unknown["packages"][0]["granted"] = json!([]);
    for bad in [
        json!(null),
        json!([]),
        json!({"packages":[],"active":"native"}),
        duplicate,
        conflict,
        unknown,
    ] {
        assert!(settings.set("materialPlugins", bad).is_err());
        assert_eq!(settings.values, before);
    }
    let mut registry = MaterialRegistry::default();
    for index in 0..16 {
        let mut package = package();
        package.id = format!("example.material-{index}");
        let id = package.id.clone();
        registry.install(package, false).unwrap();
        registry.set_enabled(&id, false).unwrap();
    }
    let before = registry.clone();
    let mut extra = package();
    extra.id = "example.seventeenth".into();
    assert!(registry.install(extra, false).is_err());
    assert_eq!(registry, before);
}

#[test]
fn official_material_sources_are_public_json_packages() {
    let native = MaterialPackage::parse(include_bytes!(
        "../../../plugins/materials/native-glass.json"
    ))
    .unwrap();
    let wallpaper = MaterialPackage::parse(include_bytes!(
        "../../../plugins/materials/wallpaper-refraction.json"
    ))
    .unwrap();
    assert_eq!(native.id, "official.native-glass");
    assert_eq!(wallpaper.id, "official.wallpaper-refraction");
    assert_eq!(native.contributes.material.source, MaterialSource::Native);
    assert_eq!(native.contributes.material.color_presets[0].id, "glass");
    assert_eq!(native.contributes.material.color_presets[0].alpha, 16);
    assert_eq!(
        wallpaper.contributes.material.source,
        MaterialSource::Wallpaper
    );
}

#[test]
fn selected_window_provider_owns_its_color_presets() {
    let native = MaterialPackage::parse(include_bytes!(
        "../../../plugins/materials/native-glass.json"
    ))
    .unwrap();
    let mut registry = MaterialRegistry::default();
    registry.install(native, true).unwrap();
    let mut settings = Settings::default();
    settings.set("liquidGlassSource", json!("native")).unwrap();
    let presets = registry
        .selected_color_presets(&settings)
        .expect("enabled window provider should contribute presets");
    assert_eq!(
        presets
            .iter()
            .map(|(_, preset)| preset.id.as_str())
            .collect::<Vec<_>>(),
        ["glass"]
    );

    registry
        .set_enabled("official.native-glass", false)
        .unwrap();
    assert!(registry.selected_color_presets(&settings).is_none());
}

#[test]
fn preset_extensions_follow_their_parent_and_keep_distinct_package_ids() {
    let mut registry = MaterialRegistry::default();
    let mut settings = Settings::default();
    settings.set("liquidGlassSource", json!("native")).unwrap();
    let mut cards =
        MaterialPackage::parse(include_bytes!("../../../examples/glass-swatches.json")).unwrap();
    registry.install(cards.clone(), false).unwrap();
    assert!(registry.selected_color_presets(&settings).is_none());
    cards.id = "another.cards".into();
    registry.install(cards, false).unwrap();
    registry.install(package(), false).unwrap();
    let items = registry.selected_color_presets(&settings).unwrap();
    assert_eq!(items.len(), 6);
    assert_eq!(items[0].0, "another.cards");
    assert_eq!(items[3].0, "example.glass-swatches");
    assert_eq!(items[3].1.color.as_deref(), Some("#589AD8"));
    registry.set_enabled("another.cards", false).unwrap();
    registry.set_enabled("example.native-glass", false).unwrap();
    assert!(registry.selected_color_presets(&settings).is_none());
    registry.set_enabled("example.native-glass", true).unwrap();
    assert_eq!(registry.selected_color_presets(&settings).unwrap().len(), 3);
    registry.uninstall("example.glass-swatches").unwrap();
    assert!(
        registry
            .selected_color_presets(&settings)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn preset_packages_reject_invalid_or_unbounded_contributions() {
    let mut package: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../../examples/glass-swatches.json")).unwrap();
    let item = package["contributes"]["material"]["colorPresets"][0].clone();
    for (key, value) in [
        ("color", json!("#FF")),
        ("alpha", json!(101)),
        ("surfaceOpacity", json!(101)),
        ("id", json!("a:b")),
        ("label", json!("")),
        ("script", json!("x")),
    ] {
        let mut bad = item.clone();
        bad[key] = value;
        package["contributes"]["material"]["colorPresets"] = json!([bad]);
        assert!(
            MaterialPackage::parse(&serde_json::to_vec(&package).unwrap()).is_err(),
            "{key}"
        );
    }
    for items in [
        json!([]),
        json!([item, item]),
        json!([item, item, item, item, item, item, item]),
    ] {
        package["contributes"]["material"]["colorPresets"] = items;
        assert!(MaterialPackage::parse(&serde_json::to_vec(&package).unwrap()).is_err());
    }
}

#[test]
fn material_registry_uses_the_existing_settings_cas_and_survives_restart() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("material.sqlite3");
    let store = Store::open(&path).unwrap();
    let stale = store.load_settings().unwrap();
    let mut settings = stale.clone();
    let mut value = material_value();
    value["packages"][0]["enabled"] = json!(true);
    assert!(
        settings.set("materialPlugins", value.clone()).is_ok(),
        "material registry must be accepted by Settings"
    );
    settings.set("enableLiquidGlass", json!(true)).unwrap();
    settings.set("liquidGlassRange", json!(37)).unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    assert!(store.save_settings(&stale, stale.revision).is_err());
    drop(store);
    let loaded = Store::open(&path).unwrap().load_settings().unwrap();
    assert_eq!(loaded.values["materialPlugins"], value);
    assert!(loaded.bool("enableLiquidGlass"));
    assert_eq!(loaded.liquid_glass_range(), 37);
}

#[test]
fn workbench_profiles_keep_material_installation_and_enablement_outside_the_profile() {
    use aether_core::workbench::WorkbenchProfile;
    let store = Store::open_memory().unwrap();
    let mut settings = store.load_settings().unwrap();
    let mut registry = MaterialRegistry::default();
    registry.install(package(), false).unwrap();
    registry.set_enabled("example.native-glass", true).unwrap();
    settings
        .set("materialPlugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    settings.set("enableLiquidGlass", json!(true)).unwrap();
    let profile = WorkbenchProfile::capture(
        "material-request".into(),
        "Material request".into(),
        &settings,
        vec![],
    )
    .unwrap();
    assert!(!profile.settings.contains_key("materialPlugins"));
    let mut profiles = store.load_workbench_profiles().unwrap();
    profiles.upsert(profile.clone()).unwrap();
    let profiles = store
        .save_workbench_profiles(&profiles, profiles.revision)
        .unwrap();
    registry.set_enabled("example.native-glass", false).unwrap();
    settings
        .set("materialPlugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    settings.set("enableLiquidGlass", json!(false)).unwrap();
    let settings = store.save_settings(&settings, settings.revision).unwrap();
    let (_, applied) = store
        .apply_workbench_profile(
            Some("material-request"),
            profiles.revision,
            settings.revision,
        )
        .unwrap();
    assert!(applied.settings.bool("enableLiquidGlass"));
    assert_eq!(MaterialRegistry::from_settings(&applied.settings), registry);
    let mut forged = profile;
    forged
        .settings
        .insert("materialPlugins".into(), material_value());
    let mut profiles = store.load_workbench_profiles().unwrap();
    assert!(profiles.upsert(forged).is_err());
}

#[test]
fn json_arrays_cannot_impersonate_material_objects_at_any_package_boundary() {
    let good = material_value()["packages"][0]["package"].clone();
    for (pointer, value) in [
        ("/contributes/material", json!(["native"])),
        ("/contributes", json!([{"source":"native"}])),
        (
            "",
            json!([1,"example.native-glass","Native glass","1.0.0","",{"material":{"source":"native"}}]),
        ),
    ] {
        let mut bad = good.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        assert!(
            MaterialPackage::parse(&serde_json::to_vec(&bad).unwrap()).is_err(),
            "{pointer}"
        );
    }
    for installed in [
        json!([good.clone(), false, false]),
        json!({"package":[1,"example.native-glass","Native glass","1.0.0","",{"material":{"source":"native"}}],"enabled":false,"bundled":false}),
    ] {
        let mut settings = Settings::default();
        assert!(
            settings
                .set("materialPlugins", json!({"packages":[installed]}))
                .is_err()
        );
    }
}

#[test]
fn old_settings_and_imports_do_not_install_any_material_package() {
    let mut old = Settings::default();
    old.values.remove("materialPlugins");
    old.set("enableLiquidGlass", json!(true)).unwrap();
    old.set("liquidGlassSource", json!("wallpaper")).unwrap();
    old.set("transparency", json!(43)).unwrap();
    old.validate().unwrap();
    let (imported, _) = Settings::from_legacy(&serde_json::to_value(old.values).unwrap()).unwrap();
    assert_eq!(
        imported.values.get("materialPlugins"),
        Some(&json!({"packages":[]}))
    );
    assert!(imported.bool("enableLiquidGlass"));
    assert_eq!(imported.liquid_glass_source(), "wallpaper");
    assert_eq!(imported.number("transparency"), 43.);
}

#[test]
fn material_import_revokes_claimed_official_source() {
    let mut value = material_value();
    value["packages"][0]["bundled"] = json!(true);
    let (imported, warnings) = Settings::from_legacy(&json!({"materialPlugins": value})).unwrap();
    assert_eq!(
        imported.values["materialPlugins"]["packages"][0]["bundled"],
        json!(false)
    );
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("material source"))
    );
}
