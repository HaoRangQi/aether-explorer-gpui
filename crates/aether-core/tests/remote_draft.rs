use aether_core::{
    AppErrorKind, CancelToken, Result,
    remote::{RemoteAuth, RemoteConnection, RemoteProtocol, RemoteService},
    secrets::{SecretChange, SecretId, SecretRead, SecretStore, SecretString},
    storage::Store,
};
use std::{
    collections::HashMap,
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
struct FixtureSecrets {
    values: Mutex<HashMap<SecretId, String>>,
    reads: AtomicUsize,
    writes: AtomicUsize,
}
impl SecretStore for FixtureSecrets {
    fn get(&self, id: &SecretId) -> Result<SecretRead> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        Ok(self
            .values
            .lock()
            .unwrap()
            .get(id)
            .map(|v| SecretRead::Available(SecretString::new(v)))
            .unwrap_or(SecretRead::Missing))
    }
    fn set(&self, id: &SecretId, value: &SecretString) -> Result<()> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        self.values
            .lock()
            .unwrap()
            .insert(id.clone(), value.expose_secret().into());
        Ok(())
    }
    fn delete(&self, id: &SecretId) -> Result<()> {
        self.values.lock().unwrap().remove(id);
        Ok(())
    }
}

fn service() -> (RemoteService, Arc<FixtureSecrets>, Arc<Store>) {
    let store = Arc::new(Store::open_memory().unwrap());
    let secrets = Arc::new(FixtureSecrets::default());
    (
        RemoteService::new(store.clone(), secrets.clone()),
        secrets,
        store,
    )
}

fn webdav_fixture() -> (RemoteConnection, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut connection =
        RemoteConnection::new("Draft fixture", RemoteProtocol::WebDavHttp, "127.0.0.1");
    connection.port = listener.local_addr().unwrap().port();
    connection.username = "fixture".into();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut bytes = [0; 4096];
        let count = stream.read(&mut bytes).unwrap();
        let request = String::from_utf8_lossy(&bytes[..count]).to_lowercase();
        let authenticated = request.contains("authorization: basic zml4dhvyztp0zxn0");
        let status = if authenticated {
            "207 Multi-Status"
        } else {
            "401 Unauthorized"
        };
        let body = "<?xml version=\"1.0\"?><d:multistatus xmlns:d=\"DAV:\"/>";
        write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        request
    });
    (connection, server)
}

#[test]
fn opening_a_saved_remote_only_changes_activity_for_the_current_revision() {
    let (service, _, store) = service();
    let config = RemoteConnection::new("Archive", RemoteProtocol::Sftp, "files.example");
    let saved = service.save(config, SecretChange::Keep).unwrap();
    let payload = || store.load_remotes::<serde_json::Value>().unwrap();
    let before = payload();
    assert!(before[0].1.get("activity_at_ms").is_none());
    thread::sleep(Duration::from_millis(5));
    let opened = service
        .record_open(&saved.id, saved.revision)
        .unwrap()
        .unwrap();
    assert_eq!(service.connections().unwrap()[0].activity_at_ms, opened);
    assert_eq!(payload(), before);
    let edited = service.save(saved.clone(), SecretChange::Keep).unwrap();
    assert_eq!(
        service.record_open(&saved.id, saved.revision).unwrap(),
        None
    );
    service.delete(&edited).unwrap();
    assert_eq!(
        service.record_open(&edited.id, edited.revision).unwrap(),
        None
    );
    assert!(service.connections().unwrap().is_empty());
}

#[test]
fn unsaved_set_uses_only_the_supplied_secret_and_never_persists() {
    let (service, secrets, store) = service();
    let (connection, server) = webdav_fixture();
    let result = service.test_draft(
        &connection,
        SecretChange::Set(SecretString::new("test")),
        &CancelToken::new(),
    );
    server.join().unwrap();
    assert!(
        result.is_ok(),
        "new draft credential must authenticate: {result:?}"
    );
    assert!(service.connections().unwrap().is_empty());
    assert!(store.credential_cleanup().unwrap().is_empty());
    assert_eq!(secrets.reads.load(Ordering::SeqCst), 0);
    assert_eq!(secrets.writes.load(Ordering::SeqCst), 0);
}

