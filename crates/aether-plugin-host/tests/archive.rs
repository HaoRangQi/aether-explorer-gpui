use aether_core::{
    ConflictStrategy, OperationContext, Store, TaskState,
    operations::{FileOperation, execute_recorded_operation_with_archive, prepare_operation},
    plugins::{PluginChange, PluginSource},
};
use aether_plugin_protocol::{Capability, ContributionKind, ContributionRef};
use aether_plugin_runtime::installation::PluginService;
use std::{io::Read, path::PathBuf, sync::Arc};

struct Fixture {
    directory: tempfile::TempDir,
    service: Arc<PluginService>,
}
impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let store = Arc::new(Store::open(directory.path().join("profile.sqlite3")).unwrap());
        let helper = std::env::var_os("AETHER_PLUGIN_HOST")
            .map(PathBuf::from)
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_aether-plugin-host").into());
        let service = Arc::new(PluginService::new(
            store,
            directory.path().join("plugins"),
            helper,
        ));
        let bytes = std::fs::read(
            std::env::var_os("AETHER_ZIP_PLUGIN_PACKAGE").expect("set AETHER_ZIP_PLUGIN_PACKAGE"),
        )
        .unwrap();
        service.install(&bytes, PluginSource::Official).unwrap();
        let selected = ContributionRef {
            kind: ContributionKind::ArchiveEncoder,
            plugin_id: "example.zip-archive".into(),
            contribution_id: "zip".into(),
        };
        let plan = service
            .review_change(
                vec![
                    PluginChange::Grant {
                        plugin_id: selected.plugin_id.clone(),
                        granted: vec![Capability::ArchiveInputRead, Capability::ArchiveOutputWrite],
                    },
                    PluginChange::SetEnabled {
                        plugin_id: selected.plugin_id.clone(),
                        enabled: true,
                    },
                    PluginChange::SelectZipProvider {
                        contribution: Some(selected),
                    },
                ],
                vec![],
            )
            .unwrap();
        service.apply_reviewed_change(&plan).unwrap();
        Self { directory, service }
    }

    fn plan(&self, name: &str) -> aether_core::operations::ConfirmedPlan {
        let source = self.directory.path().join("资料");
        std::fs::create_dir_all(source.join("空目录")).unwrap();
        std::fs::write(source.join("你好.txt"), b"archive guest data").unwrap();
        std::fs::write(source.join("empty"), b"").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("你好.txt", source.join("link")).unwrap();
        prepare_operation(
            FileOperation::Compress {
                sources: vec![source],
                output: self.directory.path().join(name),
            },
            ConflictStrategy::Abort,
        )
        .unwrap()
        .confirm()
    }
}

#[test]
#[ignore = "requires the API 0.2 ZIP component package"]
fn wasm_archive_encoder_commits_real_zip_and_records_its_identity() {
    let fixture = Fixture::new();
    let encoder = fixture.service.archive_encoder().unwrap();
    let confirmed = fixture.plan("official.zip");
    let result = execute_recorded_operation_with_archive(
        &fixture.service.store,
        &confirmed,
        &aether_platform::NativeAtomicFs,
        &aether_platform::NativeTrash,
        &OperationContext::default(),
        "manual",
        "ZIP plugin",
        &encoder,
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded, "{:?}", result.effects);
    let file = std::fs::File::open(fixture.directory.path().join("official.zip")).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    assert_eq!(archive.len(), 5);
    let mut content = String::new();
    archive
        .by_name("资料/你好.txt")
        .unwrap()
        .read_to_string(&mut content)
        .unwrap();
    assert_eq!(content, "archive guest data");
    #[cfg(unix)]
    assert_eq!(
        archive.by_name("资料/link").unwrap().unix_mode().unwrap() & 0o170000,
        0o120000
    );
    let history = fixture
        .service
        .store
        .history_session(confirmed.id())
        .unwrap()
        .unwrap();
    assert_eq!(history.source, "manual");
    assert_eq!(
        history.plugin_provenance.unwrap().plugin_id,
        "example.zip-archive"
    );
}

