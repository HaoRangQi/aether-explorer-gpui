//! 仓库外仅依赖 SDK 的真实组件；通过公开安装、审阅与文件事务入口验收。
use std::{fs::File, io::Read, path::PathBuf, sync::Arc};

use aether_core::{
    ConflictStrategy, FileEntry, Location, OperationContext, Store, TaskState,
    operations::{
        ArchiveEncoder, FileOperation, execute_recorded_operation_with_archive, prepare_operation,
    },
    plugins::{PluginChange, PluginSource},
};
use aether_plugin_protocol::{
    Capability, ContributionKind, ContributionRef, package::PluginBundle,
};
use aether_plugin_runtime::{installation::PluginService, invocation::FileGrant};

const STORED: &str = "independent.stored-zip";
const CHECKSUM: &str = "independent.checksum-marker";

struct External {
    directory: tempfile::TempDir,
    service: Arc<PluginService>,
}

impl External {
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
        Self { directory, service }
    }

    fn install_external(&self, name: &str, expected_id: &str) -> PluginBundle {
        let directory = PathBuf::from(
            std::env::var_os("AETHER_EXTERNAL_PLUGIN_DIR")
                .expect("set AETHER_EXTERNAL_PLUGIN_DIR to independently CLI-packed packages"),
        );
        let bytes = std::fs::read(directory.join(format!("{name}.aether-plugin"))).unwrap();
        self.install(&bytes, expected_id)
    }

    fn install(&self, bytes: &[u8], expected_id: &str) -> PluginBundle {
        let bundle = PluginBundle::parse(bytes).unwrap();
        assert_eq!(bundle.manifest.id, expected_id);
        let prepared = self
            .service
            .review_install(bytes, PluginSource::Local)
            .unwrap();
        let registry = self.service.install_reviewed(&prepared).unwrap();
        let installed = registry
            .installed
            .iter()
            .find(|plugin| plugin.manifest.id == expected_id)
            .unwrap();
        assert!(!installed.enabled);
        assert!(installed.granted.is_empty());
        bundle
    }

    fn enable(&self, id: &str, capabilities: Vec<Capability>) {
        let plan = self
            .service
            .review_change(
                vec![
                    PluginChange::Grant {
                        plugin_id: id.into(),
                        granted: capabilities,
                    },
                    PluginChange::SetEnabled {
                        plugin_id: id.into(),
                        enabled: true,
                    },
                ],
                vec![],
            )
            .unwrap();
        self.service.apply_reviewed_change(&plan).unwrap();
    }

    fn checksum(&self, requested: &ContributionRef) -> aether_plugin_protocol::ipc::TableUpdate {
        let path = self.directory.path().join("hello.txt");
        std::fs::write(&path, b"hello").unwrap();
        let entry = FileEntry::from_path(&path).unwrap();
        let grant =
            FileGrant::from_entry(&entry, &Location::Local(self.directory.path().into())).unwrap();
        let invocation = self
            .service
            .invocation_contribution(requested, vec![grant], "external-pane".into(), 1)
            .unwrap();
        self.service
            .run(invocation, &OperationContext::default())
            .unwrap()
    }
}

fn contribution(kind: ContributionKind, plugin: &str, id: &str) -> ContributionRef {
    ContributionRef {
        kind,
        plugin_id: plugin.into(),
        contribution_id: id.into(),
    }
}

fn stored_ref() -> ContributionRef {
    contribution(ContributionKind::ArchiveEncoder, STORED, "stored-zip")
}

