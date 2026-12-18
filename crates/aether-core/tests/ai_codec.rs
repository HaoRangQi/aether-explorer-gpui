use aether_core::{
    AppError, CancelToken, Result, Store,
    ai::{
        AiCodec, AiCodecFactory, AiService, ApprovedInputs, CodecOperation, CodecProvider,
        ProviderConfig, ProviderKind,
    },
    secrets::{SecretChange, SecretId, SecretRead, SecretStore, SecretString},
};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

#[derive(Default)]
struct Secrets(Mutex<Option<SecretString>>);
impl SecretStore for Secrets {
    fn get(&self, _: &SecretId) -> Result<SecretRead> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .as_ref()
            .map(|s| SecretRead::Available(SecretString::new(s.expose_secret())))
            .unwrap_or(SecretRead::Missing))
    }
    fn set(&self, _: &SecretId, value: &SecretString) -> Result<()> {
        *self.0.lock().unwrap() = Some(SecretString::new(value.expose_secret()));
        Ok(())
    }
    fn delete(&self, _: &SecretId) -> Result<()> {
        self.0.lock().unwrap().take();
        Ok(())
    }
}

#[derive(Default)]
struct Calls {
    opens: AtomicUsize,
    transforms: Mutex<Vec<(usize, CodecOperation, Value)>>,
}
struct Factory(Arc<Calls>, bool);
struct Codec(Arc<Calls>, usize, bool);
impl AiCodecFactory for Factory {
    fn open(&self, cancel: &CancelToken) -> Result<Option<Box<dyn AiCodec>>> {
        cancel.check()?;
        let id = self.0.opens.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(Some(Box::new(Codec(self.0.clone(), id, self.1))))
    }
}
impl AiCodec for Codec {
    fn transform(
        &self,
        _: CodecProvider,
        operation: CodecOperation,
        input: &[u8],
        cancel: &CancelToken,
    ) -> Result<Vec<u8>> {
        cancel.check()?;
        let value: Value = serde_json::from_slice(input)?;
        self.0
            .transforms
            .lock()
            .unwrap()
            .push((self.1, operation, value.clone()));
        if self.2 {
            return Err(AppError::internal("Codec fixture failed"));
        }
        Ok(match operation {
            CodecOperation::Request => serde_json::to_vec(&json!({"fromCodec":self.1}))?,
            CodecOperation::Response => value["decoded"].as_str().unwrap().as_bytes().to_vec(),
            CodecOperation::Models => serde_json::to_vec(&json!(["z", "a", "a"]))?,
        })
    }
}

fn response(body: Value) -> (String, thread::JoinHandle<(String, Value)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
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
        let size: usize = header
            .lines()
            .find_map(|l| l.strip_prefix("content-length: "))
            .unwrap_or("0")
            .parse()
            .unwrap();
        let mut request = vec![0; size];
        stream.read_exact(&mut request).unwrap();
        let body = body.to_string();
        write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
        (
            header,
            if request.is_empty() {
                Value::Null
            } else {
                serde_json::from_slice(&request).unwrap()
            },
        )
    });
    (url, handle)
}

#[test]
fn settings_and_file_generation_freeze_one_codec_and_keep_credentials_in_http() {
    let store = Arc::new(Store::open_memory().unwrap());
    let calls = Arc::new(Calls::default());
    let service = AiService::with_codec(
        store.clone(),
        Arc::new(Secrets::default()),
        Arc::new(Factory(calls.clone(), false)),
    );
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("selected.txt");
    std::fs::write(&source, b"selected").unwrap();
    let inputs = ApprovedInputs::capture(&[source], &[directory.path().to_owned()]).unwrap();
    for (index, proposal) in [
        json!({"schemaVersion":1,"summary":"Change mode","changes":[{"key":"mode","value":"dark"}]}),
        json!({"schemaVersion":1,"summary":"No files changed","operations":[]}),
    ].into_iter().enumerate() {
        let (url, http) = response(json!({"decoded":proposal.to_string()}));
        let mut provider = ProviderConfig::new("Fixture", ProviderKind::OpenAi);
        provider.base_url = url.clone();
        let provider = service.save_provider(provider, SecretChange::Set(SecretString::new("private-codec-test"))).unwrap();
        if index == 0 { service.generate_settings(&provider, &store.load_settings().unwrap(), "Use dark mode", &CancelToken::new()).unwrap(); }
        else { service.generate(&provider, &inputs, "Do nothing", &CancelToken::new()).unwrap(); }
        let (header, body) = http.join().unwrap();
        assert!(header.contains("authorization: bearer private-codec-test"));
        assert_eq!(body, json!({"fromCodec":index + 1}));
        let trace = calls.transforms.lock().unwrap();
        assert_eq!(trace[index * 2].0, index + 1);
        assert_eq!(trace[index * 2 + 1].0, index + 1);
        assert_eq!(trace[index * 2].1, CodecOperation::Request);
        assert_eq!(trace[index * 2 + 1].1, CodecOperation::Response);
        let request = &trace[index * 2].2;
        assert_eq!(request.as_object().unwrap().len(), 3);
        assert!(request.get("model").is_some() && request.get("system").is_some() && request.get("user").is_some());
        assert!(!request.to_string().contains(&url));
        assert!(!request.to_string().contains("private-codec-test"));
        assert!(!request.to_string().contains(&provider.secret_id.as_ref().unwrap().0));
    }
    assert_eq!(calls.opens.load(Ordering::SeqCst), 2);
}

#[test]
fn models_use_the_codec_and_codec_failures_never_fall_back() {
    let calls = Arc::new(Calls::default());
    let service = AiService::with_codec(
        Arc::new(Store::open_memory().unwrap()),
        Arc::new(Secrets::default()),
        Arc::new(Factory(calls.clone(), false)),
    );
    let (url, http) = response(json!({"customProviderSchema":true}));
    let mut provider = ProviderConfig::new("Fixture", ProviderKind::Ollama);
    provider.base_url = url;
    assert_eq!(
        service
            .draft_models(&provider, SecretChange::Clear, &CancelToken::new())
            .unwrap(),
        ["a", "z"]
    );
    assert!(http.join().unwrap().0.starts_with("get /api/tags "));
    assert_eq!(
        calls.transforms.lock().unwrap()[0].1,
        CodecOperation::Models
    );

    let service = AiService::with_codec(
        Arc::new(Store::open_memory().unwrap()),
        Arc::new(Secrets::default()),
        Arc::new(Factory(calls, true)),
    );
    let (url, http) = response(json!({"models":[{"name":"native-would-work"}]}));
    provider.base_url = url;
    assert!(
        service
            .models(&provider, &CancelToken::new())
            .unwrap_err()
            .detail
            .contains("Codec fixture failed")
    );
    http.join().unwrap();
    provider.base_url = "http://127.0.0.1:9".into();
    assert!(
        service
            .generate_settings(
                &provider,
                &Default::default(),
                "Use dark mode",
                &CancelToken::new()
            )
            .unwrap_err()
            .detail
            .contains("Codec fixture failed")
    );
}
