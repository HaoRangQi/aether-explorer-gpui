use aether_skin::{SkinPackage, SkinRegistry, default_package};
use serde_json::{Value, json};

fn package(templates: Value) -> Vec<u8> {
    let mut input = json!(default_package());
    input["id"] = json!("external.test");
    input["contributes"]["skin"]["templates"] = templates;
    serde_json::to_vec(&input).unwrap()
}

#[test]
fn templates_are_optional_and_share_the_default_install_path() {
    let mut registry = SkinRegistry::default();
    let default = json!(default_package());
    let templates = &default["contributes"]["skin"]["templates"];
    for name in ["tab", "listName", "grid"] {
        assert!(templates[name].is_object(), "{name}");
    }
    registry.install(&package(templates.clone())).unwrap();
    registry.select("external.test").unwrap();
    assert_eq!(
        registry.current().contributes,
        default_package().contributes
    );
    assert_eq!(
        SkinRegistry::from_value(&json!(registry)).unwrap(),
        registry
    );
    let legacy = SkinPackage::parse(include_bytes!("../../../plugins/skins/mulan.json")).unwrap();
    assert!(json!(legacy.contributes.skin).get("templates").is_none());
}

#[test]
fn invalid_template_update_never_displaces_active_skin() {
    let title = json!({"type":"field","bind":"title"});
    let name = json!({"type":"field","bind":"name"});
    let close = json!({"type":"field","bind":"close"});
    let mut registry = SkinRegistry::default();
    registry
        .install(&package(
            json!({"tab":{"type":"row","children":[title,close]}}),
        ))
        .unwrap();
    registry.select("external.test").unwrap();
    let before = registry.clone();
    let mut deep = name.clone();
    for _ in 0..7 {
        deep = json!({"type":"row","children":[deep]});
    }
    let wide = json!({"type":"column","children":vec![json!({"type":"row","children":vec![json!({"type":"spacer"});8]});4]});
    for bad in [
        json!({}),
        json!({"tab":{"type":"row","children":[name]}}),
        json!({"tab":{"type":"row","children":[title,title]}}),
        json!({"tab":{"type":"row","children":[title,close,close]}}),
        json!({"tab":{"type":"row","children":[title,{"type":"field","bind":"size"}]}}),
        json!({"tab":{"type":"row","children":[title],"when":"directory"}}),
        json!({"tab":{"type":"row","children":[title],"onClick":"shell"}}),
        json!({"tab":{"type":"row","gap":90,"children":[title]}}),
        json!({"listName":{"type":"column","children":[name,close]}}),
        json!({"listName":{"type":"row","children":[{"type":"field","bind":"name","when":"selected"}]}}),
        json!({"listName":{"type":"row","children":[name,{"type":"label","text":"bad\nlabel"}]}}),
        json!({"listName":{"type":"row","children":[name,{"type":"field","bind":"size","size":98}]}}),
        json!({"listName":deep}),
        json!({"grid":{"type":"column","children":[name,wide]}}),
        json!({"grid":{"type":"row","children":[name,{"type":"field","bind":"path"}]}}),
        json!({"grid":{"type":"row","children":[name,{"type":"field","bind":"icon"},{"type":"field","bind":"icon"}]}}),
    ] {
        assert!(registry.install(&package(bad.clone())).is_err(), "{bad}");
        assert_eq!(registry, before);
    }
}

#[test]
fn templates_bind_real_item_fields_with_bounded_layout_and_conditions() {
    let templates = json!({
        "tab": {"type":"row","gap":16,"padding":16,"radius":32,"tone":"panel","grow":true,"align":"center","justify":"between","children":[
            {"type":"field","bind":"title","size":10},
            {"type":"field","bind":"close","when":"selected"},
            {"type":"field","bind":"icon","when":"unselected","size":48},
            {"type":"field","bind":"group","when":"focused"}
        ]},
        "grid":{"type":"column","children":[
            {"type":"field","bind":"name"},
            {"type":"row","when":"directory","children":[
                {"type":"field","bind":"size"},
                {"type":"field","bind":"kind"},
                {"type":"field","bind":"modified"},
                {"type":"field","bind":"created"}
            ]},
            {"type":"field","bind":"detail","when":"file"},
            {"type":"field","bind":"icon","when":"media"},
            {"type":"field","bind":"tags"},
            {"type":"label","text":"Metadata","size":20},
            {"type":"spacer"}
        ]}
    });
    let bytes = package(templates);
    let parsed = SkinPackage::parse(&bytes).unwrap();
    assert_eq!(
        SkinPackage::parse(&serde_json::to_vec(&parsed).unwrap()).unwrap(),
        parsed
    );
}

#[test]
fn invalid_layout_and_untrusted_template_attributes_are_rejected() {
    let name = json!({"type":"field","bind":"name"});
    for bad in [
        json!({"type":"row","children":[]}),
        json!({"type":"row","children":vec![name.clone();9]}),
        json!({"type":"row","padding":17,"children":[name]}),
        json!({"type":"column","radius":33,"children":[name]}),
        json!({"type":"column","when":"file","children":[name]}),
        json!({"type":"field","bind":"name","size":9}),
        json!({"type":"row","children":[name,{"type":"label","text":""}]}),
        json!({"type":"row","children":[name,{"type":"label","text":"x".repeat(81)}]}),
        json!({"type":"row","children":[name,{"type":"label","text":"x","size":9}]}),
        json!({"type":"row","children":[name],"grow":"yes"}),
        json!({"type":"row","children":[name],"align":"position:absolute"}),
        json!({"type":"row","children":[name],"script":"run()"}),
        json!({"type":"button","action":"delete"}),
    ] {
        assert!(
            SkinPackage::parse(&package(json!({"grid":bad.clone()}))).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn published_item_sample_and_guide_use_the_install_parser() {
    let example = include_bytes!("../../../examples/skins/items.json");
    let mut registry = SkinRegistry::default();
    registry.install(example).unwrap();
    registry.select("studio.items").unwrap();
    assert_eq!(registry.current(), &SkinPackage::parse(example).unwrap());
    let guide = include_str!("../../../docs/plugins/skin-plugins.md");
    let section = guide
        .split("### 改变每个标签和文件项的排版")
        .nth(1)
        .unwrap();
    let sample = section
        .split("```json")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let templates: Value = serde_json::from_str(sample).unwrap();
    assert!(SkinPackage::parse(&package(templates)).is_ok());
}
