//! Real component tests use the distributed helper, not application-internal crates.
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

use serde_json::{Value, json};

// 黑盒测试直接验证分发版 helper 的 IPC 协议，示例可随公开 SDK 单独复制。
const IPC_PROTOCOL_VERSION: u32 = 2;

struct Outcome {
    rows: usize,
    complete: bool,
    error: Option<String>,
    columns: Vec<String>,
}

fn run_component(content: Vec<u8>, extension: &'static str, declared_size: Option<u64>) -> Outcome {
    let helper = std::env::var_os("AETHER_PLUGIN_HOST")
        .expect("set AETHER_PLUGIN_HOST to the distributed helper");
    let plugin_id =
        std::env::var("AETHER_PREVIEW_PLUGIN_ID").unwrap_or_else(|_| "example.data-preview".into());
    let component = std::env::var_os("AETHER_PREVIEW_COMPONENT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("target/wasm32-wasip1/debug/aether_plugin_data_preview.wasm")
        });
    let mut child = Command::new(helper)
        .arg(component)
        .arg(&plugin_id)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let stderr = child.stderr.take().unwrap();
    let errors = std::thread::spawn(move || std::io::read_to_string(stderr).unwrap());
    let (sender, receiver) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let mut sequence = 0;
        let mut send = |payload: Value| {
            sequence += 1;
            let frame = json!({"protocolVersion":IPC_PROTOCOL_VERSION,"instanceId":"preview-test-01","epoch":1,"sequence":sequence,"message":{"direction":"host","payload":payload}});
            writeln!(input, "{frame}").unwrap();
            input.flush().unwrap();
        };
        send(json!({"kind":"hello","pluginId":plugin_id}));
        let mut outcome = Outcome {
            rows: 0,
            complete: false,
            error: None,
            columns: Vec::new(),
        };
        loop {
            let mut line = String::new();
            assert_ne!(
                output.read_line(&mut line).unwrap(),
                0,
                "helper disconnected"
            );
            assert!(line.len() <= 1024 * 1024, "frame exceeds the public limit");
            let event: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(event["protocolVersion"], IPC_PROTOCOL_VERSION);
            let event = &event["message"]["payload"];
            match event["kind"].as_str().unwrap() {
                "ready" => send(
                    json!({"kind":"invoke_command","requestId":91,"handler":"preview","input":{"paneId":"preview-pane","requestGeneration":1,"selectedFiles":[{"fileToken":"file-01","displayName":format!("fixture.{extension}"),"size":declared_size}]}}),
                ),
                "read_selected_file" => {
                    assert_eq!(event["fileToken"], "file-01");
                    let start = event["offset"].as_u64().unwrap() as usize;
                    let maximum = event["maxBytes"].as_u64().unwrap() as usize;
                    assert!(maximum <= 64 * 1024);
                    let end = (start + maximum).min(content.len());
                    send(
                        json!({"kind":"file_read_result","requestId":91,"result":{"bytes":content[start..end],"endOfFile":end == content.len()}}),
                    );
                }
                "table_update" => {
                    outcome.columns = event["columns"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|column| column["title"].as_str().unwrap().to_owned())
                        .collect();
                    assert_eq!(event["offset"].as_u64().unwrap(), outcome.rows as u64);
                    let rows = event["rows"].as_array().unwrap();
                    assert!(rows.len() <= 128);
                    outcome.rows += rows.len();
                    outcome.complete = event["complete"].as_bool().unwrap();
                }
                "progress" => {}
                "completed" => break,
                "failed" => {
                    eprintln!("plugin error: {event}");
                    outcome.error = Some(event["code"].as_str().unwrap().into());
                    break;
                }
                kind => panic!("unexpected plugin event {kind}"),
            }
        }
        send(json!({"kind":"shutdown"}));
        drop(input);
        sender.send(outcome).unwrap();
    });
    let outcome = match receiver.recv_timeout(Duration::from_secs(30)) {
        Ok(outcome) => outcome,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            panic!("component deadline: {error}; {}", errors.join().unwrap());
        }
    };
    worker.join().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(
                status.success(),
                "helper failed: {}",
                errors.join().unwrap()
            );
            break;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("helper did not exit");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    outcome
}

#[test]
#[ignore = "requires cargo component build and AETHER_PLUGIN_HOST"]
fn ten_thousand_csv_and_json_rows_cross_the_real_component_boundary() {
    for (extension, text) in [
        (
            "csv",
            format!(
                "id,name\n{}",
                (0..10_000)
                    .map(|i| format!("{i},item {i}\n"))
                    .collect::<String>()
            ),
        ),
        (
            "json",
            format!(
                "[{}]",
                (0..10_000)
                    .map(|i| format!("{{\"id\":{i},\"name\":\"item {i}\"}}"))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        ),
    ] {
        let size = text.len() as u64;
        let outcome = run_component(text.into_bytes(), extension, Some(size));
        assert_eq!(outcome.error, None);
        assert_eq!(outcome.rows, 10_000);
        assert!(outcome.complete);
    }
}

#[test]
#[ignore = "requires cargo component build and AETHER_PLUGIN_HOST"]
fn large_fields_and_known_oversize_are_typed_errors() {
    for (text, size) in [
        (format!("[\"{}\"]", "x".repeat(16 * 1024 + 1)), None),
        ("[]".into(), Some(32 * 1024 * 1024 + 1)),
    ] {
        let outcome = run_component(text.into_bytes(), "json", size);
        assert_eq!(outcome.error.as_deref(), Some("resource_limit"));
        assert!(!outcome.complete);
    }
}

#[test]
#[ignore = "requires cargo component build and AETHER_PLUGIN_HOST"]
fn root_object_uses_the_component_owned_table_schema() {
    let outcome = run_component(
        br#"{"name":"outside the app","items":[1,2,3]}"#.to_vec(),
        "json",
        None,
    );
    assert_eq!(outcome.error, None);
    assert_eq!(outcome.rows, 2);
    assert!(outcome.complete);
    assert_eq!(outcome.columns[0], "Key");
    assert_eq!(
        outcome.columns[1],
        std::env::var("AETHER_PREVIEW_VALUE_TITLE").unwrap_or_else(|_| "Value".into())
    );
}

#[test]
#[ignore = "requires cargo component build and AETHER_PLUGIN_HOST"]
fn excel_utf8_bom_with_quoted_headers_crosses_the_component_boundary() {
    let text = "\u{feff}\"名称\",\"value\"\r\n\"甲\",\"a,b\"\r\n";
    let outcome = run_component(text.as_bytes().to_vec(), "csv", Some(text.len() as u64));
    assert_eq!(outcome.error, None);
    assert_eq!(outcome.rows, 1);
    assert_eq!(outcome.columns, ["名称", "value"]);
    assert!(outcome.complete);
}
