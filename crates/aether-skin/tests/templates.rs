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
