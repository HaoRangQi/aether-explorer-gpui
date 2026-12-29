use aether_core::Settings;
use serde_json::json;

#[test]
fn icon_preferences_are_accepted_without_changing_existing_appearance() {
    let mut settings = Settings::default();
    let before = settings.values.clone();
    settings
        .set("iconPlugins", json!({"packages":[],"active":null}))
        .expect("file icon plugins must be a supported preference");
    for (key, value) in before {
        assert_eq!(settings.values[&key], value);
    }
}

use aether_core::{
    Store,
    icon_plugins::{IconPackage, IconRegistry, bundled_packages, original_package},
    plugins::{OfficialPluginCatalog, OfficialPluginChange},
    workbench::{WorkbenchProfile, WorkbenchProfiles},
};

#[test]
fn default_icons_are_built_in_and_cannot_be_installed_as_a_plugin() {
    assert!(
        bundled_packages()
            .iter()
            .all(|p| p.id != original_package().id)
    );
    assert_eq!(bundled_packages().len(), 1);
    let mut registry = IconRegistry::default();
    for bundled in [true, false] {
        assert!(
            registry
                .install(original_package().clone(), bundled)
                .is_err()
        );
        assert_eq!(registry, IconRegistry::default());
    }
}

#[test]
fn centered_badges_round_trip_while_legacy_badges_keep_their_default_shape() {
    let legacy = serde_json::to_value(original_package()).unwrap();
    let mut value = legacy.clone();
    value["contributes"]["fileIcons"]["icons"]["document"]["badgePosition"] = json!("center");
    let centered = IconPackage::parse(&serde_json::to_vec(&value).unwrap())
        .expect("icon packages can center an actual extension label");
    assert_eq!(serde_json::to_value(&centered).unwrap(), value);
    assert_eq!(
        serde_json::to_value(IconPackage::parse(&serde_json::to_vec(&legacy).unwrap()).unwrap())
            .unwrap(),
        legacy,
        "legacy packages must not gain fields that older readers reject"
    );
    value["contributes"]["fileIcons"]["icons"]["document"]["badgePosition"] = json!("bottom");
    assert_eq!(
        serde_json::to_value(IconPackage::parse(&serde_json::to_vec(&value).unwrap()).unwrap())
            .unwrap(),
        legacy
    );
    for invalid in [json!("unknown"), json!(false), json!({}), json!(null)] {
        value["contributes"]["fileIcons"]["icons"]["document"]["badgePosition"] = invalid;
        assert!(IconPackage::parse(&serde_json::to_vec(&value).unwrap()).is_err());
    }
}

#[test]
fn legacy_original_registry_and_workbench_reference_resolve_to_default() {
    let mut settings = Settings::default();
    let soft = bundled_packages()
        .iter()
        .find(|p| p.id == "official.icons-soft-color")
        .unwrap();
    settings
        .set(
            "iconPlugins",
            json!({
                "packages": [
                    {"package": original_package(), "enabled": true, "bundled": true},
                    {"package": soft, "enabled": false, "bundled": true}
                ],
                "active": original_package().id
            }),
        )
        .unwrap();
    let before = settings.values.clone();
    let registry = IconRegistry::from_settings(&settings);
    assert_eq!(
        settings.values, before,
        "reading must not rewrite persisted preferences"
    );
    assert_eq!(registry.active, None);
    assert_eq!(registry.packages.len(), 1);
    assert_eq!(registry.packages[0].package, *soft);
    assert!(!registry.packages[0].enabled);
    assert_eq!(registry.active_package(), original_package());
    let mut profile =
        WorkbenchProfile::capture("legacy".into(), "Legacy".into(), &settings, vec![]).unwrap();
    profile.icons = Some(original_package().id.clone());
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile).unwrap();
    profiles.activate(Some("legacy")).unwrap();
    let applied = profiles.apply(&Settings::default()).unwrap();
    assert!(applied.missing_plugins.is_empty());
    assert_eq!(
        IconRegistry::from_settings(&applied.settings),
        IconRegistry::default()
    );
}

