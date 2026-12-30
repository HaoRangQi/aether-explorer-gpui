use aether_skin::{SkinPackage, SkinRegistry, default_package};
use serde_json::{Value, json};
const EXAMPLE: &[u8] = include_bytes!("../../../examples/skins/inkstone.json");

#[test]
fn documented_tree_can_replace_the_sample_ui_without_a_sidebar() {
    let guide = include_str!("../../../docs/plugins/skin-plugins.md");
    let snippet = guide
        .split("### 用组件树设计工作区")
        .nth(1)
        .unwrap()
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let mut doc: Value = serde_json::from_slice(EXAMPLE).unwrap();
    doc["contributes"]["skin"]["ui"] = serde_json::from_str(snippet).unwrap();
    let package = SkinPackage::parse(&serde_json::to_vec(&doc).unwrap()).unwrap();
    let ui = package.contributes.skin.ui.unwrap();
    assert!(ui.compact.is_none());
    assert_eq!(ui.at_width(800.), &ui.wide);
}

#[test]
fn ui_roundtrips_and_legacy_skins_are_unchanged() {
    let mut registry = SkinRegistry::default();
    registry.install(EXAMPLE).unwrap();
    assert_eq!(registry.current(), default_package());
    registry.select("studio.inkstone").unwrap();
    assert_eq!(
        SkinRegistry::from_value(&json!(registry)).unwrap(),
        registry
    );
    let ui = registry.current().contributes.skin.ui.as_ref().unwrap();
    assert_eq!(ui.at_width(1120.), &ui.wide);
    assert_eq!(ui.at_width(1119.), &ui.compact.as_ref().unwrap().layout);
    assert!(!ui.wide.vertical_tabs());
    assert!(
        default_package()
            .contributes
            .skin
            .ui
            .as_ref()
            .unwrap()
            .canvas
    );
}

#[test]
fn invalid_tree_updates_are_atomic_even_in_inactive_breakpoints() {
    let mut registry = SkinRegistry::default();
    registry.install(EXAMPLE).unwrap();
    registry.select("studio.inkstone").unwrap();
    let original = registry.clone();
    let mut deep = json!({"type":"label","text":"x"});
    for _ in 0..10 {
        deep = json!({"type":"row","children":[deep]});
    }
    let mut many = vec![json!({"type":"spacer"}); 16];
    many[0] = json!({"type":"label","text":"x"});
    let wide = json!({"type":"column","children":vec![json!({"type":"row","children":many}); 5]});
    for (pointer, bad) in [
        ("/ui/wide/body/children/0", deep),
        ("/ui/wide/body/children/0", wide),
        (
            "/ui/wide/body/children/0",
            json!({"type":"row","children":[]}),
        ),
        (
            "/ui/wide/body/children/0",
            json!({"type":"slot","name":"files"}),
        ),
        (
            "/ui/wide/body/children/0",
            json!({"type":"button","action":"runScript"}),
        ),
        (
            "/ui/wide/body/children/0",
            json!({"type":"button","action":"newTab","onClick":"shell"}),
        ),
        (
            "/ui/wide/body/children/0",
            json!({"type":"button","action":"refresh"}),
        ),
        (
            "/ui/wide/body/children/0",
            json!({"type":"label","text":"bad\nlabel"}),
        ),
        (
            "/ui/wide/body/children/0",
            json!({"type":"label","text":"x","bind":"items"}),
        ),
        (
            "/ui/wide/body/children/0",
            json!({"type":"label","bind":"items","size":90}),
        ),
        ("/ui/wide/body/children/1", json!({"type":"spacer"})),
        (
            "/ui/wide/body/children/2/children/2",
            json!({"type":"spacer"}),
        ),
        ("/ui/wide/body/children/2/when", json!("selection")),
        (
            "/ui/wide/header/children/1",
            json!({"type":"slot","name":"verticalTabs"}),
        ),
        ("/ui/wide/header/gap", json!(80)),
        ("/ui/compact/below", json!(50)),
        (
            "/ui/compact/layout/header/children/2",
            json!({"type":"slot","name":"unknown"}),
        ),
        (
            "/ui/compact/layout/body/children/3",
            json!({"type":"spacer"}),
        ),
        (
            "/layout/composition",
            json!({"regions":[{"tabs":"left"},{"sidebar":"right"},{"preview":"left"},{"toolbar":"top"},{"status":"bottom"}]}),
        ),
    ] {
        let mut value: Value = serde_json::from_slice(EXAMPLE).unwrap();
        let skin = &mut value["contributes"]["skin"];
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        let target = skin.pointer_mut(parent).unwrap();
        if let Ok(index) = key.parse::<usize>() {
            target[index] = bad;
        } else {
            target[key] = bad;
        }
        assert!(
            registry
                .install(&serde_json::to_vec(&value).unwrap())
                .is_err(),
            "{pointer}"
        );
        assert_eq!(registry, original);
    }
}

#[test]
fn vertical_tabs_and_unconditional_layout_need_no_breakpoint() {
    let mut doc: Value = serde_json::from_slice(EXAMPLE).unwrap();
    let ui = &mut doc["contributes"]["skin"]["ui"];
    ui["compact"] = Value::Null;
    ui["wide"]["header"]["children"][1] = json!({"type":"label","text":"My shelf"});
    ui["wide"]["body"]["children"]
        .as_array_mut()
        .unwrap()
        .push(json!({"type":"slot","name":"verticalTabs"}));
    let skin = SkinPackage::parse(&serde_json::to_vec(&doc).unwrap())
        .unwrap()
        .contributes
        .skin;
    let plan = skin.ui.unwrap();
    assert!(plan.at_width(900.).vertical_tabs());
}