#[test]
#[ignore = "requires independently built SDK-only components and current host"]
fn independent_stored_zip_runs_through_native_transaction_and_has_no_disabled_fallback() {
    let external = External::new();
    let bundle = external.install_external("independent-stored-zip", STORED);
    assert!(external.service.archive_encoder().is_err());
    external.enable(
        STORED,
        vec![Capability::ArchiveInputRead, Capability::ArchiveOutputWrite],
    );
    assert!(
        external.service.archive_encoder().is_err(),
        "enabling must not silently select a provider"
    );
    let review = external
        .service
        .review_change(
            vec![PluginChange::SelectZipProvider {
                contribution: Some(stored_ref()),
            }],
            vec![],
        )
        .unwrap();
    external.service.apply_reviewed_change(&review).unwrap();
    let source = external.directory.path().join("资料");
    std::fs::create_dir_all(source.join("空目录")).unwrap();
    std::fs::write(source.join("空文件"), b"").unwrap();
    let contents = "独立 SDK 真实输出 🌳\n".repeat(20_000);
    std::fs::write(source.join("你好.txt"), &contents).unwrap();
    std::fs::write(source.join(".aether-legitimate"), b"keep legitimate input").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("你好.txt", source.join("链接")).unwrap();
    let output = source.join("ARCHIVE.ZIP");
    let confirmed = prepare_operation(
        FileOperation::Compress {
            sources: vec![source.clone()],
            output: output.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let encoder = external.service.archive_encoder().unwrap();
    assert_eq!(encoder.binding().contribution, stored_ref());
    assert_eq!(encoder.binding().package_hash, bundle.sha256);
    let result = execute_recorded_operation_with_archive(
        &external.service.store,
        &confirmed,
        &aether_platform::NativeAtomicFs,
        &aether_platform::NativeTrash,
        &OperationContext::default(),
        "manual",
        "Independent Stored ZIP",
        &encoder,
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded, "{:?}", result.effects);
    let mut archive = zip::ZipArchive::new(File::open(&output).unwrap()).unwrap();
    assert_eq!(archive.len(), if cfg!(unix) { 6 } else { 5 });
    for index in 0..archive.len() {
        assert_eq!(
            archive.by_index(index).unwrap().compression(),
            zip::CompressionMethod::Stored
        );
    }
    assert!(archive.by_name("资料/空目录/").unwrap().is_dir());
    assert_eq!(archive.by_name("资料/空文件").unwrap().size(), 0);
    assert!(archive.by_name("资料/.aether-legitimate").is_ok());
    let mut actual = String::new();
    archive
        .by_name("资料/你好.txt")
        .unwrap()
        .read_to_string(&mut actual)
        .unwrap();
    assert_eq!(actual, contents);
    #[cfg(unix)]
    {
        let mut link = archive.by_name("资料/链接").unwrap();
        assert!(link.is_symlink());
        let mut target = String::new();
        link.read_to_string(&mut target).unwrap();
        assert_eq!(target, "你好.txt");
    }
    let history = external
        .service
        .store
        .history_session(confirmed.id())
        .unwrap()
        .unwrap();
    assert_eq!(history.source, "manual");
    let provenance = history.plugin_provenance.unwrap();
    assert_eq!(provenance.plugin_id, STORED);
    assert_eq!(provenance.contribution_id, "stored-zip");
    assert_eq!(provenance.package_hash, bundle.sha256);
    external
        .service
        .change(|registry| registry.set_enabled(STORED, false))
        .unwrap();
    assert!(
        external.service.archive_encoder().is_err(),
        "disabled provider cannot fall back to native ZIP"
    );
    assert!(output.is_file());
    println!(
        "external archive {} {} actual bytes={} entries={}",
        bundle.manifest.id,
        bundle.manifest.version,
        std::fs::metadata(output).unwrap().len(),
        archive.len()
    );
}

#[test]
#[ignore = "requires independent checksum and official checksum packages"]
fn exact_checksum_binding_executes_third_party_guest_and_removal_restores_original() {
    let external = External::new();
    let official = PathBuf::from(
        std::env::var_os("AETHER_OFFICIAL_CHECKSUM_PACKAGE")
            .expect("set AETHER_OFFICIAL_CHECKSUM_PACKAGE"),
    );
    external.install(&std::fs::read(official).unwrap(), "example.checksum");
    external.install_external("independent-checksum-marker", CHECKSUM);
    external.enable("example.checksum", vec![Capability::SelectedFilesRead]);
    external.enable(CHECKSUM, vec![Capability::SelectedFilesRead]);
    let target = contribution(ContributionKind::Command, "example.checksum", "calculate");
    let replacement = contribution(ContributionKind::Command, CHECKSUM, "fingerprint");
    let original = external.checksum(&target);
    assert_eq!(
        original.rows[0].cells[1],
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );
    let review = external
        .service
        .review_change(
            vec![PluginChange::BindOverride {
                target: target.clone(),
                replacement: replacement.clone(),
            }],
            vec![],
        )
        .unwrap();
    assert_eq!(review.override_changes().len(), 1);
    external.service.apply_reviewed_change(&review).unwrap();
    let invocation = external
        .service
        .invocation_contribution(&target, vec![], "resolved-pane".into(), 2)
        .unwrap();
    assert_eq!(invocation.plugin_id, CHECKSUM);
    assert_eq!(invocation.handler, "fnv1a");
    let result = external.checksum(&target);
    assert_eq!(result.title, "Independent FNV-1a / third-party-executed");
    assert_eq!(
        result.rows[0].cells,
        ["hello.txt", "a430d84680aabd0b", CHECKSUM]
    );
    let remove = external
        .service
        .review_change(
            vec![PluginChange::RemoveOverride {
                target: target.clone(),
            }],
            vec![],
        )
        .unwrap();
    external.service.apply_reviewed_change(&remove).unwrap();
    assert_eq!(
        external.checksum(&target).rows[0].cells[1],
        original.rows[0].cells[1]
    );
    println!(
        "external command exact target=example.checksum/calculate actual={CHECKSUM}/fingerprint marker verified; removal restored official output"
    );
}

#[test]
#[ignore = "requires independently built SDK-only packages"]
fn one_sided_package_conflict_is_reviewed_in_both_enable_orders() {
    let external = External::new();
    let stored = external.install_external("independent-stored-zip", STORED);
    let checksum = external.install_external("independent-checksum-marker", CHECKSUM);
    assert!(stored.manifest.conflicts.is_empty());
    assert_eq!(checksum.manifest.conflicts, [STORED]);
    external.enable(
        STORED,
        vec![Capability::ArchiveInputRead, Capability::ArchiveOutputWrite],
    );
    let enable_checksum = vec![
        PluginChange::Grant {
            plugin_id: CHECKSUM.into(),
            granted: vec![Capability::SelectedFilesRead],
        },
        PluginChange::SetEnabled {
            plugin_id: CHECKSUM.into(),
            enabled: true,
        },
    ];
    assert!(
        external
            .service
            .review_change(enable_checksum.clone(), vec![])
            .is_err()
    );
    let review = external
        .service
        .review_change(enable_checksum, vec![STORED.into()])
        .unwrap();
    assert_eq!(review.disable_plugins(), [STORED]);
    external.service.apply_reviewed_change(&review).unwrap();
    let enable_stored = vec![PluginChange::SetEnabled {
        plugin_id: STORED.into(),
        enabled: true,
    }];
    assert!(
        external
            .service
            .review_change(enable_stored.clone(), vec![])
            .is_err()
    );
    let reverse = external
        .service
        .review_change(enable_stored, vec![CHECKSUM.into()])
        .unwrap();
    let registry = external.service.apply_reviewed_change(&reverse).unwrap();
    assert!(
        registry
            .installed
            .iter()
            .find(|plugin| plugin.manifest.id == STORED)
            .unwrap()
            .enabled
    );
    assert!(
        !registry
            .installed
            .iter()
            .find(|plugin| plugin.manifest.id == CHECKSUM)
            .unwrap()
            .enabled
    );
    assert!(
        registry
            .installed
            .iter()
            .find(|plugin| plugin.manifest.id == CHECKSUM)
            .unwrap()
            .granted
            .contains(&Capability::SelectedFilesRead)
    );
    assert!(external.service.archive_encoder().is_err());
    println!("external one-sided conflicts checked in both orders with explicit disable plans");
}

#[test]
#[ignore = "requires the independent Stored ZIP developer-probe package"]
fn guest_cannot_recover_from_invalid_token_or_skip_input_and_commit_an_empty_zip() {
    for probe in ["token-probe", "unconsumed-probe"] {
        let external = External::new();
        external.install_external("independent-stored-zip-probes", STORED);
        external.enable(
            STORED,
            vec![Capability::ArchiveInputRead, Capability::ArchiveOutputWrite],
        );
        let review = external
            .service
            .review_change(
                vec![PluginChange::SelectZipProvider {
                    contribution: Some(contribution(
                        ContributionKind::ArchiveEncoder,
                        STORED,
                        probe,
                    )),
                }],
                vec![],
            )
            .unwrap();
        external.service.apply_reviewed_change(&review).unwrap();
        let source = external.directory.path().join("approved.txt");
        let output = external.directory.path().join(format!("{probe}.zip"));
        std::fs::write(&source, b"approved non-empty input").unwrap();
        let plan = prepare_operation(
            FileOperation::Compress {
                sources: vec![source.clone()],
                output: output.clone(),
            },
            ConflictStrategy::Abort,
        )
        .unwrap()
        .confirm();
        let encoder = external.service.archive_encoder().unwrap();
        let result = execute_recorded_operation_with_archive(
            &external.service.store,
            &plan,
            &aether_platform::NativeAtomicFs,
            &aether_platform::NativeTrash,
            &OperationContext::default(),
            "manual",
            probe,
            &encoder,
        )
        .unwrap();
        assert_eq!(
            result.state,
            TaskState::Failed,
            "{probe}: {:?}",
            result.effects
        );
        assert!(!output.exists(), "{probe} committed an unauthorized output");
        assert_eq!(std::fs::read(&source).unwrap(), b"approved non-empty input");
        assert!(
            !std::fs::read_dir(external.directory.path())
                .unwrap()
                .any(|entry| {
                    entry
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".aether-stage")
                }),
            "{probe} retained its private stage"
        );
        println!(
            "external probe {probe}: task={:?} output_absent={} source_preserved=true errors={:?}",
            result.state,
            !output.exists(),
            result
                .effects
                .iter()
                .map(|effect| &effect.error)
                .collect::<Vec<_>>()
        );
    }
}

#[test]
#[ignore = "requires original and updated independent Stored ZIP packages"]
fn external_update_rollback_and_uninstall_revoke_old_identity_and_keep_completed_files() {
    let external = External::new();
    let original = external.install_external("independent-stored-zip", STORED);
    let authorize = || {
        let review = external
            .service
            .review_change(
                vec![
                    PluginChange::Grant {
                        plugin_id: STORED.into(),
                        granted: vec![Capability::ArchiveInputRead, Capability::ArchiveOutputWrite],
                    },
                    PluginChange::SetEnabled {
                        plugin_id: STORED.into(),
                        enabled: true,
                    },
                    PluginChange::SelectZipProvider {
                        contribution: Some(stored_ref()),
                    },
                ],
                vec![],
            )
            .unwrap();
        external.service.apply_reviewed_change(&review).unwrap();
    };
    authorize();
    let stale = external.service.archive_encoder().unwrap();
    let updated = external.install_external("independent-stored-zip-probes", STORED);
    assert_eq!(updated.manifest.version, "0.1.1");
    assert_ne!(updated.sha256, original.sha256);
    assert!(stale.check_authorization().is_err());
    assert!(
        external.service.archive_encoder().is_err(),
        "an update must not retain grants or silently select the new hash"
    );
    authorize();
    let source = external.directory.path().join("updated-input.txt");
    let output = external.directory.path().join("updated-output.zip");
    std::fs::write(&source, b"updated third-party normal encoder").unwrap();
    let plan = prepare_operation(
        FileOperation::Compress {
            sources: vec![source],
            output: output.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let encoder = external.service.archive_encoder().unwrap();
    let result = execute_recorded_operation_with_archive(
        &external.service.store,
        &plan,
        &aether_platform::NativeAtomicFs,
        &aether_platform::NativeTrash,
        &OperationContext::default(),
        "ai",
        "External updated ZIP",
        &encoder,
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded, "{:?}", result.effects);
    let mut archive = zip::ZipArchive::new(File::open(&output).unwrap()).unwrap();
    let mut actual = String::new();
    let mut file = archive.by_name("updated-input.txt").unwrap();
    assert_eq!(file.compression(), zip::CompressionMethod::Stored);
    file.read_to_string(&mut actual).unwrap();
    assert_eq!(actual, "updated third-party normal encoder");
    let history = external
        .service
        .store
        .history_session(plan.id())
        .unwrap()
        .unwrap();
    assert_eq!(history.source, "ai");
    assert_eq!(history.plugin_provenance.unwrap().version, "0.1.1");
    let review = external
        .service
        .review_change(
            vec![PluginChange::Rollback {
                plugin_id: STORED.into(),
            }],
            vec![],
        )
        .unwrap();
    let registry = external.service.apply_reviewed_change(&review).unwrap();
    let restored = registry
        .installed
        .iter()
        .find(|plugin| plugin.manifest.id == STORED)
        .unwrap();
    assert_eq!(restored.manifest.version, "0.1.0");
    assert_eq!(restored.package_hash, original.sha256);
    assert!(!restored.enabled);
    assert!(restored.granted.is_empty());
    assert!(encoder.check_authorization().is_err());
    assert!(external.service.archive_encoder().is_err());
    let review = external
        .service
        .review_change(
            vec![PluginChange::Uninstall {
                plugin_id: STORED.into(),
            }],
            vec![],
        )
        .unwrap();
    let registry = external.service.apply_reviewed_change(&review).unwrap();
    assert!(registry.installed.is_empty());
    assert!(!external.service.component(&original.sha256).exists());
    assert!(!external.service.component(&updated.sha256).exists());
    assert!(
        output.is_file(),
        "uninstall cannot delete the completed user archive"
    );
    println!(
        "external lifecycle 0.1.0→0.1.1 normal encoder succeeded→rollback cleared authority→uninstall removed packages; AI provenance and completed output retained"
    );
}
