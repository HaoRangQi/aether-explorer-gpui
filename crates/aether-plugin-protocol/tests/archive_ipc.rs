use aether_plugin_protocol::ipc::{IPC_PROTOCOL_VERSION, decode_frame, encode_frame};
use serde_json::{Value, json};

fn frame(message: Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(&json!({
        "protocolVersion": IPC_PROTOCOL_VERSION,
        "instanceId": "archive-instance", "epoch": 1, "sequence": 1,
        "message": message,
    }))
    .unwrap();
    bytes.push(b'\n');
    bytes
}

#[test]
fn archive_requests_round_trip_without_paths_or_unbounded_streams() {
    for payload in [
        json!({"kind":"archive_next_entry","requestId":1}),
        json!({"kind":"archive_read_entry","requestId":1,"entryToken":"entry-1","offset":0,"maxBytes":65536}),
        json!({"kind":"archive_finish_entry","requestId":1,"entryToken":"entry-1"}),
        json!({"kind":"archive_append","requestId":1,"outputToken":"output-1","offset":0,"bytes":[80,75]}),
    ] {
        let bytes = frame(json!({"direction":"plugin","payload":payload}));
        let envelope = decode_frame(&bytes).expect("archive broker request must be supported");
        let decoded: Value = serde_json::from_slice(&encode_frame(&envelope).unwrap()).unwrap();
        let original: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(decoded, original);
    }
}

#[test]
fn archive_replies_and_explicit_api_handshake_round_trip() {
    for payload in [
        json!({"kind":"hello_api","pluginId":"example.zip-archive","apiVersion":"0.2.0"}),
        json!({"kind":"invoke_archive","requestId":1,"handler":"zip","outputToken":"output-1"}),
        json!({"kind":"archive_reply","requestId":1,"reply":{"kind":"entry","entry":{"token":"entry-1","name":"folder/file.txt","kind":"file","size":2,"mode":420,"linkTarget":null}}}),
        json!({"kind":"archive_reply","requestId":1,"reply":{"kind":"entry","entry":null}}),
        json!({"kind":"archive_reply","requestId":1,"reply":{"kind":"read","chunk":{"bytes":[1,2],"endOfFile":true}}}),
        json!({"kind":"archive_reply","requestId":1,"reply":{"kind":"finished"}}),
        json!({"kind":"archive_reply","requestId":1,"reply":{"kind":"output_ack","offset":2}}),
        json!({"kind":"archive_error","requestId":1,"code":"permission_denied","message":"revoked"}),
    ] {
        decode_frame(&frame(json!({"direction":"host","payload":payload})))
            .expect("versioned archive host message must be supported");
    }
}

#[test]
fn archive_requests_reject_empty_tokens_and_invalid_chunk_ranges() {
    for payload in [
        json!({"kind":"archive_read_entry","requestId":1,"entryToken":"","offset":0,"maxBytes":1}),
        json!({"kind":"archive_read_entry","requestId":1,"entryToken":"entry-1","offset":0,"maxBytes":0}),
        json!({"kind":"archive_read_entry","requestId":1,"entryToken":"entry-1","offset":0,"maxBytes":65537}),
        json!({"kind":"archive_finish_entry","requestId":1,"entryToken":""}),
        json!({"kind":"archive_append","requestId":1,"outputToken":"output-1","offset":0,"bytes":[]}),
        json!({"kind":"archive_append","requestId":1,"outputToken":"output-1","offset":0,"bytes":vec![0;65537]}),
    ] {
        assert!(decode_frame(&frame(json!({"direction":"plugin","payload":payload}))).is_err());
    }
}

#[test]
fn archive_entry_replies_reject_traversal_and_wrong_link_metadata() {
    for (name, kind, target) in [
        ("../escape", "file", Value::Null),
        ("/absolute", "file", Value::Null),
        ("a\\b", "file", Value::Null),
        ("file", "file", json!("not-a-link")),
        ("link", "symlink", Value::Null),
    ] {
        let reply = json!({"kind":"archive_reply","requestId":1,"reply":{
            "kind":"entry","entry":{"token":"entry-1","name":name,"kind":kind,
            "size":0,"mode":420,"linkTarget":target}}});
        assert!(decode_frame(&frame(json!({"direction":"host","payload":reply}))).is_err());
    }
}