#[test]
fn lifecycle_preserves_selection_until_explicit_use_and_recovers_original() {
    let mut registry = IconRegistry::default();
    assert_eq!(registry.active_package(), original_package());
    let package = bundled_packages()[0].clone();
    registry.install(package.clone(), true).unwrap();
    assert_eq!(registry.active, None);
    registry.select(Some(&package.id)).unwrap();
    assert_eq!(registry.active_package(), &package);
    registry.install(package.clone(), true).unwrap();
    assert_eq!(registry.active.as_deref(), Some(package.id.as_str()));
    registry.set_enabled(&package.id, false).unwrap();
    assert_eq!(registry.active, None);
    assert!(registry.select(Some(&package.id)).is_err());
    registry.set_enabled(&package.id, true).unwrap();
    assert_eq!(registry.active, None);
    assert!(registry.uninstall(&package.id).is_err());
    let mut local = package.clone();
    local.id = "example.icons".into();
    registry.install(local.clone(), false).unwrap();
    registry.select(Some(&local.id)).unwrap();
    registry.uninstall(&local.id).unwrap();
    assert_eq!(registry.active_package(), original_package());
    let before = registry.clone();
    assert!(registry.select(Some("missing")).is_err());
    assert_eq!(registry, before);
    assert!(registry.set_enabled("missing", true).is_err());
    assert!(registry.uninstall("missing").is_err());
}

#[test]
fn svg_contract_rejects_external_dynamic_incomplete_and_oversize_packages() {
    let good = bundled_packages()[0].clone();
    for svg in [
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 64 64\"><script/></svg>",
        "<svg viewBox=\"0 0 64 64\"><image href=\"file:///tmp/icon.png\"/></svg>",
        "<svg viewBox=\"0 0 64 64\"><path onload=\"run()\" d=\"M0 0\"/></svg>",
        "<svg viewBox=\"0 0 64 64\"><path fill=\"url(https://example.com/x)\" d=\"M0 0\"/></svg>",
        "<!DOCTYPE svg [<!ENTITY x SYSTEM 'file:///tmp/x'>]><svg viewBox=\"0 0 64 64\">&x;</svg>",
        "<svg viewBox=\"0 0 0 64\"/>",
        "<svg viewBox=\"0 0 64 64\"/><svg viewBox=\"0 0 64 64\"/>",
        "<svg viewBox=\"0 0 64 64\"><path/></g>",
    ] {
        let mut bad = good.clone();
        bad.contributes
            .file_icons
            .icons
            .get_mut("generic")
            .unwrap()
            .svg = svg.into();
        assert!(bad.validate().is_err(), "accepted {svg}");
    }
    let mut bad = good.clone();
    bad.contributes.file_icons.icons.remove("folder");
    assert!(bad.validate().is_err());
    let mut bad = good.clone();
    bad.contributes
        .file_icons
        .icons
        .get_mut("generic")
        .unwrap()
        .svg = " ".repeat(32769);
    assert!(bad.validate().is_err());
    let mut value = json!(good);
    value["contributes"]["fileIcons"]["unexpected"] = true.into();
    assert!(IconPackage::parse(&serde_json::to_vec(&value).unwrap()).is_err());
    assert!(IconPackage::parse(&vec![b' '; 512 * 1024 + 1]).is_err());
    let mut sequence = json!(good);
    let generic = sequence["contributes"]["fileIcons"]["icons"]["generic"].clone();
    sequence["contributes"]["fileIcons"]["icons"]["generic"] = json!([generic["svg"], false]);
    assert!(IconPackage::parse(&serde_json::to_vec(&sequence).unwrap()).is_err());
}

#[test]
fn folder_tints_are_simultaneous_and_never_change_file_icons() {
    let mut package = bundled_packages()[0].clone();
    let icons = &mut package.contributes.file_icons;
    icons.icons.get_mut("folder").unwrap().svg = "<svg viewBox=\"0 0 64 64\"><path d=\"M0 0h64v64z\" fill=\"#000000\"/><path d=\"M0 0h32v32z\" fill=\"#ffffff\"/></svg>".into();
    icons.folder_tints = [("#000000".into(), 1.), ("#ffffff".into(), 0.)]
        .into_iter()
        .collect();
    package.validate().unwrap();
    let tinted = package.svg_for("folder", Some(0xff0000));
    assert!(tinted.contains("fill=\"#ffffff\""));
    assert!(tinted.contains("fill=\"#ff0000\""));
    assert_eq!(
        package.svg_for("pdf", Some(0xff0000)),
        package.svg_for("pdf", None)
    );
    assert_eq!(
        package.svg_for("unknown", None),
        package.svg_for("generic", None)
    );
}

