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
