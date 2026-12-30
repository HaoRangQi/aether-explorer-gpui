use aether_skin::SkinPackage;
use serde_json::{Value, json};

fn package(children: Vec<Value>) -> Vec<u8> {
    let mut package: Value =
        serde_json::from_slice(include_bytes!("../../../examples/skins/canvas.json")).unwrap();
    package["contributes"]["skin"]["ui"]["wide"]["body"] =
        json!({"type":"element","layout":"row","children":children});
    serde_json::to_vec(&package).unwrap()
}
fn repeat(source: &str, fields: &[&str]) -> Value {
    json!({"type":"repeat","source":source,"template":{"type":"column","children":fields.iter().map(|f| json!({"type":"field","bind":f})).collect::<Vec<_>>()}})
}

#[test]
fn remaining_collections_expose_only_their_real_fields() {
    SkinPackage::parse(include_bytes!("../../../examples/skins/workspace.json")).unwrap();
    for (source, fields) in [
        ("types", vec!["title", "icon"]),
        ("locations", vec!["title"]),
        ("remote", vec!["title"]),
        ("tabs", vec!["title", "icon", "close", "group"]),
        ("history", vec!["title", "path", "icon"]),
        ("tasks", vec!["title", "status", "progress", "path"]),
        ("tree", vec!["title", "icon"]),
        ("files", vec!["name", "icon", "size", "modified"]),
    ] {
        SkinPackage::parse(&package(vec![repeat(source, &fields)]))
            .unwrap_or_else(|e| panic!("{source}: {e}"));
    }
    assert!(SkinPackage::parse(&package(vec![repeat("history", &["title", "close"])])).is_err());
    assert!(SkinPackage::parse(&package(vec![repeat("tasks", &["title", "name"])])).is_err());
}

#[test]
fn collections_cannot_mount_the_same_host_identity_twice() {
    for (source, slot) in [
        ("tabs", "tabs"),
        ("tabs", "verticalTabs"),
        ("files", "files"),
        ("tree", "sidebar"),
    ] {
        assert!(
            SkinPackage::parse(&package(vec![
                repeat(source, &[if source == "files" { "name" } else { "title" }]),
                json!({"type":"slot","name":slot})
            ]))
            .is_err(),
            "{source}/{slot}"
        );
    }
    SkinPackage::parse(&package(vec![
        repeat("history", &["title"]),
        json!({"type":"slot","name":"sidebar"}),
    ]))
    .unwrap();
}
