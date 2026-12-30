use aether_skin::{SkinPackage, SkinRegistry};
use serde_json::{Value, json};

fn repeat(source: &str) -> Value {
    json!({"type":"repeat","source":source,"template":{"type":"row","gap":8,"children":[
        {"type":"field","bind":"title"}, {"type":"field","bind":"icon","size":18}
    ]}})
}
fn package(node: Value) -> Vec<u8> {
    let mut doc: Value =
        serde_json::from_slice(include_bytes!("../../../examples/skins/inkstone.json")).unwrap();
    doc["id"] = json!("test.collections");
    doc["contributes"]["skin"]["ui"]["compact"] = Value::Null;
    doc["contributes"]["skin"]["ui"]["wide"]["body"]["children"][1] = node;
    // 集合替代侧栏时不保留指向旧侧栏槽位的按钮。
    doc["contributes"]["skin"]["ui"]["wide"]["header"]["children"][0] =
        json!({"type":"button","action":"newTab"});
    serde_json::to_vec(&doc).unwrap()
}

#[test]
fn real_navigation_sources_roundtrip_through_installation() {
    for source in ["favorites", "devices", "tags"] {
        let bytes = package(repeat(source));
        let parsed = SkinPackage::parse(&bytes).unwrap();
        assert_eq!(
            SkinPackage::parse(&serde_json::to_vec(&parsed).unwrap()).unwrap(),
            parsed
        );
        let mut registry = SkinRegistry::default();
        registry.install(&bytes).unwrap();
        registry.select("test.collections").unwrap();
        assert_eq!(registry.current(), &parsed);
    }
}

#[test]
fn collections_reject_unsafe_or_ambiguous_layouts_atomically() {
    let bytes = package(repeat("favorites"));
    let mut registry = SkinRegistry::default();
    registry.install(&bytes).unwrap();
    registry.select("test.collections").unwrap();
    let original = registry.clone();
    for bad in [
        json!({"type":"repeat","source":"files","template":{"type":"field","bind":"title"}}),
        json!({"type":"row","children":[repeat("tags"), repeat("tags")]}),
        json!({"type":"row","children":[repeat("tags"), {"type":"slot","name":"sidebar"}]}),
        json!({"type":"column","children":[repeat("devices")]}),
        json!({"type":"row","when":"selection","children":[repeat("favorites")]}),
    ] {
        assert!(registry.install(&package(bad)).is_err());
        assert_eq!(registry, original);
    }
    for (key, value) in [
        ("source", json!("../../files")),
        ("width", json!(119)),
        ("width", json!(361)),
        ("gap", json!(17)),
        ("onClick", json!("runScript")),
        ("limit", json!(1)),
    ] {
        let mut node = repeat("tags");
        node[key] = value;
        assert!(registry.install(&package(node)).is_err(), "{key}");
        assert_eq!(registry, original);
    }
    for template in [
        json!({"type":"field","bind":"title","when":"selected"}),
        json!({"type":"field","bind":"title","when":"focused"}),
        json!({"type":"row","children":[{"type":"field","bind":"title"},{"type":"field","bind":"close"}]}),
        json!({"type":"row","children":[{"type":"field","bind":"title"},{"type":"field","bind":"name"}]}),
        json!({"type":"repeat","source":"devices","template":{"type":"field","bind":"title"}}),
    ] {
        let mut node = repeat("tags");
        node["template"] = template;
        assert!(registry.install(&package(node)).is_err());
        assert_eq!(registry, original);
    }
}

#[test]
fn horizontal_collections_and_conditional_secondary_fields_are_valid() {
    let mut node = repeat("devices");
    node["axis"] = json!("row");
    node["width"] = json!(120);
    node["gap"] = json!(16);
    node["template"]["children"][1]["when"] = json!("unselected");
    let bytes = package(json!({"type":"column","children":[node]}));
    assert!(SkinPackage::parse(&bytes).is_ok());
}

#[test]
fn item_budgets_and_inactive_breakpoints_are_validated() {
    let mut doc: Value = serde_json::from_slice(&package(repeat("favorites"))).unwrap();
    let root = doc["contributes"]["skin"]["ui"]["wide"].clone();
    doc["contributes"]["skin"]["ui"]["compact"] = json!({"below":900,"layout":root});
    let bytes = serde_json::to_vec(&doc).unwrap();
    assert!(SkinPackage::parse(&bytes).is_ok());
    doc["contributes"]["skin"]["ui"]["compact"]["layout"]["body"]["children"][1]["width"] =
        json!(900);
    assert!(SkinPackage::parse(&serde_json::to_vec(&doc).unwrap()).is_err());
    for bind in ["title", "icon"] {
        let mut node = repeat("tags");
        node["template"]["children"][if bind == "title" { 0 } else { 1 }]["size"] =
            json!(if bind == "title" { 21 } else { 25 });
        assert!(SkinPackage::parse(&package(node)).is_err());
    }
    let mut deep = json!({"type":"field","bind":"title"});
    for _ in 0..6 {
        deep = json!({"type":"row","children":[deep]});
    }
    let mut node = repeat("tags");
    node["template"] = deep;
    assert!(SkinPackage::parse(&package(node)).is_err());
    let labels = vec![json!({"type":"label","text":"x"}); 8];
    let mut node = repeat("tags");
    node["template"] = json!({"type":"column","children":[
        {"type":"field","bind":"title"},
        {"type":"row","children":labels},
        {"type":"row","children":labels},
        {"type":"row","children":labels},
        {"type":"row","children":labels}
    ]});
    assert!(SkinPackage::parse(&package(node)).is_err());

    // 两个模板各自合法，合并后仍须受整棵 UI 的节点预算约束。
    let mut full = repeat("favorites");
    full["template"] = json!({"type":"column","children":[
        {"type":"field","bind":"title"},
        {"type":"row","children":labels},
        {"type":"row","children":labels},
        {"type":"row","children":labels},
        {"type":"row","children":labels[..2]}
    ]});
    let mut doc: Value = serde_json::from_slice(&package(repeat("tags"))).unwrap();
    doc["contributes"]["skin"]["ui"]["wide"] = json!({
        "header":{"children":[{"type":"slot","name":"tabs"}]},
        "body":{"type":"row","children":[full, repeat("devices"),
            {"type":"column","children":[
                {"type":"slot","name":"address"},
                {"type":"slot","name":"search"},
                {"type":"slot","name":"files"}
            ]}
        ]}
    });
    assert!(SkinPackage::parse(&serde_json::to_vec(&doc).unwrap()).is_ok());
    full["source"] = json!("devices");
    doc["contributes"]["skin"]["ui"]["wide"]["body"]["children"][1] = full;
    let error = SkinPackage::parse(&serde_json::to_vec(&doc).unwrap()).unwrap_err();
    assert!(error.detail.contains("64 nodes"), "{error}");
}

#[test]
fn collection_sample_is_an_independent_installable_package() {
    let bytes = include_bytes!("../../../examples/skins/collections.json");
    let mut registry = SkinRegistry::default();
    registry.install(bytes).unwrap();
    registry.select("studio.collections").unwrap();
    assert!(registry.current().contributes.skin.ui.is_some());
    let guide = include_str!("../../../docs/plugins/skin-plugins.md");
    let value = guide
        .split("### 遍历真实导航集合")
        .nth(1)
        .unwrap()
        .split("```json")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let node: Value = serde_json::from_str(value).unwrap();
    assert!(SkinPackage::parse(&package(node)).is_ok());
}
