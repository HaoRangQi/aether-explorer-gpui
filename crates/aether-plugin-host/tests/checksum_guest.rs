use std::{
    io::{BufReader, BufWriter},
    process::{Command, Stdio},
    time::Duration,
};

use aether_plugin_protocol::ipc::{
    CommandInput, Envelope, FileReadResult, HostRequest, IpcMessage, PluginEvent, SelectedFile,
    TableUpdate, read_frame, write_frame,
};
use sha2::{Digest, Sha256};

fn envelope(sequence: u64, message: IpcMessage) -> Envelope {
    Envelope {
        protocol_version: aether_plugin_protocol::ipc::IPC_PROTOCOL_VERSION,
        instance_id: "host-integration-01".into(),
        epoch: 1,
        sequence,
        message,
    }
}

#[test]
fn independent_checksum_component_reads_only_brokered_bytes_and_returns_a_typed_result() {
    let component = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/plugin-checksum/target/wasm32-wasip1/release/aether_plugin_checksum.wasm"
    );
    assert!(
        std::path::Path::new(component).is_file(),
        "build the public guest first with cargo component build --manifest-path examples/plugin-checksum/Cargo.toml"
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_aether-plugin-host"))
        .arg(component)
        .arg("example.checksum")
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start isolated Wasmtime host");
    let mut input = BufWriter::new(child.stdin.take().unwrap());
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut stderr = child.stderr.take().unwrap();
    std::thread::spawn(move || {
        use std::io::Read;
        let mut sink = Vec::new();
        let _ = stderr.read_to_end(&mut sink);
    });

    write_frame(
        &mut input,
        &envelope(
            1,
            IpcMessage::Host(HostRequest::Hello {
                plugin_id: "example.checksum".into(),
            }),
        ),
    )
    .unwrap();
    assert_eq!(
        read_frame(&mut output).unwrap().unwrap().message,
        IpcMessage::Plugin(PluginEvent::Ready)
    );

    let content = b"Aether component broker test\n";
    write_frame(
        &mut input,
        &envelope(
            2,
            IpcMessage::Host(HostRequest::InvokeCommand {
                request_id: 73,
                handler: "calculate".into(),
                input: CommandInput {
                    pane_id: "pane-01".into(),
                    request_generation: 1,
                    selected_files: vec![SelectedFile {
                        file_token: "opaque-token-0001".into(),
                        display_name: "sample.txt".into(),
                        size: Some(content.len() as u64),
                    }],
                },
            }),
        ),
    )
    .unwrap();
    let read = read_frame(&mut output).unwrap().unwrap();
    assert_eq!(
        read.message,
        IpcMessage::Plugin(PluginEvent::ReadSelectedFile {
            request_id: 73,
            file_token: "opaque-token-0001".into(),
            offset: 0,
            max_bytes: 64 * 1024,
        })
    );
    write_frame(
        &mut input,
        &envelope(
            3,
            IpcMessage::Host(HostRequest::FileReadResult {
                request_id: 73,
                result: FileReadResult {
                    bytes: content.to_vec(),
                    end_of_file: true,
                },
            }),
        ),
    )
    .unwrap();
    assert!(matches!(
        read_frame(&mut output).unwrap().unwrap().message,
        IpcMessage::Plugin(PluginEvent::Progress { request_id: 73, .. })
    ));
    let table = read_frame(&mut output).unwrap().unwrap();
    let IpcMessage::Plugin(PluginEvent::TableUpdate(TableUpdate { rows, .. })) = table.message
    else {
        panic!("expected a typed checksum table update");
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].cells[0], "sample.txt");
    assert_eq!(rows[0].cells[1], format!("{:x}", Sha256::digest(content)));
    assert_eq!(
        read_frame(&mut output).unwrap().unwrap().message,
        IpcMessage::Plugin(PluginEvent::Completed { request_id: 73 })
    );

    write_frame(
        &mut input,
        &envelope(4, IpcMessage::Host(HostRequest::Shutdown)),
    )
    .unwrap();
    drop(input);
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success(), "plugin host exited with {status}");
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "host did not shut down"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}
