use aether_plugin_protocol::{ManifestError, PluginManifest};
use serde_json::{Value, json};

fn v1() -> Value {
    json!({
        "manifestVersion": 1, "id": "example.encoder", "name": "Encoder",
        "description": "Fixture", "version": "1.0.0", "apiVersion": "0.1.0",
        "capabilities": ["selected-files.read"],
        "contributes": {"commands": [{"id": "check", "title": "Check", "handler": "shared"}]}
    })
}

fn v2() -> Value {
    let mut value = v1();
    value["manifestVersion"] = json!(2);
    value
}

fn archive() -> Value {
    let mut value = v2();
    value["apiVersion"] = json!("0.2.0");
    value["capabilities"] = json!(["archive-input.read", "archive-output.write"]);
    value["contributes"] = json!({"archiveEncoders": [{
        "id": "zip", "name": "ZIP", "handler": "encode", "slot": "archive.create.zip.v1"
    }]});
    value
}

fn parse(value: &Value) -> Result<PluginManifest, ManifestError> {
    PluginManifest::parse_json(&serde_json::to_vec(value).unwrap())
}

#[test]
fn remote_visibility_requires_isolated_version_target_and_exact_access() {
    let mut value = v2();
    value["apiVersion"] = json!("0.6.0");
    value["capabilities"] = json!(["remote.names.filter"]);
    value["contributes"] =
        json!({"behaviors":[{"target":"remote.visibility.v1", "mode":"replace", "priority":0}]});
    let parsed = parse(&value).expect("independent remote behavior");
    assert_eq!(
        parse(&serde_json::to_value(&parsed).unwrap()).unwrap(),
        parsed
    );
    for (key, bad) in [
        ("apiVersion", json!("0.4.0")),
        ("capabilities", json!([])),
        (
            "capabilities",
            json!(["remote.names.filter", "selected-files.read"]),
        ),
        ("capabilities", json!(["ai.requests.adapt"])),
        (
            "contributes",
            json!({"behaviors":[{"target":"window.material.v1", "mode":"proxy", "priority":1}]}),
        ),
        (
            "contributes",
            json!({"behaviors":[], "aiCodec":{"id":"model"}}),
        ),
    ] {
        let mut invalid = value.clone();
        invalid[key] = bad;
        assert!(parse(&invalid).is_err(), "accepted {invalid}");
    }
    value["apiVersion"] = json!("0.4.0");
    value["capabilities"] = json!([]);
    assert!(parse(&value).is_err());
}

#[test]
fn ai_codec_declares_data_access_without_file_or_network_authority() {
    let mut package = v2();
    package["apiVersion"] = json!("0.5.0");
    package["capabilities"] = json!(["ai.requests.adapt"]);
    package["contributes"] = json!({"aiCodec": {"id":"completion"}});
    let parsed = parse(&package).expect("independent AI format adapter");
    assert_eq!(
        parse(&serde_json::to_value(&parsed).unwrap()).unwrap(),
        parsed
    );
    for (key, value) in [
        ("apiVersion", json!("0.4.0")),
        ("manifestVersion", json!(1)),
        ("capabilities", json!([])),
        (
            "capabilities",
            json!(["ai.requests.adapt", "selected-files.read"]),
        ),
        ("contributes", json!({"aiCodec":null})),
        ("contributes", json!({"aiCodec":{"id":"x:y"}})),
        (
            "contributes",
            json!({"aiCodec":{"id":"completion"},"surfaceField":{"id":"lens"}}),
        ),
        (
            "contributes",
            json!({"aiCodec":{"id":"completion"},"commands":v1()["contributes"]["commands"]}),
        ),
    ] {
        let mut invalid = package.clone();
        invalid[key] = value;
        assert!(parse(&invalid).is_err(), "{invalid}");
    }
}

