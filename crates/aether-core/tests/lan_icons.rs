use aether_core::{
    Store,
    icon_plugins::{BadgePosition, ICON_ROLES, IconPackage, IconRegistry, original_package},
};
use serde_json::json;

fn package() -> IconPackage {
    IconPackage::parse(include_bytes!("../../../plugins/icons/lan-color.json")).unwrap()
}

#[test]
fn lan_package_covers_all_roles_with_dynamic_centered_extensions() {
    let package = package();
    assert_eq!(package.name, "岚彩");
    assert_eq!(package.contributes.file_icons.icons.len(), ICON_ROLES.len());
    for role in ICON_ROLES {
        let icon = &package.contributes.file_icons.icons[*role];
        assert_eq!(icon.extension_badge, *role != "folder");
        assert_eq!(
            icon.badge_position,
            if *role == "folder" {
                BadgePosition::Bottom
            } else {
                BadgePosition::Center
            }
        );
    }
    for (role, color) in [
        ("folder", "#b994ff"),
        ("installer", "#63758d"),
        ("pdf", "#cf4b44"),
        ("text", "#425975"),
        ("spreadsheet", "#238863"),
        ("archive", "#bc8136"),
        ("document", "#3779bf"),
        ("json", "#be832c"),
        ("video", "#8a66c4"),
    ] {
        assert!(package.svg_for(role, None).contains(color), "{role}");
    }
    assert!(
        package
            .svg_for("folder", Some(0xff5f56))
            .contains("#ff857f")
    );
    assert_eq!(
        package.svg_for("pdf", Some(0xff5f56)),
        package.svg_for("pdf", None)
    );
}

#[test]
fn lan_install_settings_round_trip_disable_and_uninstall_leave_skin_and_theme_untouched() {
    let store = Store::open_memory().unwrap();
    let mut settings = store.load_settings().unwrap();
    let unrelated = settings.values.clone();
    let package = package();
    let id = &package.id;
    let mut registry = IconRegistry::default();
    registry.install(package.clone(), false).unwrap();
    assert_eq!(registry.active, None);
    registry.select(Some(id)).unwrap();
    settings.set("iconPlugins", json!(registry)).unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    let loaded = store.load_settings().unwrap();
    for (key, value) in unrelated {
        assert_eq!(loaded.values[&key], value);
    }
    let mut restored = IconRegistry::from_settings(&loaded);
    assert_eq!(restored.active_package(), &package);
    restored.set_enabled(id, false).unwrap();
    assert_eq!(restored.active_package(), original_package());
    restored.set_enabled(id, true).unwrap();
    assert_eq!(restored.active, None);
    restored.select(Some(id)).unwrap();
    restored.uninstall(id).unwrap();
    assert_eq!(restored, IconRegistry::default());
}
