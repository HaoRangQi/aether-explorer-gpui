use aether_skin::{SkinPackage, default_package};
use serde_json::json;

#[test]
fn original_is_a_complete_externalizable_canvas_without_identity_dispatch() {
    let original = default_package();
    let ui = original
        .contributes
        .skin
        .ui
        .as_ref()
        .expect("original window must be JSON");
    assert!(ui.canvas);
    let mut copy = serde_json::to_value(original).unwrap();
    copy["id"] = json!("external.original-copy");
    copy["name"] = json!("原版外部副本");
    let parsed = SkinPackage::parse(&serde_json::to_vec(&copy).unwrap()).unwrap();
    assert_eq!(parsed.contributes.skin, original.contributes.skin);
    for surface in [
        "row", "header", "heading", "cell", "tree", "columns", "preview", "detail", "empty",
        "loading", "error",
    ] {
        assert!(
            !copy["contributes"]["skin"]["views"][surface].is_null(),
            "{surface}"
        );
    }
}

#[test]
fn host_control_leaves_and_edge_spacing_are_available_to_every_package() {
    let mut value = serde_json::to_value(default_package()).unwrap();
    value["id"] = json!("external.controls");
    value["contributes"]["skin"]["ui"] = json!({"canvas":true,"wide":{"body":{
        "type":"element","layout":"column","style":{"paddingLeft":86,"paddingRight":12},"children":[
            {"type":"slot","name":"logo"},{"type":"slot","name":"windowControls"},
            {"type":"slot","name":"tabMenu"},{"type":"slot","name":"toolbar"},
            {"type":"button","action":"tabLayout"},{"type":"button","action":"settings"},
            {"type":"slot","name":"files"}
        ]
    }}});
    SkinPackage::parse(&serde_json::to_vec(&value).unwrap()).unwrap();
}

#[test]
fn three_structural_samples_and_file_surfaces_use_the_same_install_parser() {
    for bytes in [
        include_bytes!("../../../examples/skins/arc.json").as_slice(),
        include_bytes!("../../../examples/skins/finder.json"),
        include_bytes!("../../../examples/skins/explorer.json"),
        include_bytes!("../../../examples/skins/surfaces.json"),
    ] {
        SkinPackage::parse(bytes).unwrap();
    }
}

#[test]
fn legacy_transfer_navigation_projects_to_a_narrow_column() {
    use aether_skin::{
        canvas::{Layout, Length},
        compatibility::Viewport,
        ui::Node,
    };
    fn rail(node: &Node) -> Option<&aether_skin::canvas::Element> {
        match node {
            Node::Element(e) if e.id.as_deref() == Some("transfer-navigation") => Some(e),
            Node::Element(e) => e.children.iter().find_map(rail),
            _ => None,
        }
    }
    let package = SkinPackage::parse(include_bytes!("../../../plugins/skins/yehang.json")).unwrap();
    let ui = package.contributes.skin.resolved_ui(Viewport {
        width: 1280.,
        height: 800.,
        tab_rows: 1,
        vertical: false,
        sidebar: true,
        preview: None,
        dark: true,
    });
    let rail = rail(&ui.wide.body).expect("transfer navigation keeps its own fixed column");
    assert_eq!(rail.layout, Layout::Column);
    assert_eq!(rail.style.width, Some(Length::Dp(70)));
}