#[test]
fn malformed_registry_update_is_atomic_and_import_cannot_claim_official() {
    let mut registry = IconRegistry::default();
    let mut package = bundled_packages()[0].clone();
    registry.install(package.clone(), true).unwrap();
    registry.select(Some(&package.id)).unwrap();
    let before = registry.clone();
    package.schema_version = 2;
    assert!(registry.install(package, true).is_err());
    assert_eq!(registry, before);
    let mut settings = Settings::default();
    settings.set("iconPlugins", json!(registry)).unwrap();
    let before = settings.values.clone();
    for bad in [
        json!({"packages":[],"active":"missing"}),
        json!({"packages":[[]]}),
        json!([]),
    ] {
        assert!(settings.set("iconPlugins", bad).is_err());
        assert_eq!(settings.values, before);
    }
    let (imported, warnings) = Settings::from_legacy(&json!(settings.values)).unwrap();
    let imported = IconRegistry::from_settings(&imported);
    assert!(!imported.packages[0].bundled);
    assert_eq!(imported.active, registry.active);
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("Imported icon source is local"))
    );
}

#[test]
fn settings_cas_restart_and_workbench_keep_selection_without_installing_dependencies() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("icons.sqlite3");
    let store = Store::open(&path).unwrap();
    let mut settings = store.load_settings().unwrap();
    let mut registry = IconRegistry::default();
    let package = bundled_packages()[0].clone();
    registry.install(package.clone(), true).unwrap();
    registry.select(Some(&package.id)).unwrap();
    settings.set("iconPlugins", json!(registry)).unwrap();
    let saved = store.save_settings(&settings, settings.revision).unwrap();
    assert!(store.save_settings(&settings, settings.revision).is_err());
    let profile =
        WorkbenchProfile::capture("icons".into(), "Icons".into(), &saved, vec![]).unwrap();
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile).unwrap();
    profiles.activate(Some("icons")).unwrap();
    let applied = profiles.apply(&Settings::default()).unwrap();
    assert_eq!(applied.missing_plugins, vec![package.id]);
    assert_eq!(IconRegistry::from_settings(&applied.settings).active, None);
    assert!(
        IconRegistry::from_settings(&applied.settings)
            .packages
            .is_empty()
    );
    drop(store);
    let loaded = Store::open(&path).unwrap().load_settings().unwrap();
    assert_eq!(IconRegistry::from_settings(&loaded), registry);
    assert_eq!(
        IconRegistry::from_settings(&profiles.apply(&loaded).unwrap().settings),
        registry
    );
    profiles.activate(None).unwrap();
    assert_eq!(
        IconRegistry::from_settings(&profiles.apply(&loaded).unwrap().settings).active,
        None
    );
}

#[test]
fn official_batch_installs_and_disables_icons_without_implicitly_selecting_them() {
    let store = Store::open_memory().unwrap();
    let settings = store.load_settings().unwrap();
    let code = store.load_code_plugins().unwrap();
    let package = bundled_packages()[0].clone();
    let selected = [package.id.clone()].into_iter().collect();
    let catalog = OfficialPluginCatalog {
        icons: vec![package.clone()],
        ..Default::default()
    };
    let plan =
        OfficialPluginChange::review_catalog_selection(&code, &settings, &catalog, &selected)
            .unwrap();
    assert_eq!(
        plan.declarative_installs(),
        std::slice::from_ref(&package.id)
    );
    let (code, mut saved) = store.apply_official_plugin_change(&plan).unwrap();
    let mut registry = IconRegistry::from_settings(&saved);
    assert_eq!(registry.active, None);
    registry.select(Some(&package.id)).unwrap();
    saved.set("iconPlugins", json!(registry)).unwrap();
    let saved = store.save_settings(&saved, saved.revision).unwrap();
    let disable = OfficialPluginChange::review_selection(&code, &saved, false, &selected).unwrap();
    let (_, saved) = store.apply_official_plugin_change(&disable).unwrap();
    let registry = IconRegistry::from_settings(&saved);
    assert_eq!(registry.active, None);
    assert!(!registry.packages[0].enabled);
    assert!(store.apply_official_plugin_change(&disable).is_err());
    let mut local = registry;
    local.packages[0].bundled = false;
    let mut settings = saved;
    settings.set("iconPlugins", json!(local)).unwrap();
    assert!(
        OfficialPluginChange::review_catalog_selection(&code, &settings, &catalog, &selected)
            .is_err()
    );
}
