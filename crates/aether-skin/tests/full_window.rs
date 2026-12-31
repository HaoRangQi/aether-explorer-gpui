use aether_skin::{SkinPackage, default_package};
use serde_json::json;

#[test]
fn independent_copies_cannot_impersonate_the_source_or_a_bundled_skin() {
    let p = default_package()
        .fork("me.blue".to_owned(), "Blue".to_owned())
        .unwrap();
    assert_eq!(p.contributes, default_package().contributes);
    for id in ["me.blue", "aether.default", "new.zhuxu", "bad/id"] {
        assert!(p.fork(id.to_owned(), "Other".to_owned()).is_err());
    }
    assert!(p.fork("me.copy".to_owned(), " ".into()).is_err());
}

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
fn terminal_is_a_single_native_control_without_command_parameters() {
    let mut value = serde_json::to_value(default_package()).unwrap();
    value["id"] = json!("external.terminal");
    let mut parse = |controls: serde_json::Value| {
        value["contributes"]["skin"]["ui"] = json!({"canvas":true,"wide":{"body":{
            "type":"column","children":[controls,{"type":"slot","name":"files"}]
        }}});
        SkinPackage::parse(&serde_json::to_vec(&value).unwrap())
    };
    let terminal = json!({"type":"slot","name":"terminal"});
    let toolbar = json!({"type":"slot","name":"toolbar"});
    parse(terminal.clone()).unwrap();
    parse(json!({"type":"switch","when":"files","yes":terminal,"no":toolbar})).unwrap();
    for other in [terminal.clone(), toolbar] {
        assert!(parse(json!({"type":"row","children":[terminal,other]})).is_err());
    }
    assert!(parse(json!({"type":"slot","name":"terminal","command":"custom"})).is_err());
}

#[test]
fn finder_classic_places_three_file_tools_before_views_without_replacing_the_default() {
    use aether_skin::ui::{Action, Node, Widget};
    let bytes = include_bytes!("../../../examples/skins/finder-classic.json");
    let mut registry = aether_skin::SkinRegistry::default();
    registry.install(bytes).unwrap();
    assert_eq!(registry.current(), default_package());
    registry.select("indie.finder-classic").unwrap();
    let ui = registry.current().contributes.skin.ui.as_ref().unwrap();
    let Node::Element(row) = &ui.components["file-tools"] else {
        panic!("Expected a horizontal file tools group");
    };
    assert_eq!(row.layout, aether_skin::canvas::Layout::Row);
    assert_eq!(
        row.material(None),
        aether_skin::canvas::Material::ControlGlass
    );
    let [
        Node::Button { action: first, .. },
        Node::Slot { name },
        Node::Button { action: last, .. },
    ] = row.children.as_slice()
    else {
        panic!("Expected two actions around the terminal slot");
    };
    assert_eq!(
        (*first, *name, *last),
        (Action::NewFolder, Widget::Terminal, Action::Refresh)
    );
    for width in [900., 960., 1200.] {
        let Node::Element(window) = &ui.at_width(width).body else {
            panic!("Expected a window canvas");
        };
        let Node::Element(header) = &window.children[0] else {
            panic!("Expected a title bar");
        };
        assert_eq!(header.material(None), aether_skin::canvas::Material::Glass);
        assert!(
            header.children.windows(2).any(|pair| matches!(pair,
                [Node::Use { name }, Node::Slot { name: Widget::Views }] if name == "file-tools"
            )),
            "Expected tools immediately before views at {width} dp"
        );
    }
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

#[test]
fn independent_lagoon_reuses_material_classes_and_overrides_the_file_panel() {
    use aether_skin::{canvas::Material, ui::Node};
    let mut registry = aether_skin::SkinRegistry::default();
    registry
        .install(include_bytes!("../../../examples/skins/lagoon.json"))
        .unwrap();
    registry.select("studio.lagoon").unwrap();
    let ui = registry.current().contributes.skin.ui.as_ref().unwrap();
    let Node::Element(browser) = &ui.components["browser"] else {
        panic!("Expected browser")
    };
    for (child, expected) in browser
        .children
        .iter()
        .zip([Material::Glass, Material::Surface])
    {
        let Node::Element(element) = child else {
            panic!("Expected an element")
        };
        let class = &ui.styles[element.class.as_ref().unwrap()];
        assert_eq!(class.material, Some(Material::Glass));
        assert_eq!(element.material(Some(class)), expected);
    }
    assert_eq!(ui.styles["tools"].material, Some(Material::ControlGlass));
}
