use aether_core::{
    Settings, Store,
    plugins::{
        MAX_PACKAGE_BYTES, PluginPackage, PluginRegistry,
        sidebar::{DirectoryTarget, ItemIdentity, Section, SidebarLayout},
    },
};
use serde_json::json;

#[test]
fn sidebar_plugin_configuration_uses_the_existing_settings_contract() {
    let registry = json!({
        "packages": [{
            "schemaVersion": 1,
            "id": "example.sidebar",
            "name": "My sidebar",
            "version": "1.0.0",
            "contributes": {"sidebar": {
                "sectionOrder": ["devices", "favorites"],
                "hiddenItems": ["applications"],
                "items": [{"id": "inbox", "label": "Inbox", "section": "favorites",
                    "target": {"kind": "home-relative", "path": "Downloads"}}]
            }}
        }],
        "active": "example.sidebar",
        "configurations": {}
    });
    let mut settings = Settings::default();
    settings.set("plugins", registry.clone()).unwrap();
    settings.validate().unwrap();
    let restored: Settings =
        serde_json::from_value(serde_json::to_value(&settings).unwrap()).unwrap();
    assert_eq!(restored.values["plugins"], registry);
    let store = Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    assert_eq!(store.load_settings().unwrap().values["plugins"], registry);
}

fn package() -> PluginPackage {
    PluginPackage::parse(include_bytes!(
        "../../../plugins/sidebar-customizer/aether-plugin.json"
    ))
    .unwrap()
}

