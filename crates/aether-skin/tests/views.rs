use aether_skin::SkinPackage;
use serde_json::{Value, json};
fn package(views: Value) -> Vec<u8> {
    let mut value: Value =
        serde_json::from_slice(include_bytes!("../../../examples/skins/canvas.json")).unwrap();
    value["contributes"]["skin"]["views"] = views;
    serde_json::to_vec(&value).unwrap()
}
fn views() -> Value {
    json!({
        "row":{"type":"row","style":{"gap":8},"children":[{"type":"field","bind":"checkbox"},{"type":"field","bind":"columns"}]},
        "header":{"type":"row","children":[{"type":"field","bind":"columns"}]},
        "heading":{"type":"row","children":[{"type":"field","bind":"sort"},{"type":"field","bind":"title"}]},
        "cell":{"type":"row","children":[{"type":"field","bind":"value"}]},
        "tree":{"type":"row","children":[{"type":"field","bind":"name"},{"type":"field","bind":"icon"}]},
        "columns":{"type":"row","children":[{"type":"field","bind":"name"}]},
        "preview":{"type":"column","children":[{"type":"field","bind":"hero"},{"type":"field","bind":"metadata"},{"type":"field","bind":"actions"}]},
        "detail":{"type":"row","children":[{"type":"field","bind":"title"},{"type":"field","bind":"value"},{"type":"field","bind":"copy"}]},
        "empty":{"type":"column","children":[{"type":"field","bind":"title"},{"type":"field","bind":"detail"}]},
        "loading":{"type":"field","bind":"title"},
        "error":{"type":"field","bind":"title"},
        "metrics":{"rowHeight":52,"headerHeight":48,"gridWidth":184,"gridHeight":216,"columnHeight":44}
    })
}
#[test]
fn complete_file_surfaces_use_scoped_templates_and_metrics() {
    let parsed = SkinPackage::parse(&package(views())).unwrap();
    assert_eq!(
        SkinPackage::parse(&serde_json::to_vec(&parsed).unwrap()).unwrap(),
        parsed
    );
}
#[test]
fn views_reject_unsupported_fields_or_unusable_geometry() {
    for (pointer, value) in [
        ("/metrics/rowHeight", json!(4)),
        ("/metrics/gridHeight", json!(4096)),
        ("/row/children/1/bind", json!("close")),
        ("/preview/children/0/bind", json!("columns")),
    ] {
        let mut v = views();
        *v.pointer_mut(pointer).unwrap() = value;
        assert!(SkinPackage::parse(&package(v)).is_err(), "{pointer}");
    }
    for overflow in ["scrollX", "scrollY"] {
        let mut v = views();
        v["row"]["style"]["overflow"] = json!(overflow);
        assert!(SkinPackage::parse(&package(v)).is_err());
    }
}
