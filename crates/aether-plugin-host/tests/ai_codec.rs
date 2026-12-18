use aether_core::{
    CancelToken, Store,
    ai::{AiCodecFactory, AiService, CodecOperation, CodecProvider, ProviderConfig, ProviderKind},
    plugins::PluginSource,
    secrets::{SecretId, SecretRead, SecretStore, SecretString},
};
use aether_plugin_protocol::{Capability, ai_codec::MAX_CODEC_BYTES};
use aether_plugin_runtime::installation::PluginService;
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::Arc,
    thread,
    time::Duration,
};

struct NoSecrets;
impl SecretStore for NoSecrets {
    fn get(&self, _: &SecretId) -> aether_core::Result<SecretRead> {
        panic!("Ollama must not request credentials")
    }
    fn set(&self, _: &SecretId, _: &SecretString) -> aether_core::Result<()> {
        panic!("Unexpected secret write")
    }
    fn delete(&self, _: &SecretId) -> aether_core::Result<()> {
        panic!("Unexpected secret deletion")
    }
}

fn fixture() -> (tempfile::TempDir, Arc<PluginService>) {
    let dir = tempfile::tempdir().unwrap();
    let service = Arc::new(PluginService::new(
        Arc::new(Store::open_memory().unwrap()),
        dir.path().join("packages"),
        env!("CARGO_BIN_EXE_aether-plugin-host").into(),
    ));
    let bytes = std::fs::read(
        std::env::var_os("AETHER_AI_CODEC_PACKAGE")
            .expect("Set AETHER_AI_CODEC_PACKAGE to an API 0.5 package"),
    )
    .unwrap();
    let plan = service
        .review_install_enabled(&bytes, PluginSource::Local)
        .unwrap();
    service.install_reviewed(&plan).unwrap();
    (dir, service)
}