#[test]
#[ignore = "requires the API 0.2 ZIP component package"]
fn a_queued_archive_cannot_regain_authority_after_disable_and_reenable() {
    let fixture = Fixture::new();
    let encoder = fixture.service.archive_encoder().unwrap();
    fixture
        .service
        .change(|registry| registry.set_enabled("example.zip-archive", false))
        .unwrap();
    fixture
        .service
        .change(|registry| registry.set_enabled("example.zip-archive", true))
        .unwrap();
    let result = execute_recorded_operation_with_archive(
        &fixture.service.store,
        &fixture.plan("stale.zip"),
        &aether_platform::NativeAtomicFs,
        &aether_platform::NativeTrash,
        &OperationContext::default(),
        "ai",
        "Frozen archive",
        &encoder,
    )
    .unwrap();
    assert_ne!(result.state, TaskState::Succeeded);
    assert!(!fixture.directory.path().join("stale.zip").exists());
}

#[test]
#[ignore = "requires the API 0.2 ZIP component package"]
fn revocation_during_guest_encoding_prevents_commit_and_cleans_the_stage() {
    let fixture = Fixture::new();
    let encoder = fixture.service.archive_encoder().unwrap();
    let service = fixture.service.clone();
    let revoked = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = revoked.clone();
    let context = OperationContext {
        progress: Some(Arc::new(move |_| {
            if !flag.swap(true, std::sync::atomic::Ordering::SeqCst) {
                service
                    .change(|registry| registry.set_enabled("example.zip-archive", false))
                    .unwrap();
            }
        })),
        ..Default::default()
    };
    let result = execute_recorded_operation_with_archive(
        &fixture.service.store,
        &fixture.plan("revoked.zip"),
        &aether_platform::NativeAtomicFs,
        &aether_platform::NativeTrash,
        &context,
        "manual",
        "Revoked ZIP",
        &encoder,
    )
    .unwrap();
    assert!(revoked.load(std::sync::atomic::Ordering::SeqCst));
    assert_ne!(result.state, TaskState::Succeeded);
    assert!(!fixture.directory.path().join("revoked.zip").exists());
    assert!(
        !std::fs::read_dir(fixture.directory.path())
            .unwrap()
            .any(|entry| entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".aether-stage"))
    );
}

#[test]
#[ignore = "requires the API 0.2 ZIP component package"]
fn rejected_reentry_cannot_release_the_active_archive_session() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let fixture = Fixture::new();
    let encoder = Arc::new(fixture.service.archive_encoder().unwrap());
    let first = fixture.plan("active.zip");
    let second = prepare_operation(
        FileOperation::Compress {
            sources: vec![fixture.directory.path().join("资料")],
            output: fixture.directory.path().join("reentry.zip"),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let service = fixture.service.clone();
    let same_encoder = encoder.clone();
    let entered = Arc::new(AtomicBool::new(false));
    let flag = entered.clone();
    let context = OperationContext {
        progress: Some(Arc::new(move |progress| {
            if progress.phase == "Committed" || flag.swap(true, Ordering::SeqCst) {
                return;
            }
            let rejected = execute_recorded_operation_with_archive(
                &service.store,
                &second,
                &aether_platform::NativeAtomicFs,
                &aether_platform::NativeTrash,
                &OperationContext::default(),
                "manual",
                "Concurrent reentry",
                same_encoder.as_ref(),
            )
            .unwrap();
            assert_eq!(rejected.state, TaskState::Failed);
            assert_eq!(
                rejected.effects[0].error.as_ref().unwrap().kind,
                aether_core::AppErrorKind::Busy
            );
            service
                .change(|registry| registry.set_enabled("example.zip-archive", false))
                .unwrap();
            service
                .change(|registry| registry.set_enabled("example.zip-archive", true))
                .unwrap();
        })),
        ..Default::default()
    };
    let result = execute_recorded_operation_with_archive(
        &fixture.service.store,
        &first,
        &aether_platform::NativeAtomicFs,
        &aether_platform::NativeTrash,
        &context,
        "manual",
        "Active archive",
        encoder.as_ref(),
    )
    .unwrap();
    assert!(entered.load(Ordering::SeqCst));
    assert_ne!(
        result.state,
        TaskState::Succeeded,
        "reentry released the active cancellation registration"
    );
    assert!(!fixture.directory.path().join("active.zip").exists());
    assert!(!fixture.directory.path().join("reentry.zip").exists());
}
