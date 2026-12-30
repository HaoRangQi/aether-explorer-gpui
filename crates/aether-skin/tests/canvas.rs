use aether_skin::{SkinPackage, SkinRegistry};
use serde_json::{Value, json};

fn package(ui: Value) -> Vec<u8> {
    let mut value: Value =
        serde_json::from_slice(include_bytes!("../../../examples/skins/collections.json")).unwrap();
    value["id"] = json!("test.blank-canvas");
    value["contributes"]["skin"]["ui"] = ui;
    serde_json::to_vec(&value).unwrap()
}
fn canvas() -> Value {
    json!({
        "canvas":true, "state":{"drawer":false},
        "styles":{"card":{"background":"$panel","radius":16,"border":1,"borderColor":"$border","padding":12,"opacity":95}},
        "components":{"heading":{"type":"label","bind":"folder","size":20}},
        "wide":{"body":{"type":"element","id":"surface","layout":"stack",
            "style":{"width":"fill","height":"fill","gradient":{"from":"#283042","to":"#785148","angle":90}},
            "children":[
                {"type":"element","id":"toggle","class":"card",
                 "onClick":{"kind":"toggle","state":"drawer"},
                 "hover":{"background":"$selected"},
                 "children":[{"type":"use","name":"heading"}]},
                {"type":"element","id":"drawer","when":"drawer","layout":"grid","columns":2,
                 "style":{"absolute":true,"right":12,"top":64,"width":300,"height":240,"shadow":"floating"},
                 "children":[{"type":"graphic","symbol":"folder","size":24},
                     {"type":"label","bind":"currentPath"}]}
            ]}}
    })
}

#[test]
fn blank_canvas_styles_local_state_and_components_roundtrip() {
    SkinPackage::parse(include_bytes!("../../../examples/skins/canvas.json")).unwrap();
    let bytes = package(canvas());
    let parsed = SkinPackage::parse(&bytes).unwrap();
    assert_eq!(
        SkinPackage::parse(&serde_json::to_vec(&parsed).unwrap()).unwrap(),
        parsed
    );
    let mut registry = SkinRegistry::default();
    registry.install(&bytes).unwrap();
    registry.select("test.blank-canvas").unwrap();
    assert_eq!(registry.current(), &parsed);
}

#[test]
fn resizable_panels_have_one_bounded_local_size_owner() {
    let mut ui = canvas();
    let node = &mut ui["wide"]["body"]["children"][1];
    node["style"].as_object_mut().unwrap().remove("width");
    node["resize"] =
        json!({"axis":"horizontal","edge":"leading","initial":300,"min":220,"max":480});
    SkinPackage::parse(&package(ui.clone())).unwrap();
    for bad in [
        json!({"axis":"horizontal","initial":100,"min":220,"max":480}),
        json!({"axis":"vertical","initial":300,"min":480,"max":220}),
    ] {
        let mut invalid = ui.clone();
        invalid["wide"]["body"]["children"][1]["resize"] = bad;
        assert!(SkinPackage::parse(&package(invalid)).is_err());
    }
    ui["wide"]["body"]["children"][1]["style"]["width"] = json!(300);
    assert!(SkinPackage::parse(&package(ui)).is_err());
}

#[test]
fn invalid_references_cycles_styles_and_events_are_atomic() {
    let mut registry = SkinRegistry::default();
    registry.install(&package(canvas())).unwrap();
    let original = registry.clone();
    for (pointer, bad) in [
        ("/wide/body/children/0/onClick/state", json!("missing")),
        ("/wide/body/children/0/onClick/kind", json!("runScript")),
        ("/wide/body/children/0/class", json!("missing")),
        ("/wide/body/children/1/when", json!("missing")),
        ("/wide/body/children/1/columns", json!(13)),
        (
            "/wide/body/style/gradient/from",
            json!("url(https://example.test/a)"),
        ),
        ("/styles/card/opacity", json!(101)),
        (
            "/components/heading",
            json!({"type":"use","name":"heading"}),
        ),
        (
            "/wide/body/children/1/children/0",
            json!({"type":"graphic","symbol":"folder","src":"/etc/passwd"}),
        ),
    ] {
        let mut ui = canvas();
        *ui.pointer_mut(pointer).unwrap() = bad;
        assert!(registry.install(&package(ui)).is_err(), "{pointer}");
        assert_eq!(registry, original);
    }
}

#[test]
fn expanded_components_cannot_bypass_canvas_budget() {
    let mut ui = canvas();
    ui["components"]["heading"] =
        json!({"type":"element","children":vec![json!({"type":"label","text":"x"});16]});
    ui["wide"]["body"] =
        json!({"type":"element","children":vec![json!({"type":"use","name":"heading"});16]});
    assert!(SkinPackage::parse(&package(ui)).is_err());
}

#[test]
fn canvas_uses_its_budget_for_repeats_and_has_a_settings_escape() {
    let mut ui = canvas();
    ui["wide"]["body"] = json!({"type":"element","layout":"row","children":[
        {"type":"element","children":vec![json!({"type":"label","text":"x"});32]},
        {"type":"element","children":vec![json!({"type":"label","text":"y"});32]},
        {"type":"repeat","source":"favorites","template":{"type":"field","bind":"title"}},
        {"type":"element","id":"settings","onClick":{"kind":"command","action":"settings"}}
    ]});
    SkinPackage::parse(&package(ui)).unwrap();
}

#[test]
fn element_defaults_match_json_and_legacy_required_slots_cannot_be_hidden() {
    assert_eq!(aether_skin::canvas::Element::default().columns, 1);
    let mut value: Value =
        serde_json::from_slice(include_bytes!("../../../examples/skins/inkstone.json")).unwrap();
    let ui = &mut value["contributes"]["skin"]["ui"];
    ui["state"] = json!({"hide":false});
    let body = ui["wide"]["body"].take();
    ui["wide"]["body"] = json!({"type":"element","when":"hide","children":[body]});
    assert!(SkinPackage::parse(&serde_json::to_vec(&value).unwrap()).is_err());
}
