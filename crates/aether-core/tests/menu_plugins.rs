use aether_core::Settings;
use serde_json::json;

fn package() -> serde_json::Value {
    json!({"schemaVersion":1,"id":"official.system-context-menu","name":"系统右键菜单",
        "version":"0.1.0","description":"使用系统原生右键菜单",
        "contributes":{"contextMenu":{"source":"system"}}})
}

#[test]
fn installed_menu_controls_legacy_projection_and_rejects_invalid_updates_atomically() {
    let mut settings = Settings::default();
    let mut registry = json!({"packages":[{"package":package(),"enabled":true,"bundled":true}]});
    settings.set("menuPlugins", registry.clone()).unwrap();
    assert!(!settings.bool("useSystemContextMenu"));
    settings.set("useSystemContextMenu", true.into()).unwrap();
    assert!(settings.bool("useSystemContextMenu"));
    registry["packages"][0]["enabled"] = false.into();
    settings.set("menuPlugins", registry.clone()).unwrap();
    assert!(!settings.bool("useSystemContextMenu"));
    let before = settings.values.clone();
    registry["packages"][0]["package"]["contributes"]["contextMenu"]["source"] = "shell".into();
    assert!(settings.set("menuPlugins", registry).is_err());
    assert_eq!(settings.values, before);
}

#[test]
fn explicit_selection_keeps_the_provider_available_when_using_material() {
    let mut settings = Settings::default();
    settings.set("useSystemContextMenu", true.into()).unwrap();
    assert_eq!(
        settings.values["menuPlugins"]["packages"][0]["enabled"],
        true
    );
    settings.set("useSystemContextMenu", false.into()).unwrap();
    assert_eq!(
        settings.values["menuPlugins"]["packages"][0]["enabled"],
        true
    );
}

#[test]
fn imported_menu_cannot_claim_official_origin() {
    let (settings, warnings) = Settings::from_legacy(
        &json!({"useSystemContextMenu":true,"menuPlugins":{"packages":[
            {"package":package(),"enabled":true,"bundled":true}
        ]}}),
    )
    .unwrap();
    assert!(settings.bool("useSystemContextMenu"));
    assert_eq!(
        settings.values["menuPlugins"]["packages"][0]["bundled"],
        false
    );
    assert_eq!(warnings.len(), 1);
}

#[test]
fn menu_lifecycle_conflict_and_restart_preserve_the_single_provider() {
    use aether_core::{
        Store,
        menu_plugins::{MenuRegistry, bundled_package},
    };
    let mut registry = MenuRegistry::default();
    let official = bundled_package();
    registry.install(official.clone(), true).unwrap();
    let mut local = official.clone();
    local.id = "example.menu".into();
    let before = registry.clone();
    assert!(registry.install(local.clone(), false).is_err());
    assert_eq!(registry, before);
    registry.set_enabled(&official.id, false).unwrap();
    registry.install(local.clone(), false).unwrap();
    assert!(registry.set_enabled(&official.id, true).is_err());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("menus.sqlite3");
    let store = Store::open(&path).unwrap();
    let stale = store.load_settings().unwrap();
    let mut settings = stale.clone();
    settings.set("menuPlugins", json!(registry)).unwrap();
    settings.set("useSystemContextMenu", true.into()).unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    assert!(store.save_settings(&stale, stale.revision).is_err());
    drop(store);
    let loaded = Store::open(&path).unwrap().load_settings().unwrap();
    assert_eq!(MenuRegistry::from_settings(&loaded), registry);
    assert!(loaded.bool("useSystemContextMenu"));
    registry.uninstall(&local.id).unwrap();
    assert!(!registry.uses_system_menu());
    assert!(registry.uninstall("missing").is_err());
}

#[test]
fn old_true_setting_migrates_without_losing_behavior_and_bad_shapes_are_rejected() {
    use aether_core::menu_plugins::{MenuPackage, MenuRegistry};
    let mut old = Settings::default();
    old.values
        .insert("useSystemContextMenu".into(), true.into());
    old.validate().unwrap();
    assert!(MenuRegistry::from_settings(&old).uses_system_menu());
    let good = package();
    for (pointer, value) in [
        ("/contributes/contextMenu", json!(["system"])),
        ("/contributes", json!([{"source":"system"}])),
        ("/version", json!("1.invalid.0")),
        ("/schemaVersion", json!(2)),
    ] {
        let mut bad = good.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        assert!(MenuPackage::parse(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    assert!(MenuPackage::parse(&vec![b' '; 16 * 1024 + 1]).is_err());
    assert!(
        old.set("menuPlugins", json!({"packages":[[good,true,true]]}))
            .is_err()
    );
}
