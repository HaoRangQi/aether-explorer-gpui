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
fn remote_frames_accept_only_bounded_leaf_names_and_corresponding_masks() {
    use aether_plugin_protocol::{
        behavior::{MAX_REMOTE_NAME_BYTES, MAX_REMOTE_NAMES},
        ipc::HostRequest,
    };
    let mut frame = read_request();
    let request = |names, input, output| {
        IpcMessage::Host(HostRequest::InvokeRemoteVisibility {
            request_id: 1,
            names,
            input,
            output,
        })
    };
    frame.message = request(
        vec!["甲".repeat(MAX_REMOTE_NAME_BYTES / 3)],
        vec![true],
        Some(vec![false]),
    );
    assert_eq!(decode_frame(&encode_frame(&frame).unwrap()).unwrap(), frame);
    for name in [
        "",
        ".",
        "..",
        "dir/file",
        "a\0b",
        "a\nb",
        "a\rb",
        &"x".repeat(MAX_REMOTE_NAME_BYTES + 1),
    ] {
        frame.message = request(vec![name.into()], vec![true], None);
        assert!(encode_frame(&frame).is_err());
    }
    for message in [
        request(vec![], vec![], None),
        request(vec!["x".into()], vec![], None),
        request(vec!["x".into()], vec![true], Some(vec![])),
        request(
            vec!["x".into(); MAX_REMOTE_NAMES + 1],
            vec![true; MAX_REMOTE_NAMES + 1],
            None,
        ),
        IpcMessage::Plugin(PluginEvent::RemoteVisibility {
            request_id: 0,
            forward: false,
            visible: vec![true],
        }),
        IpcMessage::Plugin(PluginEvent::RemoteVisibility {
            request_id: 1,
            forward: false,
            visible: vec![],
        }),
    ] {
        frame.message = message;
        assert!(encode_frame(&frame).is_err());
    }
}

#[test]
fn behavior_frames_preserve_target_and_reject_invalid_ranges() {
    use aether_plugin_protocol::{behavior::Value, ipc::HostRequest};
    let mut frame = read_request();
    let input = Value::Window {
        effect: 1,
        radius: 64,
    };
    let surface = Value::Surface {
        strength: 100,
        dispersion: 15,
        saturation: 200,
        brightness: 200,
        rim: 100,
    };
    assert!(input.valid() && surface.valid());
    for output in [
        surface,
        Value::Window {
            effect: 2,
            radius: 1,
        },
        Value::Window {
            effect: 0,
            radius: 65,
        },
    ] {
        frame.message = IpcMessage::Host(HostRequest::InvokeBehavior {
            request_id: 1,
            dark: true,
            input,
            output: Some(output),
        });
        assert!(encode_frame(&frame).is_err());
    }
    frame.message = IpcMessage::Plugin(PluginEvent::Behavior {
        request_id: 1,
        forward: false,
        value: Value::Surface {
            strength: 101,
            dispersion: 0,
            saturation: 100,
            brightness: 100,
            rim: 0,
        },
    });
    assert!(encode_frame(&frame).is_err());
}

#[test]
fn surface_frames_reject_inconsistent_geometry_and_partial_grids() {
    use aether_plugin_protocol::ipc::{HostRequest, SURFACE_VALUES, SurfaceSpec};
    let mut frame = read_request();
    let spec = SurfaceSpec {
        width: 1200,
        height: 56,
        scale: 1_000_000,
        radius: 8_000_000,
        range: 410_000,
    };
    assert!(spec.valid());
    for size in [2, 34, 56, 743, 1200] {
        let axis = spec.axis(size);
        assert_eq!(axis[0], 0.5);
        assert_eq!(*axis.last().unwrap(), f64::from(size) - 0.5);
        assert!(axis.windows(2).all(|p| p[0] < p[1]));
    }
    for invalid in [
        SurfaceSpec { width: 0, ..spec },
        SurfaceSpec {
            width: u32::MAX,
            height: u32::MAX,
            ..spec
        },
        SurfaceSpec { scale: 0, ..spec },
        SurfaceSpec {
            radius: 28_000_001,
            ..spec
        },
        SurfaceSpec {
            range: 1_000_001,
            ..spec
        },
    ] {
        frame.message = IpcMessage::Host(HostRequest::InvokeSurface {
            request_id: 1,
            spec: invalid,
        });
        assert!(encode_frame(&frame).is_err());
    }
    for values in [
        vec![],
        vec![0; SURFACE_VALUES - 1],
        vec![0; SURFACE_VALUES + 1],
        vec![-1; SURFACE_VALUES],
    ] {
        frame.message = IpcMessage::Plugin(PluginEvent::Surface {
            request_id: 1,
            values,
        });
        assert!(encode_frame(&frame).is_err());
    }
    frame.message = IpcMessage::Plugin(PluginEvent::Surface {
        request_id: 1,
        values: vec![i16::MAX; SURFACE_VALUES],
    });
    assert_eq!(decode_frame(&encode_frame(&frame).unwrap()).unwrap(), frame);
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
