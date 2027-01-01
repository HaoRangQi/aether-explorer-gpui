use aether_core::{
    Settings, Store,
    plugins::{OfficialPluginChange, PluginKey, PluginKind},
    skin_plugins::{SkinPackage, SkinRegistry, default_package},
};
use serde_json::{Value, json};

#[test]
fn mulan_package_uses_its_full_display_name() {
    let skin = SkinPackage::parse(include_bytes!("../../../plugins/skins/mulan.json")).unwrap();
    assert_eq!(skin.name, "暮岚");
    assert_eq!(skin.id, "new.mulan");
}

#[test]
fn structural_packages_are_independent_installable_and_reversible() {
    use aether_core::skin_plugins::Shell;
    let mut registry = SkinRegistry::default();
    for (bytes, name, shell) in [
        (
            include_bytes!("../../../plugins/skins/qingyu.json").as_slice(),
            "晴屿",
            Shell::Panorama,
        ),
        (
            include_bytes!("../../../plugins/skins/yehang.json").as_slice(),
            "夜航",
            Shell::Transfer,
        ),
        (
            include_bytes!("../../../plugins/skins/zhuxu.json").as_slice(),
            "竹序",
            Shell::Workset,
        ),
    ] {
        registry.install(bytes).unwrap();
        assert_eq!(registry.current(), default_package());
        let package = SkinPackage::parse(bytes).unwrap();
        assert_eq!(package.name, name);
        let skin = &package.contributes.skin;
        assert_eq!(skin.layout.shell, shell);
        assert!(skin.banner.is_some() && skin.light.is_some() && skin.dark.is_some());
        registry.select(&package.id).unwrap();
        let mut settings = Settings::default();
        settings.set("skinPlugins", json!(registry)).unwrap();
        registry = SkinRegistry::from_settings(&settings);
        assert_eq!(registry.current(), &package);
        registry.change(&package.id, Some(false)).unwrap();
        assert_eq!(registry.current(), default_package());
    }
    assert_eq!(registry.packages.len(), 3);
}

#[test]
fn workset_side_is_optional_and_preserves_the_installed_version_on_invalid_update() {
    let bytes = include_bytes!("../../../plugins/skins/zhuxu.json");
    let mut package: Value = serde_json::from_slice(bytes).unwrap();
    let mut registry = SkinRegistry::default();
    registry.install(bytes).unwrap();
    registry.select("new.zhuxu").unwrap();
    let layout = registry.current().contributes.skin.layout;
    assert_eq!(layout.workset_columns(0, 1), [0, 1]);
    assert!(json!(layout).get("mainSide").is_none());
    package["version"] = json!("1.1.0");
    package["contributes"]["skin"]["layout"]["mainSide"] = json!("right");
    registry
        .install(&serde_json::to_vec(&package).unwrap())
        .unwrap();
    assert_eq!(
        registry
            .current()
            .contributes
            .skin
            .layout
            .workset_columns(0, 1),
        [1, 0]
    );
    let saved = registry.clone();
    for (field, value) in [
        ("mainSide", "top"),
        ("shell", "transfer"),
        ("shell", "classic"),
    ] {
        let mut wrong = package.clone();
        wrong["contributes"]["skin"]["layout"][field] = json!(value);
        assert!(
            registry
                .install(&serde_json::to_vec(&wrong).unwrap())
                .is_err()
        );
        assert_eq!(registry, saved);
    }
    package["schemaVersion"] = json!(2);
    assert!(
        registry
            .install(&serde_json::to_vec(&package).unwrap())
            .is_err()
    );
    assert_eq!(registry, saved);
    registry.change("new.zhuxu", Some(false)).unwrap();
    package["schemaVersion"] = json!(1);
    package["contributes"]["skin"]["layout"]["mainSide"] = json!("left");
    registry
        .install(&serde_json::to_vec(&package).unwrap())
        .unwrap();
    assert_eq!(registry.current(), default_package());
    assert!(!registry.packages[0].enabled);
    registry.change("new.zhuxu", Some(true)).unwrap();
    registry.select("new.zhuxu").unwrap();
    assert_eq!(
        registry
            .current()
            .contributes
            .skin
            .layout
            .workset_columns(0, 1),
        [0, 1]
    );
    registry.change("new.zhuxu", None).unwrap();
    assert_eq!(registry.current(), default_package());
}