#[test]
fn installation_source_is_host_metadata_and_survives_settings_reload() {
    let mut registry = PluginRegistry::default();
    let official = package();
    registry.install_bundled(official.clone()).unwrap();
    assert!(registry.is_bundled(&official.id));
    let mut imported = official.clone();
    imported.id = "aether.user-created".into();
    registry.install(imported.clone()).unwrap();
    assert!(!registry.is_bundled(&imported.id));
    let mut settings = Settings::default();
    settings
        .set("plugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    assert_eq!(PluginRegistry::from_settings(&settings), registry);
    let source_before_error = registry.clone();
    let mut invalid = official.clone();
    invalid.schema_version = 99;
    assert!(registry.install(invalid).is_err());
    assert_eq!(registry, source_before_error);
    registry.install(official.clone()).unwrap();
    assert!(
        !registry.is_bundled(&official.id),
        "local import must not inherit bundled provenance"
    );
    registry.install_bundled(official.clone()).unwrap();
    let exported = registry.export(&official.id).unwrap();
    let mut other = PluginRegistry::default();
    other
        .install(PluginPackage::parse(&exported).unwrap())
        .unwrap();
    assert!(
        !other.is_bundled(&official.id),
        "package payload must not grant official provenance"
    );
    registry.uninstall(&official.id);
    assert!(!registry.is_bundled(&official.id));
    registry.validate().unwrap();
}

#[test]
fn package_install_activation_update_uninstall_and_reinstall_preserve_user_configuration() {
    let mut registry = PluginRegistry::default();
    let mut plugin = package();
    plugin.id = "thirdparty.my-layout".into();
    let id = plugin.id.clone();
    registry.install(plugin.clone()).unwrap();
    assert_eq!(registry.active_layout(), Some(&plugin.contributes.sidebar));
    registry.activate(Some(&id)).unwrap();
    assert_eq!(registry.active_layout(), Some(&plugin.contributes.sidebar));
    let mut customized = plugin.contributes.sidebar.clone();
    customized.hidden_items.push("downloads".into());
    registry.configure(&id, customized.clone()).unwrap();
    let exported = PluginPackage::parse(&registry.export(&id).unwrap()).unwrap();
    assert_eq!(exported.contributes.sidebar, customized);
    plugin.version = "0.2.0".into();
    plugin
        .contributes
        .sidebar
        .hidden_items
        .push("desktop".into());
    registry.install(plugin.clone()).unwrap();
    assert_eq!(registry.active_layout(), Some(&customized));
    registry.activate(None).unwrap();
    assert!(registry.active_layout().is_none());
    registry.uninstall(&id);
    assert!(registry.packages.is_empty());
    assert_eq!(registry.configurations[&id], customized);
    registry.install(plugin.clone()).unwrap();
    registry.activate(Some(&id)).unwrap();
    assert_eq!(registry.active_layout(), Some(&customized));
    registry.reset(&id);
    assert_eq!(registry.active_layout(), Some(&plugin.contributes.sidebar));
    registry.uninstall(&id);
    assert!(registry.active.is_none());
}

#[test]
fn invalid_package_and_registry_changes_are_atomic() {
    let mut registry = PluginRegistry::default();
    registry.install(package()).unwrap();
    registry.activate(Some(&package().id)).unwrap();
    let before = registry.clone();
    let mut bad = package();
    bad.schema_version = 2;
    assert!(registry.install(bad).is_err());
    assert!(registry.activate(Some("missing")).is_err());
    assert!(
        registry
            .configure("missing", SidebarLayout::default())
            .is_err()
    );
    assert!(registry.export("missing").is_err());
    assert_eq!(registry, before);
    let mut settings = Settings::default();
    settings
        .set("plugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    let old = settings.values.clone();
    let mut duplicate = registry;
    duplicate.packages.push(package());
    assert!(
        settings
            .set("plugins", serde_json::to_value(duplicate).unwrap())
            .is_err()
    );
    assert_eq!(settings.values, old);
}

#[test]
fn unsupported_fields_versions_invalid_targets_and_excessive_packages_are_rejected() {
    for (key, value) in [
        ("schemaVersion", json!(2)),
        ("version", json!("latest")),
        ("script", json!("anything")),
        ("id", json!("../escape")),
    ] {
        let mut source = serde_json::to_value(package()).unwrap();
        source[key] = value;
        assert!(
            PluginPackage::parse(&serde_json::to_vec(&source).unwrap()).is_err(),
            "{key}"
        );
    }
    assert!(PluginPackage::parse(&vec![b' '; MAX_PACKAGE_BYTES + 1]).is_err());
    for path in [
        "../outside",
        "/absolute",
        "C:\\Users",
        "a/../../b",
        "a\\..\\b",
        "a\0b",
    ] {
        let target = DirectoryTarget::HomeRelative { path: path.into() };
        assert!(
            target.resolve(std::path::Path::new("/home")).is_none(),
            "{path}"
        );
    }
    for path in [
        "relative",
        "https://example.com",
        "file://example.com/private",
    ] {
        assert!(
            DirectoryTarget::Directory { path: path.into() }
                .resolve(std::path::Path::new("/home"))
                .is_none()
        );
    }
    let mut registry = PluginRegistry::default();
    for index in 0..16 {
        let mut p = package();
        p.id = format!("test.plugin-{index}");
        registry.install(p).unwrap();
    }
    let before = registry.clone();
    assert!(registry.install(package()).is_err());
    assert_eq!(registry, before);
}

#[test]
fn layout_orders_sections_and_keeps_children_with_their_visible_parent() {
    let mut layout = SidebarLayout {
        section_order: vec![Section::Devices, Section::Favorites],
        ..Default::default()
    };
    assert_eq!(
        layout.ordered_sections(),
        [
            Section::Devices,
            Section::Favorites,
            Section::Types,
            Section::Locations,
            Section::Tags,
            Section::Remote
        ]
    );
    let items = [
        ItemIdentity {
            id: "family-media",
            parent: None,
        },
        ItemIdentity {
            id: "kind-video",
            parent: Some("family-media"),
        },
        ItemIdentity {
            id: "kind-images",
            parent: Some("family-media"),
        },
        ItemIdentity {
            id: "family-documents",
            parent: None,
        },
        ItemIdentity {
            id: "kind-pdf",
            parent: Some("family-documents"),
        },
        ItemIdentity {
            id: "custom:inbox",
            parent: None,
        },
    ];
    layout.item_order.insert(
        Section::Types,
        ["kind-images", "family-documents", "family-media"]
            .map(str::to_owned)
            .to_vec(),
    );
    assert_eq!(
        layout.ordered_items(Section::Types, &items, false),
        [
            "family-documents",
            "kind-pdf",
            "family-media",
            "kind-images",
            "kind-video",
            "custom:inbox"
        ]
    );
    layout
        .hidden_items
        .extend(["family-media".into(), "temporarily-missing".into()]);
    assert_eq!(
        layout.ordered_items(Section::Types, &items, false),
        ["family-documents", "kind-pdf", "custom:inbox"]
    );
    assert_eq!(layout.ordered_items(Section::Types, &items, true).len(), 6);
    layout.validate().unwrap();
    layout.hidden_items.push("family-media".into());
    assert!(layout.validate().is_err());
}

#[test]
fn old_settings_default_to_no_plugin_and_directory_targets_round_trip() {
    let mut settings = Settings::default();
    settings.values.remove("plugins");
    settings.validate().unwrap();
    assert_eq!(
        PluginRegistry::from_settings(&settings),
        PluginRegistry::default()
    );
    let dir = tempfile::tempdir().unwrap();
    let value = Settings::local_path_value(dir.path()).unwrap();
    let target = DirectoryTarget::Directory {
        path: value.as_str().unwrap().into(),
    };
    assert_eq!(target.resolve(dir.path()), Some(dir.path().to_owned()));
    assert_eq!(
        DirectoryTarget::HomeRelative {
            path: "Downloads".into()
        }
        .resolve(dir.path()),
        Some(dir.path().join("Downloads"))
    );
    assert_eq!(
        DirectoryTarget::HomeRelative { path: "".into() }.resolve(dir.path()),
        Some(dir.path().to_owned())
    );
}
