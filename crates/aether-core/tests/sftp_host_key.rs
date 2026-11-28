#![cfg(target_os = "macos")]
use aether_core::{
    AppErrorKind, CancelToken, Result,
    remote::{HostKey, RemoteConnection, RemoteProtocol, RemoteService},
    secrets::{SecretChange, SecretId, SecretRead, SecretStore, SecretString},
    storage::Store,
};
use std::{
    net::{TcpListener, TcpStream},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

struct Secrets {
    reads: AtomicUsize,
}
impl SecretStore for Secrets {
    fn get(&self, _: &SecretId) -> Result<SecretRead> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        Ok(SecretRead::Available(SecretString::new(
            "temporary-fixture-password",
        )))
    }
    fn set(&self, _: &SecretId, _: &SecretString) -> Result<()> {
        Ok(())
    }
    fn delete(&self, _: &SecretId) -> Result<()> {
        Ok(())
    }
}
struct Sshd {
    child: Child,
    _directory: tempfile::TempDir,
}
impl Sshd {
    fn start(port: u16) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let host = directory.path().join("host");
        assert!(
            Command::new("/usr/bin/ssh-keygen")
                .args(["-q", "-t", "ed25519", "-N", "", "-f"])
                .arg(&host)
                .status()
                .unwrap()
                .success()
        );
        let config = directory.path().join("sshd_config");
        std::fs::write(&config,format!("Port {port}\nListenAddress 127.0.0.1\nHostKey {}\nPidFile {}/pid\nPasswordAuthentication no\nPubkeyAuthentication no\nKbdInteractiveAuthentication no\nUsePAM no\nPermitRootLogin no\nAllowUsers aether-fixture-no-login\nLoginGraceTime 5\nLogLevel ERROR\n",host.display(),directory.path().display())).unwrap();
        let log = std::fs::File::create(directory.path().join("log")).unwrap();
        let mut child = Command::new("/usr/sbin/sshd")
            .args(["-D", "-e", "-f"])
            .arg(&config)
            .stdout(Stdio::null())
            .stderr(log)
            .spawn()
            .unwrap();
        let mut ready = false;
        for _ in 0..50 {
            if child.try_wait().unwrap().is_some() {
                panic!(
                    "sshd fixture exited: {}",
                    std::fs::read_to_string(directory.path().join("log")).unwrap()
                );
            }
            if TcpStream::connect(("127.0.0.1", port)).is_ok() {
                ready = true;
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        assert!(ready, "localhost sshd fixture did not start");
        Self {
            child,
            _directory: directory,
        }
    }
}
impl Drop for Sshd {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn unknown_and_changed_host_keys_are_rejected_before_any_secret_read() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let server = Sshd::start(port);
    let secrets = Arc::new(Secrets {
        reads: AtomicUsize::new(0),
    });
    let service = RemoteService::new(Arc::new(Store::open_memory().unwrap()), secrets.clone());
    let mut connection =
        RemoteConnection::new("Local SSH fixture", RemoteProtocol::Sftp, "127.0.0.1");
    connection.port = port;
    connection.username = "aether-fixture-no-login".into();
    let connection = service
        .save(
            connection,
            SecretChange::Set(SecretString::new("temporary-fixture-password")),
        )
        .unwrap();
    let reads = secrets.reads.load(Ordering::SeqCst);
    let unknown = service
        .list(&connection, "/", true, &CancelToken::new())
        .unwrap_err();
    assert_eq!(unknown.kind, AppErrorKind::HostKeyUnknown);
    assert_eq!(secrets.reads.load(Ordering::SeqCst), reads);
    let key: HostKey = serde_json::from_str(&unknown.detail).unwrap();
    assert!(key.fingerprint.starts_with("SHA256:"));
    service.accept_host_key(&key).unwrap();
    let authenticated = service
        .list(&connection, "/", true, &CancelToken::new())
        .unwrap_err();
    assert_eq!(authenticated.kind, AppErrorKind::Authentication);
    assert_eq!(secrets.reads.load(Ordering::SeqCst), reads + 1);
    drop(server);
    let _changed_server = Sshd::start(port);
    let changed = service
        .list(&connection, "/", true, &CancelToken::new())
        .unwrap_err();
    assert_eq!(changed.kind, AppErrorKind::HostKeyChanged);
    assert_eq!(secrets.reads.load(Ordering::SeqCst), reads + 1);
}
