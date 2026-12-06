use aether_plugin_protocol::ipc::{
    Envelope, IPC_PROTOCOL_VERSION, IpcMessage, MAX_IPC_FRAME_BYTES, PluginEvent, ProtocolError,
    decode_frame, encode_frame,
};
use std::io::Cursor;

fn read_request() -> Envelope {
    Envelope {
        protocol_version: IPC_PROTOCOL_VERSION,
        instance_id: "instance-01".to_owned(),
        epoch: 1,
        sequence: 2,
        message: IpcMessage::Plugin(PluginEvent::ReadSelectedFile {
            request_id: 7,
            file_token: "broker-token-01".to_owned(),
            offset: 0,
            max_bytes: 64 * 1024,
        }),
    }
}

#[test]
fn frames_round_trip_and_never_expose_filesystem_paths() {
    let bytes = encode_frame(&read_request()).expect("valid frame");
    assert!(bytes.ends_with(b"\n"));
    assert!(!String::from_utf8_lossy(&bytes).contains("/Users/"));
    let decoded: Envelope = decode_frame(&bytes).expect("valid frame decodes");
    assert_eq!(decoded, read_request());
}

#[test]
fn enum_payload_fields_follow_the_public_camel_case_wire_contract() {
    let frame = String::from_utf8(encode_frame(&read_request()).unwrap()).unwrap();
    assert!(frame.contains("\"requestId\":7"));
    assert!(frame.contains("\"fileToken\":\"broker-token-01\""));
    assert!(frame.contains("\"maxBytes\":65536"));
    assert!(!frame.contains("request_id"));
    assert!(!frame.contains("file_token"));
}

#[test]
fn rejects_unknown_protocol_versions_stale_instance_metadata_and_missing_delimiter() {
    let mut unsupported = read_request();
    unsupported.protocol_version = IPC_PROTOCOL_VERSION + 1;
    let mut unsupported_frame = serde_json::to_vec(&unsupported).expect("JSON");
    unsupported_frame.push(b'\n');
    assert!(matches!(
        decode_frame(&unsupported_frame),
        Err(ProtocolError::UnsupportedVersion(version)) if version == IPC_PROTOCOL_VERSION + 1
    ));

    let mut invalid_epoch = read_request();
    invalid_epoch.epoch = 0;
    assert!(matches!(
        encode_frame(&invalid_epoch),
        Err(ProtocolError::InvalidEnvelope(_))
    ));
    let no_newline = serde_json::to_vec(&read_request()).expect("JSON");
    assert!(matches!(
        decode_frame(&no_newline),
        Err(ProtocolError::MissingDelimiter)
    ));
}

#[test]
fn rejects_oversized_frames_and_file_read_requests() {
    let oversized = vec![b' '; MAX_IPC_FRAME_BYTES + 1];
    assert!(matches!(
        decode_frame(&oversized),
        Err(ProtocolError::TooLarge { .. })
    ));

    let mut oversized_read = read_request();
    if let IpcMessage::Plugin(PluginEvent::ReadSelectedFile { max_bytes, .. }) =
        &mut oversized_read.message
    {
        *max_bytes = 64 * 1024 + 1;
    }
    assert!(matches!(
        encode_frame(&oversized_read),
        Err(ProtocolError::InvalidEnvelope(_))
    ));
}

#[test]
fn reads_frames_with_a_hard_allocation_bound() {
    let oversized = vec![b' '; MAX_IPC_FRAME_BYTES + 10];
    assert!(matches!(
        aether_plugin_protocol::ipc::read_frame(&mut Cursor::new(oversized)),
        Err(ProtocolError::TooLarge { .. })
    ));

    let bytes = encode_frame(&read_request()).expect("frame");
    assert_eq!(
        aether_plugin_protocol::ipc::read_frame(&mut Cursor::new(bytes)).expect("read"),
        Some(read_request())
    );
}
