use aether_core::{
    AppErrorKind, CancelToken, Result,
    ai::{AiService, ProviderConfig, ProviderKind, magpie},
    secrets::{SecretChange, SecretId, SecretRead, SecretStore, SecretString},
    storage::Store,
};
use std::{
    collections::HashMap,
    io::{Read, Write},
    net::TcpListener,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
struct Secrets(Mutex<HashMap<SecretId, String>>);
impl SecretStore for Secrets {
    fn get(&self, id: &SecretId) -> Result<SecretRead> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .get(id)
            .map(|value| SecretRead::Available(SecretString::new(value)))
            .unwrap_or(SecretRead::Missing))
    }
    fn set(&self, id: &SecretId, value: &SecretString) -> Result<()> {
        self.0
            .lock()
            .unwrap()
            .insert(id.clone(), value.expose_secret().into());
        Ok(())
    }
    fn delete(&self, id: &SecretId) -> Result<()> {
        self.0.lock().unwrap().remove(id);
        Ok(())
    }
}

fn response(status: &str, headers: &str, body: &str) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    listener.set_nonblocking(true).unwrap();
    let reply = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n{body}",
        body.len()
    );
    let handle = thread::spawn(move || {
        let start = Instant::now();
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        && start.elapsed() < Duration::from_secs(5) =>
                {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(error) => panic!("HTTP fixture: {error}"),
            }
        };
        // A socket accepted from a nonblocking listener inherits that mode on
        // macOS. Switch the connection back before using read timeouts so the
        // fixture waits for the complete request instead of failing with a
        // transient WouldBlock under parallel test load.
        stream.set_nonblocking(false).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            let mut byte = [0];
            stream.read_exact(&mut byte).unwrap();
            request.push(byte[0]);
            assert!(request.len() < 16 * 1024);
        }
        stream.write_all(reply.as_bytes()).unwrap();
        String::from_utf8(request).unwrap().to_lowercase()
    });
    (url, handle)
}

#[test]
fn draft_refresh_uses_current_key_and_never_persists_draft_or_secret() {
    let store = Arc::new(Store::open_memory().unwrap());
    let secrets = Arc::new(Secrets::default());
    let service = AiService::new(store.clone(), secrets.clone());
    let before = store.load_settings().unwrap().revision;
    for (kind, body, endpoint, auth) in [
        (
            ProviderKind::OpenAi,
            r#"{"data":[{"id":"z"},{"id":"a"},{"id":"a"}]}"#,
            "/v1/models",
            "authorization: bearer draft-fixture",
        ),
        (
            ProviderKind::Claude,
            r#"{"data":[{"id":"z"},{"id":"a"}]}"#,
            "/v1/models",
            "x-api-key: draft-fixture",
        ),
        (
            ProviderKind::Ollama,
            r#"{"models":[{"name":"z"},{"name":"a"}]}"#,
            "/api/tags",
            "",
        ),
    ] {
        let (url, request) = response("200 OK", "", body);
        let mut provider = ProviderConfig::new("Draft", kind);
        provider.base_url = url;
        let change = if kind == ProviderKind::Ollama {
            SecretChange::Keep
        } else {
            SecretChange::Set(SecretString::new("draft-fixture"))
        };
        assert_eq!(
            service
                .draft_models(&provider, change, &CancelToken::new())
                .unwrap(),
            ["a", "z"]
        );
        let request = request.join().unwrap();
        assert!(request.starts_with(&format!("get {endpoint} ")));
        assert!(request.contains(auth));
        if kind == ProviderKind::Ollama {
            assert!(!request.contains("authorization:"));
        }
    }
    assert!(service.providers().unwrap().is_empty());
    assert!(secrets.0.lock().unwrap().is_empty());
    assert_eq!(store.load_settings().unwrap().revision, before);
}

