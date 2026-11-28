use aether_core::{
    Result, Store,
    ai::{AiService, ProviderConfig, ProviderKind},
    remote::{RemoteConnection, RemoteProtocol, RemoteService},
    secrets::{SecretChange, SecretId, SecretRead, SecretStore, SecretString},
};
use std::{
    collections::HashMap,
    sync::{Arc, Barrier, Mutex, mpsc},
    time::Duration,
};

struct PausedSecrets {
    values: Mutex<HashMap<SecretId, String>>,
    entered: mpsc::Sender<()>,
    release: Barrier,
}
impl SecretStore for PausedSecrets {
    fn get(&self, id: &SecretId) -> Result<SecretRead> {
        Ok(self
            .values
            .lock()
            .unwrap()
            .get(id)
            .map(|s| SecretRead::Available(SecretString::new(s)))
            .unwrap_or(SecretRead::Missing))
    }
    fn set(&self, id: &SecretId, value: &SecretString) -> Result<()> {
        self.values
            .lock()
            .unwrap()
            .insert(id.clone(), value.expose_secret().into());
        self.entered.send(()).unwrap();
        self.release.wait();
        Ok(())
    }
    fn delete(&self, id: &SecretId) -> Result<()> {
        self.values.lock().unwrap().remove(id);
        Ok(())
    }
}
fn fixture() -> (Arc<Store>, Arc<PausedSecrets>, mpsc::Receiver<()>) {
    let (tx, rx) = mpsc::channel();
    (
        Arc::new(Store::open_memory().unwrap()),
        Arc::new(PausedSecrets {
            values: Mutex::new(HashMap::new()),
            entered: tx,
            release: Barrier::new(2),
        }),
        rx,
    )
}

#[test]
fn ai_cleanup_cannot_collect_a_credential_during_save() {
    let (store, secrets, entered) = fixture();
    // Separate service objects deliberately share the canonical Store lock.
    let saving = AiService::new(store.clone(), secrets.clone());
    let cleanup = AiService::new(store.clone(), secrets.clone());
    let worker = std::thread::spawn(move || {
        saving.save_provider(
            ProviderConfig::new("Fixture", ProviderKind::OpenAi),
            SecretChange::Set(SecretString::new("synthetic-only")),
        )
    });
    entered.recv_timeout(Duration::from_secs(3)).unwrap();
    let (done_tx, done_rx) = mpsc::channel();
    let cleaner = std::thread::spawn(move || {
        let result = cleanup.cleanup_credentials();
        done_tx.send(()).unwrap();
        result
    });
    let completed_early = done_rx.recv_timeout(Duration::from_millis(150)).is_ok();
    secrets.release.wait();
    let saved = worker.join().unwrap();
    cleaner.join().unwrap().unwrap();
    assert!(
        !completed_early,
        "cleanup must wait for prepared account activation"
    );
    let provider = saved.unwrap();
    assert!(matches!(
        secrets.get(provider.secret_id.as_ref().unwrap()).unwrap(),
        SecretRead::Available(_)
    ));
    assert!(store.credential_cleanup().unwrap().is_empty());
}

#[test]
fn remote_cleanup_cannot_collect_a_credential_during_save() {
    let (store, secrets, entered) = fixture();
    let saving = RemoteService::new(store.clone(), secrets.clone());
    let cleanup = RemoteService::new(store.clone(), secrets.clone());
    let worker = std::thread::spawn(move || {
        saving.save(
            RemoteConnection::new("Fixture", RemoteProtocol::Ftp, "127.0.0.1"),
            SecretChange::Set(SecretString::new("synthetic-only")),
        )
    });
    entered.recv_timeout(Duration::from_secs(3)).unwrap();
    let (done_tx, done_rx) = mpsc::channel();
    let cleaner = std::thread::spawn(move || {
        let result = cleanup.cleanup_credentials();
        done_tx.send(()).unwrap();
        result
    });
    let completed_early = done_rx.recv_timeout(Duration::from_millis(150)).is_ok();
    secrets.release.wait();
    let saved = worker.join().unwrap();
    cleaner.join().unwrap().unwrap();
    assert!(
        !completed_early,
        "cleanup must wait for prepared account activation"
    );
    let connection = saved.unwrap();
    assert!(matches!(
        secrets.get(connection.secret_id.as_ref().unwrap()).unwrap(),
        SecretRead::Available(_)
    ));
    assert!(store.credential_cleanup().unwrap().is_empty());
}
