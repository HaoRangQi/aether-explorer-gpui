use aether_core::{
    AppErrorKind, CancelToken, Result,
    ai::{AiService, ProviderConfig, ProviderKind},
    remote::{RemoteConnection, RemoteProtocol, RemoteService},
    secrets::{SecretChange, SecretId, SecretRead, SecretStore, SecretString},
    storage::Store,
};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

#[derive(Default)]
struct MemorySecrets {
    values: Mutex<HashMap<SecretId, String>>,
    reads: AtomicUsize,
    writes: AtomicUsize,
}

#[test]
fn provider_writes_preserve_the_sidebar_registry_as_a_single_canonical_record() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("providers.sqlite3");
    let store = Arc::new(Store::open(&path).unwrap());
    let package = aether_core::plugins::PluginPackage::parse(include_bytes!(
        "../../../plugins/sidebar-customizer/aether-plugin.json"
    ))
    .unwrap();
    let mut registry = aether_core::plugins::PluginRegistry::default();
    registry.install_bundled(package).unwrap();
    let mut settings = store.load_settings().unwrap();
    settings
        .set("plugins", serde_json::to_value(&registry).unwrap())
        .unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    let service = AiService::new(store.clone(), Arc::new(MemorySecrets::default()));
    let provider = service
        .save_provider(
            ProviderConfig::new("fixture", ProviderKind::Ollama),
            SecretChange::Keep,
        )
        .unwrap();
    service.delete_provider(&provider.id).unwrap();
    assert_eq!(
        aether_core::plugins::PluginRegistry::from_settings(&store.load_settings().unwrap()),
        registry
    );
    let database = rusqlite::Connection::open(path).unwrap();
    let payload: String = database
        .query_row("SELECT payload_json FROM settings", [], |row| row.get(0))
        .unwrap();
    assert!(
        serde_json::from_str::<serde_json::Value>(&payload)
            .unwrap()
            .get("plugins")
            .is_none()
    );
}
impl SecretStore for MemorySecrets {
    fn get(&self, id: &SecretId) -> Result<SecretRead> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        Ok(self
            .values
            .lock()
            .unwrap()
            .get(id)
            .map(|s| SecretRead::Available(SecretString::new(s)))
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

#[test]
fn changing_ai_origin_cannot_keep_or_test_with_the_old_key() {
    let store = Arc::new(Store::open_memory().unwrap());
    let secrets = Arc::new(MemorySecrets::default());
    let service = AiService::new(store.clone(), secrets.clone());
    let provider = service
        .save_provider(
            ProviderConfig::new("fixture", ProviderKind::OpenAi),
            SecretChange::Set(SecretString::new("fixture-key")),
        )
        .unwrap();
    let reads = secrets.reads.load(Ordering::SeqCst);
    let writes = secrets.writes.load(Ordering::SeqCst);
    let mut changed = provider.clone();
    changed.base_url = "https://another.invalid".into();
    assert_eq!(
        service
            .save_provider(changed.clone(), SecretChange::Keep)
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    assert_eq!(
        service
            .test(&changed, &CancelToken::new())
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    assert_eq!(secrets.reads.load(Ordering::SeqCst), reads);
    assert_eq!(secrets.writes.load(Ordering::SeqCst), writes);
    assert_eq!(service.providers().unwrap()[0].base_url, provider.base_url);
    assert!(
        !serde_json::to_string(&store.load_settings().unwrap())
            .unwrap()
            .contains("fixture-key")
    );
    changed = provider;
    changed.model = "new-model".into();
    assert!(service.save_provider(changed, SecretChange::Keep).is_ok());
}

#[test]
fn changing_remote_host_cannot_keep_or_read_the_old_password() {
    let store = Arc::new(Store::open_memory().unwrap());
    let secrets = Arc::new(MemorySecrets::default());
    let service = RemoteService::new(store, secrets.clone());
    let connection = service
        .save(
            RemoteConnection::new("fixture", RemoteProtocol::Ftp, "127.0.0.1"),
            SecretChange::Set(SecretString::new("fixture-password")),
        )
        .unwrap();
    let reads = secrets.reads.load(Ordering::SeqCst);
    let writes = secrets.writes.load(Ordering::SeqCst);
    let mut changed = connection.clone();
    changed.host = "another.invalid".into();
    assert_eq!(
        service
            .save(changed.clone(), SecretChange::Keep)
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    assert_eq!(
        service
            .test(&changed, &CancelToken::new())
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    assert_eq!(secrets.reads.load(Ordering::SeqCst), reads);
    assert_eq!(secrets.writes.load(Ordering::SeqCst), writes);
    assert_eq!(service.connections().unwrap()[0].host, connection.host);
    changed = connection;
    changed.name = "Renamed connection".into();
    assert!(service.save(changed, SecretChange::Keep).is_ok());
}

#[test]
fn clearing_and_replacing_credentials_updates_reference_and_cleans_old_account() {
    let store = Arc::new(Store::open_memory().unwrap());
    let secrets = Arc::new(MemorySecrets::default());
    let service = AiService::new(store.clone(), secrets.clone());
    let provider = service
        .save_provider(
            ProviderConfig::new("fixture", ProviderKind::Claude),
            SecretChange::Set(SecretString::new("old-fixture")),
        )
        .unwrap();
    let old = provider.secret_id.clone().unwrap();
    let provider = service
        .save_provider(
            provider,
            SecretChange::Set(SecretString::new("new-fixture")),
        )
        .unwrap();
    assert!(!secrets.values.lock().unwrap().contains_key(&old));
    assert!(store.credential_cleanup().unwrap().is_empty());
    let cleared = service
        .save_provider(provider, SecretChange::Clear)
        .unwrap();
    assert!(cleared.secret_id.is_none());
    assert!(secrets.values.lock().unwrap().is_empty());
}

#[test]
fn imported_revision_zero_provider_can_save_its_first_new_key() {
    let store = Arc::new(Store::open_memory().unwrap());
    let secrets = Arc::new(MemorySecrets::default());
    let provider = ProviderConfig::new("Imported", ProviderKind::OpenAi);
    let mut settings = store.load_settings().unwrap();
    settings
        .values
        .insert("aiProviders".into(), serde_json::json!([provider]));
    store.save_settings(&settings, settings.revision).unwrap();
    let service = AiService::new(store, secrets);
    let imported = service.providers().unwrap().pop().unwrap();
    assert_eq!(imported.revision, 0);
    let saved = service
        .save_provider(
            imported,
            SecretChange::Set(SecretString::new("new-fixture-key")),
        )
        .unwrap();
    assert_eq!(saved.revision, 1);
    assert!(saved.secret_id.is_some());
}
