use aether_plugin_protocol::catalog::BundledCatalog;
use serde_json::{Value, json};

fn catalog() -> Value {
    let manifest: Value = serde_json::from_slice(include_bytes!(
        "../../../examples/plugin-checksum/aether-plugin.json"
    ))
    .unwrap();
    json!({"schemaVersion": 1, "packages": [{"file": "checksum.aether-plugin", "manifest": manifest}]})
}

fn parse(value: &Value) -> Result<BundledCatalog, impl std::fmt::Debug> {
    BundledCatalog::parse_json(&serde_json::to_vec(value).unwrap())
}

#[test]
fn catalog_uses_the_public_manifest_and_preserves_declared_permissions() {
    let result = parse(&catalog()).unwrap();
    assert_eq!(result.packages.len(), 1);
    assert_eq!(result.packages[0].file, "checksum.aether-plugin");
    assert_eq!(result.packages[0].manifest.id, "example.checksum");
    assert_eq!(result.packages[0].manifest.capabilities.len(), 1);
    let mut value = catalog();
    value["packages"][0]["manifest"]["contributes"]
        .as_object_mut()
        .unwrap()
        .remove("previews");
    assert!(
        parse(&value).unwrap().packages[0]
            .manifest
            .contributes
            .previews
            .is_empty()
    );
}

#[test]
fn catalog_rejects_unsafe_files_duplicate_ids_and_duplicate_files() {
    for file in [
        "../checksum.aether-plugin",
        "/checksum.aether-plugin",
        "C:checksum.aether-plugin",
        "a\\b.aether-plugin",
        "a/b.aether-plugin",
        "checksum.zip",
        ".aether-plugin",
    ] {
        let mut value = catalog();
        value["packages"][0]["file"] = json!(file);
        assert!(parse(&value).is_err(), "accepted {file}");
    }
    let mut value = catalog();
    let mut duplicate = value["packages"][0].clone();
    duplicate["file"] = json!("copy.aether-plugin");
    value["packages"].as_array_mut().unwrap().push(duplicate);
    assert!(parse(&value).is_err());
    value["packages"][1]["manifest"]["id"] = json!("example.other");
    value["packages"][1]["file"] = json!("checksum.aether-plugin");
    assert!(parse(&value).is_err());
}

#[test]
fn catalog_reuses_manifest_validation_and_bounds_schema_count_and_size() {
    let mut value = catalog();
    value["packages"][0]["manifest"]["capabilities"] = json!(["filesystem.all"]);
    assert!(parse(&value).is_err());
    let mut value = catalog();
    value["schemaVersion"] = json!(2);
    assert!(parse(&value).is_err());
    let entry = catalog()["packages"][0].clone();
    value = json!({"schemaVersion": 1, "packages": vec![entry; 17]});
    assert!(parse(&value).is_err());
    assert!(BundledCatalog::parse_json(&vec![b' '; 512 * 1024 + 1]).is_err());
    value = json!({"schemaVersion": 1, "packages": []});
    assert!(parse(&value).unwrap().packages.is_empty());
}

#[test]
fn catalog_preserves_v2_archive_and_precise_relations_without_upgrading_v1() {
    let mut value = catalog();
    let manifest = &mut value["packages"][0]["manifest"];
    manifest["manifestVersion"] = json!(2);
    manifest["apiVersion"] = json!("0.2.0");
    manifest["capabilities"] = json!(["archive-input.read", "archive-output.write"]);
    manifest["conflicts"] = json!(["example.other"]);
    manifest["contributes"]["archiveEncoders"] = json!([{
        "id":"zip", "name":"ZIP", "handler":"zip", "slot":"archive.create.zip.v1",
        "replaces":[{"kind":"archive-encoder", "pluginId":"example.other", "contributionId":"zip"}]
    }]);
    let parsed = parse(&value).unwrap();
    let manifest = &parsed.packages[0].manifest;
    assert_eq!(manifest.contributes.archive_encoders[0].replaces.len(), 1);
    assert_eq!(manifest.conflicts, ["example.other"]);
    value["packages"][0]["manifest"]["manifestVersion"] = json!(1);
    assert!(parse(&value).is_err());
}