#[test]
fn behavior_world_limits_targets_and_forbids_mixed_authority() {
    let mut package = v2();
    package["apiVersion"] = json!("0.4.0");
    package["capabilities"] = json!([]);
    let hook = json!({"target":"window.material.v1","mode":"around","priority":10});
    package["contributes"] = json!({"behaviors":[hook]});
    let parsed = parse(&package).expect("behavior component");
    assert_eq!(
        parse(&serde_json::to_value(&parsed).unwrap()).unwrap(),
        parsed
    );
    for (key, bad) in [
        ("apiVersion", json!("0.3.0")),
        ("manifestVersion", json!(1)),
        ("capabilities", json!(["selected-files.read"])),
        ("contributes", json!({"behaviors":[]})),
        ("contributes", json!({"behaviors":[hook,hook]})),
        (
            "contributes",
            json!({"behaviors":[hook],"surfaceField":{"id":"x"}}),
        ),
        (
            "contributes",
            json!({"behaviors":[{"target":"unknown.v1","mode":"replace","priority":0}]}),
        ),
        (
            "contributes",
            json!({"behaviors":[hook],"commands":v1()["contributes"]["commands"]}),
        ),
    ] {
        let mut invalid = package.clone();
        invalid[key] = bad;
        assert!(parse(&invalid).is_err(), "{invalid}");
    }
}

#[test]
fn geometry_is_an_independent_capability_free_world() {
    let mut package = v2();
    package["apiVersion"] = json!("0.3.0");
    package["capabilities"] = json!([]);
    package["contributes"] = json!({"surfaceField":{"id":"waves"}});
    let parsed = parse(&package).expect("independent geometry component");
    assert_eq!(
        parse(&serde_json::to_value(&parsed).unwrap()).unwrap(),
        parsed
    );
    for (key, bad) in [
        ("apiVersion", json!("0.2.0")),
        ("manifestVersion", json!(1)),
        ("capabilities", json!(["selected-files.read"])),
        ("contributes", json!({"surfaceField":{"id":"a:b"}})),
        (
            "contributes",
            json!({"surfaceField":{"id":"waves","script":"x"}}),
        ),
        (
            "contributes",
            json!({"surfaceField":{"id":"waves"}, "commands":v1()["contributes"]["commands"]}),
        ),
    ] {
        let mut invalid = package.clone();
        invalid[key] = bad;
        assert!(parse(&invalid).is_err(), "{invalid}");
    }
}

#[test]
fn keeps_v1_and_accepts_v2_read_only_and_archive_worlds() {
    for value in [v1(), v2(), archive()] {
        assert!(parse(&value).is_ok(), "{value}");
    }
    let mut readonly = v2();
    readonly["apiVersion"] = json!("0.2.1");
    assert!(parse(&readonly).is_ok());
}

#[test]
fn v1_rejects_even_empty_v2_fields_and_does_not_upgrade_permissions() {
    for path in ["conflicts", "archiveEncoders", "replaces"] {
        let mut value = v1();
        match path {
            "conflicts" => value["conflicts"] = json!([]),
            "archiveEncoders" => value["contributes"][path] = json!([]),
            _ => value["contributes"]["commands"][0][path] = json!([]),
        }
        assert!(parse(&value).is_err(), "v1 accepted {path}");
    }
    for capability in ["archive-input.read", "archive-output.write"] {
        let mut value = v1();
        value["capabilities"] = json!([capability]);
        assert!(parse(&value).is_err());
        value["manifestVersion"] = json!(2);
        assert!(parse(&value).is_err(), "0.1 accepted {capability}");
    }
    let mut value = v1();
    value["apiVersion"] = json!("0.2.0");
    assert!(parse(&value).is_err());
}

#[test]
fn archive_requires_known_slot_v2_api_and_both_separate_capabilities() {
    for (field, replacement) in [
        ("manifestVersion", json!(1)),
        ("apiVersion", json!("0.1.0")),
        ("capabilities", json!(["selected-files.read"])),
        ("capabilities", json!(["archive-input.read"])),
        ("capabilities", json!(["archive-output.write"])),
    ] {
        let mut value = archive();
        value[field] = replacement;
        assert!(parse(&value).is_err(), "accepted {value}");
    }
    let mut value = archive();
    value["contributes"]["archiveEncoders"][0]["slot"] = json!("archive.anything");
    assert!(parse(&value).is_err());
}

