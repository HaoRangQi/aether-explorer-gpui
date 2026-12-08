use aether_core::{
    Settings, Store,
    menu_plugins::{MenuRegistry, bundled_package},
};
use serde_json::json;

#[test]
fn installing_and_enabling_a_menu_provider_keeps_material_as_the_default() {
    let mut settings = Settings::default();
    assert!(!settings.bool("useSystemContextMenu"));
    let mut menus = MenuRegistry::default();
    menus.install(bundled_package(), true).unwrap();
    settings.set("menuPlugins", json!(menus)).unwrap();
    assert!(
        !settings.bool("useSystemContextMenu"),
        "installing a provider must not select its menu style"
    );
    assert!(MenuRegistry::from_settings(&settings).uses_system_menu());
}

#[test]
fn choosing_material_preserves_the_installed_enabled_provider_and_survives_reload() {
    let store = Store::open_memory().unwrap();
    let mut settings = store.load_settings().unwrap();
    settings.set("useSystemContextMenu", true.into()).unwrap();
    let provider = settings.values["menuPlugins"].clone();
    settings.set("useSystemContextMenu", false.into()).unwrap();
    assert_eq!(settings.values["menuPlugins"], provider);
    let saved = store.save_settings(&settings, settings.revision).unwrap();
    let loaded = store.load_settings().unwrap();
    assert_eq!(loaded.values, saved.values);
    assert_eq!(loaded.revision, saved.revision);
    assert!(!loaded.bool("useSystemContextMenu"));
}

#[test]
fn removing_or_disabling_the_selected_provider_returns_to_material() {
    for uninstall in [false, true] {
        let mut settings = Settings::default();
        settings.set("useSystemContextMenu", true.into()).unwrap();
        let mut menus = MenuRegistry::from_settings(&settings);
        let id = bundled_package().id;
        if uninstall {
            menus.uninstall(&id).unwrap();
        } else {
            menus.set_enabled(&id, false).unwrap();
        }
        settings.set("menuPlugins", json!(menus)).unwrap();
        assert!(!settings.bool("useSystemContextMenu"));
        settings.validate().unwrap();
    }
}
