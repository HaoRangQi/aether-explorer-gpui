use aether_core::{
    AppErrorKind, Store,
    plugins::{ContributionBinding, PluginSource},
};
use aether_plugin_protocol::{Capability, ContributionKind, ContributionRef, PluginManifest};
use rusqlite::Connection;
use serde_json::json;

fn selected(store: &Store) -> ContributionBinding {
    let manifest = PluginManifest::parse_json(&serde_json::to_vec(&json!({
        "manifestVersion":2,"id":"example.zip","name":"ZIP","description":"ZIP encoder",
        "version":"1.0.0","apiVersion":"0.2.0","capabilities":["archive-input.read","archive-output.write"],
        "contributes":{"archiveEncoders":[{"id":"zip","name":"ZIP","handler":"zip","slot":"archive.create.zip.v1"}]}
    })).unwrap()).unwrap();
    let mut registry = store.load_code_plugins().unwrap();
    registry
        .install(manifest, "a".repeat(64), PluginSource::Local)
        .unwrap();
    registry
        .grant(
            "example.zip",
            vec![Capability::ArchiveInputRead, Capability::ArchiveOutputWrite],
        )
        .unwrap();
    registry.set_enabled("example.zip", true).unwrap();
    registry
        .select_zip_provider(Some(&ContributionRef {
            kind: ContributionKind::ArchiveEncoder,
            plugin_id: "example.zip".into(),
            contribution_id: "zip".into(),
        }))
        .unwrap();
    store
        .save_code_plugins(&registry, registry.revision)
        .unwrap()
        .zip_provider
        .unwrap()
}

#[test]
fn schema_six_migrates_with_backup_and_blocks_legacy_registry_writers() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("v6.sqlite3");
    let old = Connection::open(&path).unwrap();
    for sql in [
        include_str!("../src/storage/schema-v1.sql"),
        include_str!("../src/storage/schema-v2.sql"),
        include_str!("../src/storage/schema-v3.sql"),
        include_str!("../src/storage/schema-v4.sql"),
        include_str!("../src/storage/schema-v5.sql"),
        include_str!("../src/storage/schema-v6.sql"),
    ] {
        old.execute_batch(sql).unwrap();
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(
        old.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        aether_core::storage::DATABASE_SCHEMA_VERSION
    );
    assert_eq!(store.load_code_plugins().unwrap().format_version, 2);
    assert!(directory.path().read_dir().unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".v6-backup-")
    }));
    assert!(
        old.execute(
            "UPDATE code_plugin_registry SET payload_json=?1 WHERE id=1",
            [r#"{"installed":[]}"#]
        )
        .is_err()
    );
    assert!(
        old.execute(
            "INSERT OR REPLACE INTO code_plugin_registry VALUES(1,9,?1,0)",
            [r#"{"installed":[]}"#]
        )
        .is_err()
    );
    assert!(
        old.execute("DELETE FROM code_plugin_registry WHERE id=1", [])
            .is_err()
    );
    let registry = store.load_code_plugins().unwrap();
    store
        .save_code_plugins(&registry, registry.revision)
        .unwrap();
}

#[test]
fn archive_provenance_round_trips_without_changing_history_source() {
    let store = Store::open_memory().unwrap();
    let result = aether_core::OperationResult {
        operation_id: "archive-provenance".into(),
        state: aether_core::TaskState::Succeeded,
        effects: vec![],
        warnings: vec![],
    };
    let provenance = aether_core::history::PluginProvenance {
        plugin_id: "example.zip".into(),
        contribution_id: "zip".into(),
        version: "1.0.0".into(),
        package_hash: "a".repeat(64),
        slot: "archive.create.zip.v1".into(),
    };
    store
        .append_history_with_provenance(&result, "manual", "Archive", Some(provenance.clone()))
        .unwrap();
    let record = store
        .history_session(&result.operation_id)
        .unwrap()
        .unwrap();
    assert_eq!(record.source, "manual");
    assert_eq!(record.plugin_provenance, Some(provenance));
    let mut old = serde_json::to_value(&record).unwrap();
    old.as_object_mut().unwrap().remove("plugin_provenance");
    assert!(
        serde_json::from_value::<aether_core::history::HistorySession>(old)
            .unwrap()
            .plugin_provenance
            .is_none()
    );
}

#[test]
fn final_commit_requires_the_same_selected_authorized_provider() {
    let store = Store::open_memory().unwrap();
    let binding = selected(&store);
    let mut committed = false;
    store
        .with_zip_provider_authorized(&binding, &mut || {
            committed = true;
            Ok(())
        })
        .unwrap();
    assert!(committed);
    let mut registry = store.load_code_plugins().unwrap();
    registry.select_zip_provider(None).unwrap();
    store
        .save_code_plugins(&registry, registry.revision)
        .unwrap();
    let mut called = false;
    let error = store
        .with_zip_provider_authorized(&binding, &mut || {
            called = true;
            Ok(())
        })
        .unwrap_err();
    assert_eq!(error.kind, AppErrorKind::PermissionDenied);
    assert!(!called);
}

#[test]
fn registry_revocation_cannot_interleave_between_final_check_and_commit() {
    use std::sync::{Arc, mpsc};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("race.sqlite3");
    let store = Store::open(&path).unwrap();
    let binding = selected(&store);
    let other = Arc::new(Store::open(&path).unwrap());
    let mut next = other.load_code_plugins().unwrap();
    let revision = next.revision;
    next.set_enabled("example.zip", false).unwrap();
    let (started_tx, started_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let mut worker = None;
    store
        .with_zip_provider_authorized(&binding, &mut || {
            let other = other.clone();
            let next = next.clone();
            let started_tx = started_tx.clone();
            let done_tx = done_tx.clone();
            worker = Some(std::thread::spawn(move || {
                started_tx.send(()).unwrap();
                done_tx
                    .send(other.save_code_plugins(&next, revision))
                    .unwrap();
            }));
            started_rx.recv().unwrap();
            assert!(
                done_rx
                    .recv_timeout(std::time::Duration::from_millis(80))
                    .is_err()
            );
            Ok(())
        })
        .unwrap();
    done_rx
        .recv_timeout(std::time::Duration::from_secs(3))
        .unwrap()
        .unwrap();
    worker.unwrap().join().unwrap();
    assert!(!store.load_code_plugins().unwrap().installed[0].enabled);
}
