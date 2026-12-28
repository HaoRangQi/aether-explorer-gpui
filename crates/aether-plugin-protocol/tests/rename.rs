use aether_plugin_protocol::{PluginManifest, ipc::*};
use serde_json::{Value, json};

#[test]
fn isolated_api_requires_exact_grant_and_command_only() {
    let raw = include_bytes!("../../../examples/plugin-batch-rename/aether-plugin.json");
    assert!(PluginManifest::parse_json(raw).is_ok());
    for (key, value) in [
        ("manifestVersion", json!(1)),
        ("apiVersion", json!("0.1.0")),
        ("capabilities", json!([])),
        (
            "capabilities",
            json!(["rename.propose", "selected-files.read"]),
        ),
        (
            "contributes",
            json!({"previews":[{"id":"x","name":"X","handler":"x","extensions":["txt"]}]}),
        ),
    ] {
        let mut data: Value = serde_json::from_slice(raw).unwrap();
        data[key] = value;
        assert!(PluginManifest::parse_json(&serde_json::to_vec(&data).unwrap()).is_err());
    }
}
#[test]
fn bounded_nonempty_distinct_tokens_only() {
    let frame = |changes| Envelope {
        protocol_version: IPC_PROTOCOL_VERSION,
        instance_id: "guest".into(),
        epoch: 1,
        sequence: 1,
        message: IpcMessage::Plugin(PluginEvent::RenameProposals {
            request_id: 1,
            changes,
        }),
    };
    let candidate = |index: usize| RenameCandidate {
        file_token: format!("token-{index}"),
        new_name: format!("file{index}.txt"),
    };
    let full = frame((0..500).map(candidate).collect());
    assert_eq!(decode_frame(&encode_frame(&full).unwrap()).unwrap(), full);
    for changes in [
        vec![],
        vec![candidate(1); 2],
        (0..501).map(candidate).collect(),
        vec![RenameCandidate {
            new_name: "x".repeat(256),
            ..candidate(0)
        }],
    ] {
        assert!(encode_frame(&frame(changes)).is_err());
    }
}