#[test]
fn edit_refresh_keeps_bound_key_and_refuses_changed_identity() {
    let service = AiService::new(
        Arc::new(Store::open_memory().unwrap()),
        Arc::new(Secrets::default()),
    );
    let (url, request) = response("200 OK", "", r#"{"data":[{"id":"kept"}]}"#);
    let mut provider = ProviderConfig::new("Saved", ProviderKind::OpenAi);
    provider.base_url = url;
    let mut provider = service
        .save_provider(
            provider,
            SecretChange::Set(SecretString::new("saved-fixture")),
        )
        .unwrap();
    assert_eq!(
        service
            .draft_models(&provider, SecretChange::Keep, &CancelToken::new())
            .unwrap(),
        ["kept"]
    );
    assert!(
        request
            .join()
            .unwrap()
            .contains("authorization: bearer saved-fixture")
    );
    provider.base_url = "http://127.0.0.1:9".into();
    assert_eq!(
        service
            .draft_models(&provider, SecretChange::Keep, &CancelToken::new())
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    assert_eq!(
        service
            .draft_models(&provider, SecretChange::Clear, &CancelToken::new())
            .unwrap_err()
            .kind,
        AppErrorKind::Authentication
    );
}

#[test]
fn refresh_reports_empty_auth_schema_redirect_and_cancellation() {
    let service = AiService::new(
        Arc::new(Store::open_memory().unwrap()),
        Arc::new(Secrets::default()),
    );
    for (status, body, expected) in [
        ("200 OK", r#"{"data":[]}"#, None),
        ("401 Unauthorized", "{}", Some(AppErrorKind::Authentication)),
        (
            "200 OK",
            r#"{"models":[]}"#,
            Some(AppErrorKind::InvalidPath),
        ),
    ] {
        let (url, request) = response(status, "", body);
        let mut provider = ProviderConfig::new("Fixture", ProviderKind::OpenAi);
        provider.base_url = url;
        let result = service.draft_models(
            &provider,
            SecretChange::Set(SecretString::new("fixture")),
            &CancelToken::new(),
        );
        if let Some(kind) = expected {
            assert_eq!(result.unwrap_err().kind, kind);
        } else {
            assert!(result.unwrap().is_empty());
        }
        request.join().unwrap();
    }
    let forbidden = TcpListener::bind("127.0.0.1:0").unwrap();
    forbidden.set_nonblocking(true).unwrap();
    let (url, request) = response(
        "302 Found",
        &format!(
            "Location: http://{}/v1/models\r\n",
            forbidden.local_addr().unwrap()
        ),
        "",
    );
    let mut provider = ProviderConfig::new("Redirect", ProviderKind::OpenAi);
    provider.base_url = url;
    assert_eq!(
        service
            .draft_models(
                &provider,
                SecretChange::Set(SecretString::new("fixture")),
                &CancelToken::new()
            )
            .unwrap_err()
            .kind,
        AppErrorKind::Network
    );
    request.join().unwrap();
    assert_eq!(
        forbidden.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    let cancel = CancelToken::new();
    cancel.cancel();
    assert_eq!(
        service
            .draft_models(
                &provider,
                SecretChange::Set(SecretString::new("fixture")),
                &cancel
            )
            .unwrap_err()
            .kind,
        AppErrorKind::Cancelled
    );
}

#[test]
fn ollama_is_stably_first_without_replacing_explicit_active_provider() {
    let store = Arc::new(Store::open_memory().unwrap());
    let service = AiService::new(store.clone(), Arc::new(Secrets::default()));
    for (name, kind) in [
        ("Remote A", ProviderKind::OpenAi),
        ("Local A", ProviderKind::Ollama),
        ("Remote B", ProviderKind::Claude),
        ("Local B", ProviderKind::Ollama),
    ] {
        service
            .save_provider(ProviderConfig::new(name, kind), SecretChange::Keep)
            .unwrap();
    }
    let providers = service.providers().unwrap();
    assert_eq!(
        providers
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["Local A", "Local B", "Remote A", "Remote B"]
    );
    assert_eq!(
        store.load_settings().unwrap().string("aiActiveProvider"),
        providers[2].id
    );
}

#[test]
fn magpie_discovery_checks_gateway_identity_and_never_sends_credentials() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("magpie")).unwrap();
    for (body, valid) in [
        (r#"{"name":"magpie"}"#, true),
        (r#"{"name":"other"}"#, false),
    ] {
        let (url, request) = response("200 OK", "", body);
        let port = url.rsplit(':').next().unwrap();
        std::fs::write(
            temp.path().join("magpie/settings.json"),
            format!(r#"{{"port":{port}}}"#),
        )
        .unwrap();
        let result = magpie::discover(temp.path(), &CancelToken::new());
        if valid {
            assert_eq!(result.unwrap(), format!("{url}/v1"));
        } else {
            assert_eq!(result.unwrap_err().code, "ai.magpie_unavailable");
        }
        let request = request.join().unwrap();
        assert!(request.starts_with("get /api/hello "));
        assert!(!request.contains("authorization"));
    }
}
