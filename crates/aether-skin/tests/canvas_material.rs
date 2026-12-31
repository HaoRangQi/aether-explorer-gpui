use aether_skin::SkinPackage;
use serde_json::{Value, json};

fn parse(children: Value) -> bool {
    let mut skin = serde_json::to_value(aether_skin::default_package()).unwrap();
    skin["id"] = json!("external.material");
    skin["contributes"]["skin"]["ui"] = json!({"canvas":true, "wide":{"body":{
        "type":"column","children":[{"type":"row","children":children},{"type":"slot","name":"files"}]
    }}});
    SkinPackage::parse(&serde_json::to_vec(&skin).unwrap()).is_ok()
}

#[test]
fn custom_chrome_can_place_each_material_once_without_replacing_host_controls() {
    let slot = |name: &str| json!({"type":"slot","name":name});
    let rail = slot("sidebarSurface");
    let tools = slot("toolbarSurface");
    let panel = slot("panelSurface");
    assert!(parse(json!([rail, tools, panel, slot("terminal")])));
    for (surface, owner) in [
        (rail, slot("sidebar")),
        (tools, slot("toolbar")),
        (slot("actionsSurface"), slot("toolbar")),
        (panel, slot("glass")),
    ] {
        assert!(!parse(json!([surface, surface])));
        assert!(!parse(json!([surface, owner])));
        assert!(!parse(json!([owner, surface])));
        assert!(parse(
            json!([{"type":"switch","when":"files","yes":surface,"no":owner}])
        ));
    }
    assert!(!parse(
        json!([{"type":"slot","name":"panelSurface","wallpaperUrl":"file:///tmp/a"}])
    ));
}

#[test]
fn materials_are_component_styles_not_unique_slots() {
    for name in ["solid", "surface", "glass", "controlGlass"] {
        let card = json!({"type":"element","style":{"material":name,"background":"$panel"}});
        assert!(parse(json!([card, card])), "{name}");
    }
    assert!(!parse(
        json!([{"type":"element","style":{"material":"unknown"}}])
    ));
    assert!(!parse(
        json!([{"type":"element","hover":{"material":"glass"}}])
    ));
    assert!(!parse(
        json!([{"type":"element","style":{"material":"glass","gradient":{"from":"$panel","to":"$block"}}}])
    ));
    let mut skin = serde_json::to_value(aether_skin::default_package()).unwrap();
    skin["id"] = json!("external.styled");
    skin["contributes"]["skin"]["ui"] = json!({"canvas":true,
        "styles":{"floating":{"material":"glass","radius":14}},
        "wide":{"body":{"type":"element","class":"floating","style":{"material":"surface"},
        "children":[{"type":"slot","name":"files"}]}}});
    let valid = |s: &Value| SkinPackage::parse(&serde_json::to_vec(s).unwrap()).is_ok();
    assert!(valid(&skin));
    let root = "/contributes/skin/ui/wide/body/style";
    skin.pointer_mut(root).unwrap()["gradient"] = json!({"from":"$panel","to":"$block"});
    assert!(!valid(&skin));
    skin.pointer_mut(root).unwrap()["material"] = json!("solid");
    assert!(valid(&skin));
    skin.pointer_mut(root)
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("material");
    assert!(!valid(&skin));
    *skin.pointer_mut(root).unwrap() = json!({});
    skin["contributes"]["skin"]["templates"] =
        json!({"grid":{"type":"column","children":[{"type":"field","bind":"name"}]}});
    assert!(valid(&skin));
    skin["contributes"]["skin"]["templates"]["grid"]["style"] = json!({"material":"glass"});
    assert!(!valid(&skin));
}
