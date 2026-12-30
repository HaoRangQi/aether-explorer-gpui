use aether_core::{
    Settings,
    skin_plugins::{SkinPackage, SkinRegistry, default_package},
};
use serde_json::{Value, json};

const TIDE: &[u8] = include_bytes!("../../../examples/skins/tide.json");

#[test]
fn third_party_composition_roundtrips_without_taking_over_on_install() {
    let mut skins = SkinRegistry::default();
    skins.install(TIDE).unwrap();
    assert_eq!(skins.current(), default_package());
    skins.select("studio.tide").unwrap();
    let mut settings = Settings::default();
    settings.set("skinPlugins", json!(skins)).unwrap();
    assert_eq!(SkinRegistry::from_settings(&settings), skins);
    let original: Value = serde_json::from_slice(TIDE).unwrap();
    let layout = &original["contributes"]["skin"]["layout"];
    assert_eq!(
        &json!(skins.current().contributes.skin.layout)["composition"],
        &layout["composition"]
    );
}

#[test]
fn bad_region_updates_do_not_replace_the_current_skin() {
    let mut skins = SkinRegistry::default();
    skins.install(TIDE).unwrap();
    skins.select("studio.tide").unwrap();
    let original = skins.clone();
    for (ptr, bad) in [
        ("/regions/0", json!({"status":"top"})),
        ("/regions/1", json!({"toolbar":"left"})),
        ("/regions/2", json!({"sidebar":"bottom"})),
        ("/regions/3", json!({"preview":"top"})),
        ("/regions/4", json!({"status":"right"})),
        ("/regions/4", json!({"status":"bottom","tabs":"top"})),
        ("/regions/2", json!({"script":"left"})),
        ("/compact/below", json!(300)),
        ("/compact/regions/0", json!({"preview":"left"})),
        ("/compact/regions", json!([])),
    ] {
        let mut doc: Value = serde_json::from_slice(TIDE).unwrap();
        *doc["contributes"]["skin"]["layout"]["composition"]
            .pointer_mut(ptr)
            .unwrap() = bad;
        assert!(
            skins.install(&serde_json::to_vec(&doc).unwrap()).is_err(),
            "{ptr}"
        );
        assert_eq!(skins, original);
    }
}

#[test]
fn legacy_layout_has_no_synthetic_composition() {
    assert!(
        json!(default_package().contributes.skin.layout)
            .get("composition")
            .is_none()
    );
    for shell in ["classic", "panorama", "transfer", "workset", "sidebar"] {
        let mut doc: Value = serde_json::from_slice(TIDE).unwrap();
        doc["contributes"]["skin"]["layout"]["shell"] = shell.into();
        assert!(
            SkinPackage::parse(&serde_json::to_vec(&doc).unwrap()).is_ok(),
            "{shell}"
        );
    }
}
