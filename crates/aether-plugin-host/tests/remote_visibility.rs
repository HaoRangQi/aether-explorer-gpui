use aether_core::{
    CancelToken, Store,
    plugins::PluginSource,
    remote::{RemoteConnection, RemoteProtocol, RemoteService, RemoteVisibility},
    secrets::{SecretId, SecretRead, SecretStore, SecretString},
};
use aether_plugin_protocol::{
    Capability,
    behavior::{MAX_REMOTE_NAME_BYTES, MAX_REMOTE_NAMES, Target},
};
use aether_plugin_runtime::{behavior::Plan, installation::PluginService};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

const ID: &str = "example.remote-visibility";

struct NoSecrets;
impl SecretStore for NoSecrets {
    fn get(&self, _: &SecretId) -> aether_core::Result<SecretRead> {
        Ok(SecretRead::Missing)
    }
    fn set(&self, _: &SecretId, _: &SecretString) -> aether_core::Result<()> {
        panic!("unexpected write")
    }
    fn delete(&self, _: &SecretId) -> aether_core::Result<()> {
        panic!("unexpected deletion")
    }
}

fn fixture() -> (tempfile::TempDir, Arc<PluginService>) {
    let dir = tempfile::tempdir().unwrap();
    let service = Arc::new(PluginService::new(
        Arc::new(Store::open_memory().unwrap()),
        dir.path().join("packages"),
        env!("CARGO_BIN_EXE_aether-plugin-host").into(),
    ));
    let bytes =
        std::fs::read(std::env::var_os("AETHER_REMOTE_VISIBILITY_PACKAGE").unwrap()).unwrap();
    let plan = service
        .review_install_enabled(&bytes, PluginSource::Local)
        .unwrap();
    let installed = service.install_reviewed(&plan).unwrap();
    assert_eq!(
        installed.installed[0].granted,
        [Capability::RemoteNamesFilter]
    );
    (dir, service)
}

fn listed(remote: &RemoteService, show_hidden: bool) -> Vec<String> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut connection = RemoteConnection::new("fixture", RemoteProtocol::WebDavHttp, "127.0.0.1");
    connection.port = listener.local_addr().unwrap().port();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        assert!(stream.read(&mut [0; 4096]).unwrap() > 0);
        let items: String = (0..MAX_REMOTE_NAMES).map(|i| format!("entry{i}"))
            .chain([".hidden", "Thumbs.db", "文档", "Desktop.ini"].map(str::to_owned))
            .map(|leaf| format!("<response><href>/private/{leaf}</href><propstat><status>HTTP/1.1 200 OK</status></propstat></response>"))
            .collect();
        let body = format!("<multistatus>{items}</multistatus>");
        write!(
            stream,
            "HTTP/1.1 207 Multi-Status\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    let result = remote.list(&connection, "/private", show_hidden, &CancelToken::new());
    server.join().unwrap();
    result.unwrap().into_iter().map(|row| row.path).collect()
}

#[test]
#[ignore = "requires a packaged SDK-only API 0.6 component"]
fn real_webdav_batches_preserve_row_identity_and_revocation_restores_defaults() {
    let (_dir, service) = fixture();
    let remote = RemoteService::new(service.store.clone(), Arc::new(NoSecrets))
        .with_visibility(service.clone());
    let all = listed(&remote, true);
    assert_eq!(all.len(), MAX_REMOTE_NAMES + 4);
    let filtered = listed(&remote, false);
    assert_eq!(filtered.len(), MAX_REMOTE_NAMES + 1);
    assert_eq!(&filtered[..MAX_REMOTE_NAMES], &all[..MAX_REMOTE_NAMES]);
    assert_eq!(filtered.last().unwrap(), "/private/文档");
    let old = Plan::resolve(
        &service.store.load_code_plugins().unwrap(),
        Target::RemoteVisibility,
    )
    .unwrap();
    service.change(|r| r.set_enabled(ID, false)).unwrap();
    let defaults = listed(&remote, false);
    assert_eq!(defaults.len(), MAX_REMOTE_NAMES + 3);
    assert!(defaults.contains(&"/private/Thumbs.db".to_owned()));
    service.change(|r| r.set_enabled(ID, true)).unwrap();
    service.change(|r| r.grant(ID, vec![])).unwrap();
    assert!(service.open_behavior(&old, || false).is_err());
    assert!(service.change(|r| r.set_enabled(ID, true)).is_err());
    assert_eq!(listed(&remote, false), defaults);
}

#[test]
#[ignore = "requires a packaged SDK-only API 0.6 component"]
fn remote_rejects_expired_cancelled_and_invalid_later_batches_without_partial_results() {
    let (_dir, service) = fixture();
    let cancel = CancelToken::new();
    let deadline = || Instant::now() + Duration::from_secs(5);
    assert!(service.filter(&["x"], Instant::now(), &cancel).is_err());
    let mut names = vec!["x"; MAX_REMOTE_NAMES];
    let too_long = "x".repeat(MAX_REMOTE_NAME_BYTES + 1);
    names.push(&too_long);
    let error = service.filter(&names, deadline(), &cancel).unwrap_err();
    assert_eq!(error.kind, aether_core::AppErrorKind::ResourceLimit);
    cancel.cancel();
    assert!(service.filter(&["x"], deadline(), &cancel).is_err());
}