#[test]
fn clear_draft_does_not_read_or_delete_the_saved_secret() {
    let (service, secrets, _) = service();
    let (connection, server) = webdav_fixture();
    let connection = service
        .save(connection, SecretChange::Set(SecretString::new("test")))
        .unwrap();
    let reads = secrets.reads.load(Ordering::SeqCst);
    let result = service.test_draft(&connection, SecretChange::Clear, &CancelToken::new());
    let request = server.join().unwrap();
    assert_eq!(result.unwrap_err().kind, AppErrorKind::Authentication);
    assert!(request.contains("authorization: basic zml4dhvyzto="));
    assert_eq!(secrets.reads.load(Ordering::SeqCst), reads);
    assert_eq!(
        service.connections().unwrap()[0].secret_id,
        connection.secret_id
    );
    assert_eq!(secrets.values.lock().unwrap().len(), 1);
}

#[test]
fn private_key_passphrase_stays_bound_to_the_key_and_can_be_forgotten_offline() {
    let (service, secrets, _) = service();
    let mut config = RemoteConnection::new("fixture", RemoteProtocol::Sftp, "fixture.invalid");
    config.auth_method = RemoteAuth::PrivateKey;
    config.private_key_path = Some(std::env::temp_dir().join("fixture-key"));
    let saved = service
        .save(
            config,
            SecretChange::Set(SecretString::new("fixture-passphrase")),
        )
        .unwrap();
    assert!(saved.secret_id.is_some());
    assert!(
        !serde_json::to_string(&saved)
            .unwrap()
            .contains("fixture-passphrase")
    );
    let mut changed = saved.clone();
    changed.private_key_path = Some(std::env::temp_dir().join("other-key"));
    assert_eq!(
        service.save(changed, SecretChange::Keep).unwrap_err().kind,
        AppErrorKind::Conflict
    );
    assert_eq!(secrets.values.lock().unwrap().len(), 1);
    let cleared = service.save(saved.clone(), SecretChange::Clear).unwrap();
    assert!(cleared.secret_id.is_none());
    assert_eq!(cleared.private_key_path, saved.private_key_path);
    assert!(secrets.values.lock().unwrap().is_empty());
    assert_eq!(
        service.save(saved, SecretChange::Clear).unwrap_err().kind,
        AppErrorKind::Conflict
    );
}

#[test]
fn changed_identity_keep_is_rejected_before_reading_saved_credential() {
    let (service, secrets, _) = service();
    let connection = service
        .save(
            RemoteConnection::new("fixture", RemoteProtocol::Sftp, "127.0.0.1"),
            SecretChange::Set(SecretString::new("test")),
        )
        .unwrap();
    let reads = secrets.reads.load(Ordering::SeqCst);
    let mut draft = connection;
    draft.host = "another.invalid".into();
    let result = service.test_draft(&draft, SecretChange::Keep, &CancelToken::new());
    assert_eq!(result.unwrap_err().kind, AppErrorKind::Conflict);
    assert_eq!(secrets.reads.load(Ordering::SeqCst), reads);
}

#[test]
fn cancelled_draft_never_reads_or_writes_credentials() {
    let (service, secrets, _) = service();
    let connection = RemoteConnection::new("fixture", RemoteProtocol::WebDavHttp, "127.0.0.1");
    let cancel = CancelToken::new();
    cancel.cancel();
    assert_eq!(
        service
            .test_draft(
                &connection,
                SecretChange::Set(SecretString::new("test")),
                &cancel
            )
            .unwrap_err()
            .kind,
        AppErrorKind::Cancelled
    );
    assert_eq!(secrets.reads.load(Ordering::SeqCst), 0);
    assert_eq!(secrets.writes.load(Ordering::SeqCst), 0);
    assert!(service.connections().unwrap().is_empty());
}

#[test]
fn ssh_agent_is_sftp_only_and_cannot_persist_a_password() {
    let (service, secrets, _) = service();
    let agent: RemoteAuth = serde_json::from_str("\"agent\"")
        .expect("SSH agent authentication must be a supported public configuration");
    let mut connection = RemoteConnection::new("Agent fixture", RemoteProtocol::Ftp, "127.0.0.1");
    connection.auth_method = agent;
    assert_eq!(
        connection.validate().unwrap_err().kind,
        AppErrorKind::InvalidPath
    );
    connection.protocol = RemoteProtocol::Sftp;
    assert!(connection.validate().is_ok());
    assert_eq!(
        service
            .save(connection, SecretChange::Set(SecretString::new("unused")))
            .unwrap_err()
            .kind,
        AppErrorKind::InvalidPath
    );
    assert_eq!(secrets.reads.load(Ordering::SeqCst), 0);
    assert_eq!(secrets.writes.load(Ordering::SeqCst), 0);
    assert!(service.connections().unwrap().is_empty());
}