fn package() -> Value {
    let mut value: Value =
        serde_json::from_slice(include_bytes!("../../../plugins/skins/mulan.json")).unwrap();
    let surface = json!({
        "background": "#E8DFF5",
        "ink": "#442866",
        "muted": "#695378"
    });
    value["contributes"]["skin"]["light"]["navigation"] = surface.clone();
    value["contributes"]["skin"]["light"]["inspector"] = surface;
    value["contributes"]["skin"]["geometry"]["previewInset"] = json!(12);
    value
}

#[test]
fn surface_roles_survive_install_and_settings_round_trip() {
    let value = package();
    let mut registry = SkinRegistry::default();
    registry
        .install(&serde_json::to_vec(&value).unwrap())
        .unwrap();
    registry.select("new.mulan").unwrap();
    let mut settings = Settings::default();
    settings
        .set("skinPlugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    let current = SkinRegistry::from_settings(&settings);
    let actual = serde_json::to_value(current.current()).unwrap();
    for path in [
        "/contributes/skin/light/navigation",
        "/contributes/skin/light/inspector",
        "/contributes/skin/geometry/previewInset",
    ] {
        assert_eq!(actual.pointer(path), value.pointer(path));
    }
}

#[test]
fn invalid_surface_updates_leave_active_skin_unchanged() {
    let original = package();
    let mut registry = SkinRegistry::default();
    registry
        .install(&serde_json::to_vec(&original).unwrap())
        .unwrap();
    registry.select("new.mulan").unwrap();
    let saved = registry.clone();
    for (path, value) in [
        ("/light/navigation/ink", json!("#E8DFF5")),
        ("/light/navigation/muted", json!("#D5C9E0")),
        (
            "/light/inspector/background",
            json!("url(https://example.com)"),
        ),
        ("/light/inspector/muted", json!("#E8DFF5")),
        ("/geometry/previewInset", json!(17)),
    ] {
        let mut changed = original.clone();
        *changed["contributes"]["skin"].pointer_mut(path).unwrap() = value;
        assert!(
            registry
                .install(&serde_json::to_vec(&changed).unwrap())
                .is_err(),
            "{path}"
        );
        assert_eq!(registry, saved, "{path}");
    }
}

#[test]
fn original_skin_packages_remain_valid_without_surface_roles() {
    assert_eq!(
        SkinPackage::parse(include_bytes!("../../../plugins/skins/default.json")).unwrap(),
        *default_package()
    );
    SkinPackage::parse(include_bytes!("fixtures/legacy-skin-v1.json")).unwrap();
}

#[test]
fn documented_standalone_example_is_a_valid_package() {
    let guide = include_str!("../../../docs/plugins/skin-plugins.md");
    let package = guide
        .split("```json\n")
        .skip(1)
        .filter_map(|block| SkinPackage::parse(block.split("```").next()?.as_bytes()).ok())
        .find(|package| package.id == "new.my-skin")
        .expect("the guide must contain a valid standalone new.my-skin package");
    assert_eq!(package.id, "new.my-skin");
}

#[test]
fn typed_bulk_disable_falls_back_without_changing_original_preferences() {
    let store = Store::open_memory().unwrap();
    let mut settings = store.load_settings().unwrap();
    let mut registry = SkinRegistry::default();
    registry
        .install(&serde_json::to_vec(&package()).unwrap())
        .unwrap();
    registry.packages[0].vertical = Some(true);
    registry.select("new.mulan").unwrap();
    settings
        .set("skinPlugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    settings.set("verticalTabs", false.into()).unwrap();
    let settings = store.save_settings(&settings, settings.revision).unwrap();
    let code = store.load_code_plugins().unwrap();
    let keys = std::collections::BTreeSet::from([PluginKey::declarative(
        PluginKind::Skin,
        false,
        "new.mulan",
    )]);
    let plan = OfficialPluginChange::review_keys(&code, &settings, false, &keys).unwrap();
    let (code, saved) = store.apply_official_plugin_change(&plan).unwrap();
    let disabled = SkinRegistry::from_settings(&saved);
    assert_eq!(disabled.current(), default_package());
    assert!(!disabled.packages[0].enabled);
    assert_eq!(disabled.packages[0].vertical, Some(true));
    assert!(!saved.bool("verticalTabs"));
    let enable = OfficialPluginChange::review_keys(&code, &saved, true, &keys).unwrap();
    let (_, saved) = store.apply_official_plugin_change(&enable).unwrap();
    let enabled = SkinRegistry::from_settings(&saved);
    assert!(enabled.packages[0].enabled);
    assert_eq!(enabled.current(), default_package());
}

#[test]
fn old_packages_default_to_classic_shell_and_explicit_shells_round_trip() {
    // 使用真正没有画布与按布局样式的旧包，不把当前暮岚降格成旧布局。
    let mut value: Value =
        serde_json::from_slice(include_bytes!("fixtures/legacy-skin-v1.json")).unwrap();
    value["contributes"]["skin"]["layout"]
        .as_object_mut()
        .unwrap()
        .remove("shell");
    let parsed = SkinPackage::parse(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(
        serde_json::to_value(parsed).unwrap()["contributes"]["skin"]["layout"]["shell"],
        "classic"
    );
    value["contributes"]["skin"]["layout"]["shell"] = json!("sidebar");
    let mut registry = SkinRegistry::default();
    registry
        .install(&serde_json::to_vec(&value).unwrap())
        .unwrap();
    registry.select("new.simple").unwrap();
    let saved = registry.clone();
    value["contributes"]["skin"]["layout"]["shell"] = json!("unknown");
    assert!(
        registry
            .install(&serde_json::to_vec(&value).unwrap())
            .is_err()
    );
    assert_eq!(registry, saved);
}

#[test]
fn theme_override_survives_reload_and_updates_until_switching_skins() {
    let mut registry = SkinRegistry::default();
    registry
        .install(&serde_json::to_vec(&package()).unwrap())
        .unwrap();
    registry.select("new.mulan").unwrap();
    let mut value = serde_json::to_value(&registry).unwrap();
    value["followTheme"] = json!(true);
    let mut settings = Settings::default();
    settings.set("skinPlugins", value).unwrap();
    let mut restored = SkinRegistry::from_settings(&settings);
    restored
        .install(&serde_json::to_vec(&package()).unwrap())
        .unwrap();
    restored.select("new.mulan").unwrap();
    assert!(restored.follow_theme);
    assert!(restored.select("missing.skin").is_err());
    assert!(restored.follow_theme);
    restored.change("new.mulan", Some(false)).unwrap();
    assert_eq!(restored.current(), default_package());
    assert_eq!(
        serde_json::to_value(&restored).unwrap()["followTheme"],
        true
    );
    restored.change("new.mulan", Some(true)).unwrap();
    restored.select("new.mulan").unwrap();
    assert!(!restored.follow_theme);
    restored.follow_theme = true;
    restored
        .install(include_bytes!("../../../plugins/skins/yehang.json"))
        .unwrap();
    assert!(restored.follow_theme);
    restored.select("new.yehang").unwrap();
    assert!(!restored.follow_theme);
    settings.set("skinPlugins", json!(restored)).unwrap();
    assert_eq!(SkinRegistry::from_settings(&settings), restored);
}
