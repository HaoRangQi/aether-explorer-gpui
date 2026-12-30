use aether_core::{
    Store,
    icon_plugins::IconRegistry,
    plugins::PluginSource,
    skin_plugins::{SkinRegistry, default_package},
};
use aether_plugin_protocol::collection::{Collection, Kind};
use aether_plugin_runtime::installation::PluginService;
use std::{
    io::{Cursor, Write},
    sync::Arc,
};

fn local() -> Collection {
    let skin = include_bytes!("../../../examples/skins/finder-classic.json").to_vec();
    let icons = include_bytes!("../../../plugins/icons/lan-color.json").to_vec();
    Collection {
        name: "Studio".into(),
        members: vec![(Kind::Skin, skin), (Kind::Icon, icons)],
    }
}
#[test]
fn local_collection_is_one_review_without_brand_or_appearance_takeover() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open_memory().unwrap());
    let service = PluginService::new(
        store.clone(),
        dir.path().into(),
        dir.path().join("no-helper"),
    );
    let bytes = local().encode().unwrap();
    let plan = service.review_collection(&bytes).unwrap();
    assert_eq!(plan.collection_name(), Some("Studio"));
    assert_eq!(plan.plan().impacts().len(), 2);
    assert!(
        plan.plan()
            .impacts()
            .iter()
            .all(|p| p.key.source == PluginSource::Local && p.before.is_none())
    );
    let mut settings = store.load_settings().unwrap();
    assert!(SkinRegistry::from_settings(&settings).packages.is_empty());
    settings.set("showHiddenFiles", true.into()).unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    assert!(service.apply_official_installations(&plan).is_err());
    assert!(
        IconRegistry::from_settings(&store.load_settings().unwrap())
            .packages
            .is_empty()
    );
    let plan = service.review_collection(&bytes).unwrap();
    let (registry, settings) = service.apply_official_installations(&plan).unwrap();
    assert!(registry.installed.is_empty() && settings.bool("showHiddenFiles"));
    let skins = SkinRegistry::from_settings(&settings);
    let icons = IconRegistry::from_settings(&settings);
    assert_eq!(skins.current(), default_package());
    assert!(icons.active.is_none());
    assert!(skins.packages[0].enabled && icons.packages[0].enabled && !icons.packages[0].bundled);
    assert!(service.review_collection(&bytes).is_err());
}
#[test]
fn invalid_member_or_failed_helper_installs_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open_memory().unwrap());
    let service = PluginService::new(
        store.clone(),
        dir.path().join("plugins"),
        dir.path().join("no-helper"),
    );
    let before = store.load_settings().unwrap();
    let mut set = local();
    set.members[1].1[0] = b'!';
    assert!(service.review_collection(&set.encode().unwrap()).is_err());
    let mut set = local();
    set.members[1] = set.members[0].clone();
    assert!(service.review_collection(&set.encode().unwrap()).is_err());
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(
        "aether-plugin.json",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    zip.write_all(include_bytes!(
        "../../../examples/plugin-selection-report/aether-plugin.json"
    ))
    .unwrap();
    zip.start_file("plugin.wasm", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"\0asm\x0d\0\x01\0").unwrap();
    let mut set = local();
    set.members
        .push((Kind::Code, zip.finish().unwrap().into_inner()));
    let plan = service.review_collection(&set.encode().unwrap()).unwrap();
    assert_eq!(plan.plan().impacts().len(), 3);
    assert!(service.apply_official_installations(&plan).is_err());
    assert!(store.load_code_plugins().unwrap().installed.is_empty());
    let saved = store.load_settings().unwrap();
    assert_eq!(saved.revision, before.revision);
    assert_eq!(saved.values, before.values);
}