#[test]
fn precise_relations_allow_other_plugin_targets_but_reject_self_duplicate_and_wrong_kind() {
    let mut value = v2();
    value["conflicts"] = json!(["example.other"]);
    value["contributes"]["commands"][0]["replaces"] = json!([{
        "kind": "command", "pluginId": "example.other", "contributionId": "check"
    }]);
    assert!(parse(&value).is_ok());
    let valid = value.clone();
    for invalid in [
        json!({"kind":"command", "pluginId":"example.encoder", "contributionId":"check"}),
        json!({"kind":"preview", "pluginId":"example.other", "contributionId":"check"}),
        json!({"kind":"handler", "pluginId":"example.other", "contributionId":"check"}),
        json!({"kind":"command", "pluginId":"not-an-id", "contributionId":"check"}),
        json!({"kind":"command", "pluginId":"example.other", "contributionId":"../check"}),
    ] {
        value = valid.clone();
        value["contributes"]["commands"][0]["replaces"] = json!([invalid]);
        assert!(parse(&value).is_err(), "accepted {value}");
    }
    value = valid.clone();
    let target = value["contributes"]["commands"][0]["replaces"][0].clone();
    value["contributes"]["commands"][0]["replaces"] = json!([target, target]);
    assert!(parse(&value).is_err());
    for conflicts in [
        json!(["example.encoder"]),
        json!(["example.other", "example.other"]),
    ] {
        value = valid.clone();
        value["conflicts"] = conflicts;
        assert!(parse(&value).is_err());
    }
}

#[test]
fn rejects_unknown_fields_versions_and_cross_kind_id_collisions() {
    for (field, replacement) in [
        ("manifestVersion", json!(3)),
        ("apiVersion", json!("0.3.0")),
    ] {
        let mut value = v2();
        value[field] = replacement;
        assert!(parse(&value).is_err());
    }
    let mut value = archive();
    value["contributes"]["archiveEncoders"][0]["unknown"] = json!(true);
    assert!(parse(&value).is_err());
    value = archive();
    value["contributes"]["commands"] = json!([{"id":"zip", "title":"ZIP", "handler":"encode"}]);
    assert!(matches!(
        parse(&value),
        Err(ManifestError::DuplicateContribution(_))
    ));
}

#[test]
fn relation_limits_and_shared_handlers_preserve_contribution_identity() {
    let mut value = v2();
    value["contributes"]["previews"] = json!([{
        "id":"table", "name":"Table", "extensions":["csv"], "handler":"shared",
        "replaces":[{"kind":"preview", "pluginId":"example.other", "contributionId":"table"}]
    }]);
    assert!(
        parse(&value).is_ok(),
        "command and preview may share handler"
    );
    value["conflicts"] = json!(
        (0..17)
            .map(|i| format!("example.plugin-{i}"))
            .collect::<Vec<_>>()
    );
    assert!(parse(&value).is_err());
    value = v2();
    value["contributes"]["commands"][0]["replaces"] =
        json!((0..17).map(|i| json!({
        "kind":"command", "pluginId":format!("example.plugin-{i}"), "contributionId":"check"
    })).collect::<Vec<_>>());
    assert!(parse(&value).is_err());
    value = archive();
    value["contributes"]["archiveEncoders"] = json!((0..5).map(|i| json!({
        "id":format!("zip-{i}"), "name":"ZIP", "handler":"encode", "slot":"archive.create.zip.v1"
    })).collect::<Vec<_>>());
    assert!(parse(&value).is_err());
}

#[test]
fn null_does_not_bypass_the_version_or_relation_shape_contract() {
    for version in [1, 2] {
        for path in ["conflicts", "archiveEncoders", "replaces"] {
            let mut value = v1();
            value["manifestVersion"] = json!(version);
            match path {
                "conflicts" => value[path] = Value::Null,
                "archiveEncoders" => value["contributes"][path] = Value::Null,
                _ => value["contributes"]["commands"][0][path] = Value::Null,
            }
            assert!(parse(&value).is_err(), "accepted {value}");
        }
    }
}