#[test]
#[ignore = "requires a packaged SDK-only API 0.5 component"]
fn codec_update_and_conflicting_install_use_atomic_review_and_revoke_old_sessions() {
    let (_dir, service) = fixture();
    let cancel = CancelToken::new();
    let old = service.open(&cancel).unwrap().unwrap();
    let bytes = std::fs::read(std::env::var_os("AETHER_AI_CODEC_PACKAGE").unwrap()).unwrap();
    let bundle = aether_plugin_protocol::package::PluginBundle::parse(&bytes).unwrap();
    let pack = |manifest: &aether_plugin_protocol::PluginManifest| {
        let mut archive = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        archive
            .start_file(
                "aether-plugin.json",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
        archive
            .write_all(&serde_json::to_vec(manifest).unwrap())
            .unwrap();
        archive
            .start_file("plugin.wasm", zip::write::SimpleFileOptions::default())
            .unwrap();
        archive.write_all(&bundle.component).unwrap();
        archive.finish().unwrap().into_inner()
    };
    let mut manifest = bundle.manifest;
    manifest.version = "0.1.1".into();
    let update = service
        .review_install_enabled(&pack(&manifest), PluginSource::Local)
        .unwrap();
    service.install_reviewed(&update).unwrap();
    assert!(
        old.transform(
            CodecProvider::Ollama,
            CodecOperation::Models,
            br#"{"models":[]}"#,
            &cancel
        )
        .is_err()
    );
    let current = service.open(&cancel).unwrap().unwrap();
    manifest.id = "independent.codec".into();
    let before = service.store.load_code_plugins().unwrap();
    assert!(
        service
            .review_install_enabled(&pack(&manifest), PluginSource::Local)
            .is_err()
    );
    assert_eq!(service.store.load_code_plugins().unwrap(), before);
    assert_eq!(
        current
            .transform(
                CodecProvider::Ollama,
                CodecOperation::Models,
                br#"{"models":[]}"#,
                &cancel
            )
            .unwrap(),
        b"[]"
    );
}

#[test]
#[ignore = "requires a packaged SDK-only API 0.5 component"]
fn real_codec_handles_three_providers_multiframe_data_and_revocation() {
    let (_dir, service) = fixture();
    let cancel = CancelToken::new();
    let codec = service.open(&cancel).unwrap().unwrap();
    for provider in [
        CodecProvider::Claude,
        CodecProvider::Openai,
        CodecProvider::Ollama,
    ] {
        let input = json!({"model":"fixture","system":"policy","user":"reviewed"});
        let request: Value = serde_json::from_slice(
            &codec
                .transform(
                    provider,
                    CodecOperation::Request,
                    &serde_json::to_vec(&input).unwrap(),
                    &cancel,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(request["model"], "fixture");
        let response = match provider {
            CodecProvider::Claude => {
                json!({"content":[{"type":"text","text":"one"},{"type":"text","text":"two"}]})
            }
            CodecProvider::Openai => json!({"choices":[{"message":{"content":"onetwo"}}]}),
            CodecProvider::Ollama => json!({"message":{"content":"onetwo"}}),
        };
        assert_eq!(
            codec
                .transform(
                    provider,
                    CodecOperation::Response,
                    &serde_json::to_vec(&response).unwrap(),
                    &cancel
                )
                .unwrap(),
            b"onetwo"
        );
        let models = if provider == CodecProvider::Ollama {
            json!({"models":[{"name":"z"},{"name":"a"}]})
        } else {
            json!({"data":[{"id":"z"},{"id":"a"}]})
        };
        assert_eq!(
            codec
                .transform(
                    provider,
                    CodecOperation::Models,
                    &serde_json::to_vec(&models).unwrap(),
                    &cancel
                )
                .unwrap(),
            br#"["a","z"]"#
        );
    }
    let text = "a".repeat(MAX_CODEC_BYTES - 26);
    let input = serde_json::to_vec(&json!({"message":{"content":text}})).unwrap();
    assert_eq!(input.len(), MAX_CODEC_BYTES);
    assert_eq!(
        codec
            .transform(
                CodecProvider::Ollama,
                CodecOperation::Response,
                &input,
                &cancel
            )
            .unwrap(),
        text.as_bytes()
    );
    let request = json!({"model":"m","system":"","user":""});
    let overhead = codec
        .transform(
            CodecProvider::Openai,
            CodecOperation::Request,
            &serde_json::to_vec(&request).unwrap(),
            &cancel,
        )
        .unwrap()
        .len();
    let request = json!({"model":"m","system":"","user":"a".repeat(MAX_CODEC_BYTES - overhead)});
    let input = serde_json::to_vec(&request).unwrap();
    assert!(input.len() < MAX_CODEC_BYTES);
    assert_eq!(
        codec
            .transform(
                CodecProvider::Openai,
                CodecOperation::Request,
                &input,
                &cancel
            )
            .unwrap()
            .len(),
        MAX_CODEC_BYTES
    );
    assert!(
        codec
            .transform(
                CodecProvider::Ollama,
                CodecOperation::Response,
                &vec![0; MAX_CODEC_BYTES + 1],
                &cancel
            )
            .is_err()
    );
    service
        .change(|r| r.set_enabled("example.ai-codec", false))
        .unwrap();
    assert!(
        codec
            .transform(
                CodecProvider::Ollama,
                CodecOperation::Response,
                &input[..100],
                &cancel
            )
            .is_err()
    );
    assert!(service.open(&cancel).unwrap().is_none());
    service
        .change(|r| r.set_enabled("example.ai-codec", true))
        .unwrap();
    assert!(
        codec
            .transform(
                CodecProvider::Ollama,
                CodecOperation::Models,
                br#"{"models":[]}"#,
                &cancel
            )
            .is_err()
    );
    let fresh = service.open(&cancel).unwrap().unwrap();
    service
        .change(|r| r.grant("example.ai-codec", vec![]))
        .unwrap();
    assert!(
        fresh
            .transform(
                CodecProvider::Ollama,
                CodecOperation::Models,
                br#"{"models":[]}"#,
                &cancel
            )
            .is_err()
    );
    service
        .change(|r| {
            r.grant("example.ai-codec", vec![Capability::AiRequestsAdapt])?;
            r.set_enabled("example.ai-codec", true)
        })
        .unwrap();
    let fresh = service.open(&cancel).unwrap().unwrap();
    assert!(
        fresh
            .transform(
                CodecProvider::Ollama,
                CodecOperation::Models,
                b"{}",
                &cancel
            )
            .is_err()
    );
    assert!(
        fresh
            .transform(
                CodecProvider::Ollama,
                CodecOperation::Models,
                br#"{"models":[]}"#,
                &cancel
            )
            .is_err()
    );
    service.change(|r| r.uninstall("example.ai-codec")).unwrap();
    assert!(service.open(&cancel).unwrap().is_none());
}

#[test]
#[ignore = "requires a packaged SDK-only API 0.5 component"]
fn real_wasm_is_consumed_by_ai_settings_and_models_over_mock_http() {
    let (_dir, plugins) = fixture();
    let ai = AiService::with_codec(plugins.store.clone(), Arc::new(NoSecrets), plugins);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut provider = ProviderConfig::new("Fixture", ProviderKind::Ollama);
    provider.base_url = format!("http://{}", listener.local_addr().unwrap());
    let http = thread::spawn(move || {
        for (path, body) in [
            (
                "post /api/chat ",
                json!({"message":{"content":json!({"schemaVersion":1,"summary":"Dark mode","changes":[{"key":"mode","value":"dark"}]}).to_string()}}),
            ),
            (
                "get /api/tags ",
                json!({"models":[{"name":"z"},{"name":"a"},{"name":"a"}]}),
            ),
        ] {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut header = Vec::new();
            while !header.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).unwrap();
                header.push(byte[0]);
                assert!(header.len() < 16 * 1024);
            }
            let header = String::from_utf8(header).unwrap().to_lowercase();
            assert!(header.starts_with(path) && !header.contains("authorization"));
            let size = header
                .lines()
                .find_map(|l| l.strip_prefix("content-length: "))
                .unwrap_or("0")
                .parse()
                .unwrap();
            let mut request = vec![0; size];
            stream.read_exact(&mut request).unwrap();
            if size > 0 {
                let request: Value = serde_json::from_slice(&request).unwrap();
                assert_eq!(request["stream"], false);
                assert_eq!(request["format"], "json");
                assert_eq!(request["messages"][1]["role"], "user");
            }
            let body = body.to_string();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
        }
    });
    let plan = ai
        .generate_settings(
            &provider,
            &Default::default(),
            "Use dark mode",
            &CancelToken::new(),
        )
        .unwrap();
    assert_eq!(plan.changes()[0].after, "dark");
    assert_eq!(
        ai.models(&provider, &CancelToken::new()).unwrap(),
        ["a", "z"]
    );
    http.join().unwrap();
}
