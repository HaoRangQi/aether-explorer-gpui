#![cfg(unix)]

use std::{
    io::{Cursor, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

use aether_core::{
    AppErrorKind, FileEntry, Location, OperationContext, Store, plugins::PluginSource,
};
use aether_plugin_protocol::{Capability, PluginManifest, package::PluginBundle};
use aether_plugin_runtime::{
    installation::PluginService,
    invocation::{FileGrant, Invocation},
};
use serde_json::json;

const PLUGIN_ID: &str = "example.lifecycle";

struct Fixture {
    directory: tempfile::TempDir,
    service: Arc<PluginService>,
    hash: String,
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let helper = directory.path().join("controlled-host.sh");
        let script = r#"#!/bin/sh
IFS= read -r hello || exit 0
prefix=${hello%%,\"sequence\":*}
emit() {
    printf '%s,"sequence":%s,"message":{"direction":"plugin","payload":%s}}\n' "$prefix" "$1" "$2"
}
if [ -f '@ROOT@/fail-startup' ]; then
    emit 1 '{"kind":"failed","requestId":1,"code":"failed","message":"Activation failed"}'
    exit 0
fi
if [ -f '@ROOT@/revoke-on-startup' ]; then
    : > '@ROOT@/startup-revoked'
fi
if [ -f '@ROOT@/hold-startup' ]; then
    : > '@ROOT@/startup-waiting'
    while [ -f '@ROOT@/hold-startup' ]; do /bin/sleep 0.01; done
fi
emit 1 '{"kind":"ready"}'
IFS= read -r request || exit 0
case "$request" in *'"kind":"shutdown"'*) exit 0;; esac
: > '@ROOT@/invoked'
if [ -f '@ROOT@/hold-event' ]; then
    : > '@ROOT@/event-waiting'
    while [ ! -f '@ROOT@/release-event' ]; do /bin/sleep 0.01; done
    : > '@ROOT@/event-revoked'
fi
emit 2 '{"kind":"progress","requestId":1,"phase":"Computing","completed":0,"total":1}'
emit 3 '{"kind":"table_update","title":"Result","columns":[{"id":"value","title":"Value"}],"offset":0,"rows":[{"id":"row","cells":["done"]}],"complete":true}'
emit 4 '{"kind":"completed","requestId":1}'
IFS= read -r request || exit 0
if [ -f '@ROOT@/hold-shutdown' ]; then
    : > '@ROOT@/shutdown-waiting'
    while [ -f '@ROOT@/hold-shutdown' ]; do /bin/sleep 0.01; done
fi
"#;
        std::fs::write(
            &helper,
            script.replace("@ROOT@", directory.path().to_str().unwrap()),
        )
        .unwrap();
        std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
        let store = Arc::new(Store::open(directory.path().join("profile.sqlite3")).unwrap());
        let service = Arc::new(PluginService::new(
            store,
            directory.path().join("plugins"),
            helper,
        ));
        let manifest = PluginManifest::parse_json(
            &serde_json::to_vec(&json!({
                "manifestVersion": 1,
                "id": PLUGIN_ID,
                "name": "Lifecycle fixture",
                "description": "Controlled lifecycle test",
                "version": "1.0.0",
                "apiVersion": "0.1.0",
                "capabilities": ["selected-files.read"],
                "contributes": {
                    "commands": [{"id":"run","title":"Run","handler":"run"}],
                    "previews": [{"id":"view","name":"View","handler":"run","extensions":["txt"]}]
                }
            }))
            .unwrap(),
        )
        .unwrap();
        let bytes = pack(&manifest);
        let hash = PluginBundle::parse(&bytes).unwrap().sha256;
        service.install(&bytes, PluginSource::Local).unwrap();
        service
            .change(|registry| {
                registry.grant(PLUGIN_ID, vec![Capability::SelectedFilesRead])?;
                registry.set_enabled(PLUGIN_ID, true)
            })
            .unwrap();
        Self {
            directory,
            service,
            hash,
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.directory.path().join(name)
    }

    fn invocation(&self) -> Invocation {
        let path = self.path("selected.txt");
        std::fs::write(&path, b"selected data").unwrap();
        let entry = FileEntry::from_path(&path).unwrap();
        let grant =
            FileGrant::from_entry(&entry, &Location::Local(self.directory.path().into())).unwrap();
        self.service
            .invocation(PLUGIN_ID, "run", vec![grant], "pane-1".into(), 1)
            .unwrap()
    }
}

fn pack(manifest: &PluginManifest) -> Vec<u8> {
    pack_with_selection(manifest, None)
}

fn pack_with_selection(manifest: &PluginManifest, rules: Option<&[u8]>) -> Vec<u8> {
    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    archive
        .start_file(
            "aether-plugin.json",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
    archive
        .write_all(&serde_json::to_vec(manifest).unwrap())
        .unwrap();
    archive
        .start_file("plugin.wasm", zip::write::SimpleFileOptions::default())
        .unwrap();
    archive.write_all(b"\0asm\x0d\0\x01\0").unwrap();
    if let Some(bytes) = rules {
        archive
            .start_file(
                "assets/aether-selection.json",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
        archive.write_all(bytes).unwrap();
    }
    archive.finish().unwrap().into_inner()
}

#[test]
fn verified_selection_is_rechecked_on_request_and_dispatch_even_after_restart() {
    let f = Fixture::new();
    let old = f.invocation();
    let mut manifest = f.service.store.load_code_plugins().unwrap().installed[0]
        .manifest
        .clone();
    manifest.version = "1.1.0".into();
    let package = pack_with_selection(
        &manifest,
        Some(br#"{"schemaVersion":1,"commands":[{"id":"run","maxFiles":1,"extensions":["csv"]}]}"#),
    );
    let review = f
        .service
        .review_install_enabled(&package, PluginSource::Local)
        .unwrap();
    f.service.install_reviewed(&review).unwrap();
    let service = PluginService::new(
        f.service.store.clone(),
        f.path("plugins"),
        f.path("controlled-host.sh"),
    );
    let grant = |name| {
        let path = f.path(name);
        std::fs::write(&path, b"data").unwrap();
        FileGrant::from_entry(
            &FileEntry::from_path(&path).unwrap(),
            &Location::Local(f.directory.path().into()),
        )
        .unwrap()
    };
    let request = |files| service.invocation(PLUGIN_ID, "run", files, "pane".into(), 1);
    for files in [old.files, vec![grant("a.csv"), grant("b.csv")]] {
        assert_eq!(
            request(files)
                .err()
                .expect("selection must be rejected before dispatch")
                .kind,
            AppErrorKind::Unsupported
        );
    }
    let mut accepted = request(vec![grant("A.CSV")]).unwrap();
    accepted.files = vec![grant("changed.txt")];
    assert_eq!(
        service
            .run(accepted, &OperationContext::default())
            .unwrap_err()
            .kind,
        AppErrorKind::Unsupported
    );
    assert!(!f.path("invoked").exists());
    let accepted = request(vec![grant("B.CSV")]).unwrap();
    assert!(
        service
            .run(accepted, &OperationContext::default())
            .unwrap()
            .complete
    );
}

#[test]
fn a_replacement_can_only_narrow_the_requested_command_selection() {
    use aether_plugin_protocol::{ContributionKind, ContributionRef};
    let f = Fixture::new();
    let mut base = f.service.store.load_code_plugins().unwrap().installed[0]
        .manifest
        .clone();
    let target = ContributionRef {
        kind: ContributionKind::Command,
        plugin_id: base.id.clone(),
        contribution_id: "run".into(),
    };
    let replacement = ContributionRef {
        plugin_id: "example.replacement".into(),
        ..target.clone()
    };
    base.version = "1.1.0".into();
    let mut provider = base.clone();
    provider.id = replacement.plugin_id.clone();
    provider.manifest_version = 2;
    provider.contributes.commands[0]
        .replaces
        .push(target.clone());
    for (manifest, rule) in [(&base, "csv"), (&provider, "json")] {
        let doc = serde_json::to_vec(
            &json!({"schemaVersion":1,"commands":[{"id":"run","extensions":[rule,"txt"]}]}),
        )
        .unwrap();
        let plan = f
            .service
            .review_install_enabled(
                &pack_with_selection(manifest, Some(&doc)),
                PluginSource::Local,
            )
            .unwrap();
        f.service.install_reviewed(&plan).unwrap();
    }
    f.service
        .change(|registry| registry.bind_override(&target, &replacement))
        .unwrap();
    for name in ["original.csv", "replacement.json"] {
        let path = f.path(name);
        std::fs::write(&path, b"content").unwrap();
        let grant = FileGrant::from_entry(
            &FileEntry::from_path(&path).unwrap(),
            &Location::Local(f.directory.path().into()),
        )
        .unwrap();
        let result = f
            .service
            .invocation_contribution(&target, vec![grant], "pane".into(), 1);
        assert_eq!(result.err().unwrap().kind, AppErrorKind::Unsupported);
    }
    assert_eq!(f.invocation().plugin_id, replacement.plugin_id);
}

fn wait_for(path: &Path, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while !path.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    path.exists()
}

#[test]
fn reviewed_change_rejects_a_stale_confirmation_without_disabling_the_plugin() {
    use aether_core::plugins::PluginChange;
    let fixture = Fixture::new();
    let plan = fixture
        .service
        .review_change(
            vec![PluginChange::SetEnabled {
                plugin_id: PLUGIN_ID.into(),
                enabled: false,
            }],
            Vec::new(),
        )
        .unwrap();
    fixture
        .service
        .change(|registry| registry.grant(PLUGIN_ID, vec![Capability::SelectedFilesRead]))
        .unwrap();
    let error = fixture.service.apply_reviewed_change(&plan).unwrap_err();
    assert_eq!(error.kind, AppErrorKind::Conflict);
    assert!(fixture.service.store.load_code_plugins().unwrap().installed[0].enabled);
}

#[test]
fn official_bulk_disable_revokes_a_running_call_through_the_existing_owner() {
    let fixture = Fixture::new();
    fixture
        .service
        .change(|registry| {
            registry.installed[0].source = PluginSource::Official;
            Ok(())
        })
        .unwrap();
    let service = fixture.service.clone();
    let context = OperationContext {
        progress: Some(Arc::new(move |_| {
            let plan = service.review_official_plugins(false).unwrap();
            service.apply_official_plugins(&plan).unwrap();
        })),
        ..Default::default()
    };
    let result = fixture.service.run(fixture.invocation(), &context);
    assert_eq!(result.unwrap_err().kind, AppErrorKind::Cancelled);
    let code = fixture.service.store.load_code_plugins().unwrap();
    assert!(!code.installed[0].enabled && code.installed[0].granted.is_empty());
    assert!(fixture.service.component(&fixture.hash).is_file());
}

#[test]
fn official_bulk_install_is_reviewed_and_activation_failure_keeps_both_stores_unchanged() {
    let fixture = Fixture::new();
    let store = &fixture.service.store;
    let before = store.load_code_plugins().unwrap();
    let settings = store.load_settings().unwrap();
    let mut manifest = before.installed[0].manifest.clone();
    manifest.id = "official.bulk-first-run".into();
    let catalog = aether_core::plugins::OfficialPluginCatalog::default();
    let bytes = vec![pack(&manifest)];
    let prepared = fixture
        .service
        .review_official_installations(&catalog, &bytes)
        .unwrap();
    assert_eq!(store.load_code_plugins().unwrap(), before);
    assert_eq!(store.load_settings().unwrap().values, settings.values);
    assert!(
        !fixture
            .service
            .component(&PluginBundle::parse(&bytes[0]).unwrap().sha256)
            .exists()
    );
    std::fs::write(fixture.path("fail-startup"), b"").unwrap();
    assert!(
        fixture
            .service
            .apply_official_installations(&prepared)
            .is_err()
    );
    assert_eq!(store.load_code_plugins().unwrap(), before);
    assert_eq!(store.load_settings().unwrap().values, settings.values);
    std::fs::remove_file(fixture.path("fail-startup")).unwrap();
    let (saved, _) = fixture
        .service
        .apply_official_installations(&prepared)
        .unwrap();
    assert_eq!(saved.installed.len(), 2);
    assert_eq!(saved.installed[0], before.installed[0]);
    assert!(saved.installed[1].enabled);
    assert_eq!(saved.installed[1].granted, manifest.capabilities);
    assert!(
        fixture
            .service
            .apply_official_installations(&prepared)
            .is_err()
    );
}

#[test]
fn official_bulk_install_rejects_stale_settings_and_preserves_local_package_provenance() {
    let fixture = Fixture::new();
    let store = &fixture.service.store;
    let before = store.load_code_plugins().unwrap();
    let catalog = aether_core::plugins::OfficialPluginCatalog::default();
    assert!(
        fixture
            .service
            .review_official_installations(&catalog, &[pack(&before.installed[0].manifest)])
            .is_err()
    );
    let mut manifest = before.installed[0].manifest.clone();
    manifest.id = "official.bulk-stale".into();
    let bytes = pack(&manifest);
    let hash = PluginBundle::parse(&bytes).unwrap().sha256;
    let prepared = fixture
        .service
        .review_official_installations(&catalog, &[bytes])
        .unwrap();
    let settings = store.load_settings().unwrap();
    let settings = store.save_settings(&settings, settings.revision).unwrap();
    assert_eq!(
        fixture
            .service
            .apply_official_installations(&prepared)
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    assert_eq!(store.load_code_plugins().unwrap(), before);
    assert_eq!(store.load_settings().unwrap().revision, settings.revision);
    assert!(!fixture.service.component(&hash).exists());
}

#[test]
fn reviewed_install_enables_only_after_confirming_exact_permissions_and_conflicts() {
    let fixture = Fixture::new();
    let before = fixture.service.store.load_code_plugins().unwrap();
    let mut manifest = before.installed[0].manifest.clone();
    manifest.id = "local.installed-enabled".into();
    manifest.manifest_version = 2;
    manifest.conflicts = vec![PLUGIN_ID.into()];
    let prepared = fixture
        .service
        .review_install_enabled(&pack(&manifest), PluginSource::Local)
        .unwrap();
    assert_eq!(fixture.service.store.load_code_plugins().unwrap(), before);
    assert_eq!(prepared.plan().disable_plugins(), &[PLUGIN_ID]);
    let registry = fixture.service.install_reviewed(&prepared).unwrap();
    let installed = registry
        .installed
        .iter()
        .find(|p| p.manifest.id == manifest.id)
        .unwrap();
    assert!(installed.enabled);
    assert_eq!(installed.granted, manifest.capabilities);
    assert!(!registry.installed[0].enabled);
    assert!(fixture.service.install_reviewed(&prepared).is_err());
}

#[test]
fn reviewed_install_does_not_replace_a_package_after_the_review_becomes_stale() {
    let fixture = Fixture::new();
    let mut manifest = fixture.service.store.load_code_plugins().unwrap().installed[0]
        .manifest
        .clone();
    manifest.version = "2.0.0".into();
    let prepared = fixture
        .service
        .review_install(&pack(&manifest), PluginSource::Local)
        .unwrap();
    fixture
        .service
        .change(|registry| registry.grant(PLUGIN_ID, vec![Capability::SelectedFilesRead]))
        .unwrap();
    let error = fixture.service.install_reviewed(&prepared).unwrap_err();
    assert_eq!(error.kind, AppErrorKind::Conflict);
    let registry = fixture.service.store.load_code_plugins().unwrap();
    assert_eq!(registry.installed[0].manifest.version, "1.0.0");
    assert!(registry.installed[0].enabled);
}

#[test]
fn generic_reviewed_install_cannot_skip_package_validation() {
    use aether_core::plugins::PluginChange;
    let fixture = Fixture::new();
    let package = fixture.service.store.load_code_plugins().unwrap().installed[0].clone();
    assert!(
        fixture
            .service
            .review_change(
                vec![PluginChange::Install {
                    manifest: package.manifest,
                    package_hash: package.package_hash,
                    source: PluginSource::Local,
                }],
                vec![]
            )
            .is_err()
    );
}

#[test]
fn precise_override_cancels_only_the_replaced_running_contribution() {
    override_during_invocation(false);
}

#[test]
fn precise_command_override_preserves_a_running_preview_with_the_same_handler() {
    override_during_invocation(true);
}

fn override_during_invocation(preview: bool) {
    use aether_core::plugins::PluginChange;
    use aether_plugin_protocol::{ContributionKind, ContributionRef};
    let fixture = Fixture::new();
    let bytes = serde_json::to_vec(&json!({
        "manifestVersion":2,"id":"example.replacement","name":"Replacement",
        "description":"Exact command replacement","version":"1.0.0","apiVersion":"0.1.0",
        "capabilities":["selected-files.read"],
        "contributes":{"commands":[{"id":"better","title":"Better","handler":"run",
            "replaces":[{"kind":"command","pluginId":PLUGIN_ID,"contributionId":"run"}]}]}
    }))
    .unwrap();
    let replacement = PluginManifest::parse_json(&bytes).unwrap();
    fixture
        .service
        .install(&pack(&replacement), PluginSource::Local)
        .unwrap();
    let target = ContributionRef {
        kind: ContributionKind::Command,
        plugin_id: PLUGIN_ID.into(),
        contribution_id: "run".into(),
    };
    let effective = ContributionRef {
        kind: ContributionKind::Command,
        plugin_id: replacement.id.clone(),
        contribution_id: "better".into(),
    };
    std::fs::write(fixture.path("hold-event"), b"").unwrap();
    let invocation = if preview {
        fixture
            .service
            .invocation_contribution(
                &ContributionRef {
                    kind: ContributionKind::Preview,
                    plugin_id: PLUGIN_ID.into(),
                    contribution_id: "view".into(),
                },
                fixture.invocation().files,
                "pane-1".into(),
                1,
            )
            .unwrap()
    } else {
        fixture.invocation()
    };
    let service = fixture.service.clone();
    let context = OperationContext::default();
    let worker_context = context.clone();
    let task = thread::spawn(move || service.run(invocation, &worker_context));
    assert!(wait_for(
        &fixture.path("event-waiting"),
        Duration::from_secs(5)
    ));
    let plan = fixture
        .service
        .review_change(
            vec![
                PluginChange::Grant {
                    plugin_id: replacement.id.clone(),
                    granted: vec![Capability::SelectedFilesRead],
                },
                PluginChange::SetEnabled {
                    plugin_id: replacement.id.clone(),
                    enabled: true,
                },
                PluginChange::BindOverride {
                    target,
                    replacement: effective,
                },
            ],
            Vec::new(),
        )
        .unwrap();
    let registry = fixture.service.apply_reviewed_change(&plan).unwrap();
    assert!(
        registry
            .installed
            .iter()
            .find(|package| package.manifest.id == PLUGIN_ID)
            .unwrap()
            .enabled
    );
    assert_eq!(context.cancel.is_cancelled(), !preview);
    if preview {
        std::fs::write(fixture.path("release-event"), b"").unwrap();
        assert_eq!(task.join().unwrap().unwrap().rows.len(), 1);
    } else {
        assert!(matches!(
            task.join().unwrap().unwrap_err().kind,
            AppErrorKind::Cancelled | AppErrorKind::PermissionDenied
        ));
    }
}

#[test]
fn uninstall_while_running_collects_package_after_the_worker_releases_it() {
    let fixture = Fixture::new();
    let mut other_manifest = fixture.service.store.load_code_plugins().unwrap().installed[0]
        .manifest
        .clone();
    other_manifest.id = "example.other".into();
    let other_bytes = pack(&other_manifest);
    let other_hash = PluginBundle::parse(&other_bytes).unwrap().sha256;
    fixture
        .service
        .install(&other_bytes, PluginSource::Local)
        .unwrap();
    let service = fixture.service.clone();
    let component = service.component(&fixture.hash);
    let in_progress_component = component.clone();
    let context = OperationContext {
        progress: Some(Arc::new(move |_| {
            service
                .change(|registry| registry.uninstall(PLUGIN_ID))
                .unwrap();
            assert!(
                in_progress_component.exists(),
                "running package must stay until cleanup"
            );
        })),
        ..Default::default()
    };
    let result = fixture.service.run(fixture.invocation(), &context);
    assert_eq!(result.unwrap_err().kind, AppErrorKind::Cancelled);
    assert!(
        !component.exists(),
        "deferred package GC never resumed after the run ended"
    );
    assert!(
        fixture.service.component(&other_hash).exists(),
        "GC removed another installed package"
    );
}

#[test]
fn queued_selection_command_survives_official_menu_installation() {
    use aether_core::{menu_plugins, plugins::OfficialPluginCatalog};
    let fixture = Fixture::new();
    let invocation = fixture.invocation();
    let catalog = OfficialPluginCatalog {
        menus: vec![menu_plugins::bundled_package()],
        ..Default::default()
    };
    let prepared = fixture
        .service
        .review_official_installations(&catalog, &[])
        .unwrap();
    let (_, settings) = fixture
        .service
        .apply_official_installations(&prepared)
        .unwrap();
    assert!(menu_plugins::MenuRegistry::from_settings(&settings).uses_system_menu());
    let result = fixture
        .service
        .run(invocation, &OperationContext::default())
        .unwrap();
    assert_eq!(result.rows[0].cells, vec!["done"]);
}

#[test]
fn an_open_menu_cannot_accept_new_authority_for_the_same_contribution() {
    let fixture = Fixture::new();
    let shown = fixture.service.store.load_code_plugins().unwrap().revision;
    fixture.invocation().require_revision(shown).unwrap();
    for enabled in [false, true] {
        fixture
            .service
            .change(|registry| registry.set_enabled(PLUGIN_ID, enabled))
            .unwrap();
    }
    let error = fixture.invocation().require_revision(shown).unwrap_err();
    assert_eq!(error.kind, AppErrorKind::SourceChanged);
    assert!(!fixture.path("invoked").exists());
}

#[test]
fn queued_selection_command_stays_revoked_after_batch_disable_and_reenable() {
    let fixture = Fixture::new();
    let invocation = fixture.invocation();
    let selected = [PLUGIN_ID.to_owned()].into_iter().collect();
    for enabled in [false, true] {
        let plan = fixture
            .service
            .review_selected_plugins(enabled, &selected)
            .unwrap();
        let (code, _) = fixture.service.apply_official_plugins(&plan).unwrap();
        assert_eq!(code.installed[0].enabled, enabled);
    }
    let error = fixture
        .service
        .run(invocation, &OperationContext::default())
        .unwrap_err();
    assert_eq!(error.kind, AppErrorKind::SourceChanged);
    assert!(!fixture.path("invoked").exists());
}

#[test]
fn queued_invocation_does_not_regain_a_revoked_grant_after_reenable() {
    let fixture = Fixture::new();
    let invocation = fixture.invocation();
    fixture
        .service
        .change(|registry| registry.grant(PLUGIN_ID, vec![]))
        .unwrap();
    fixture
        .service
        .change(|registry| {
            registry.grant(PLUGIN_ID, vec![Capability::SelectedFilesRead])?;
            registry.set_enabled(PLUGIN_ID, true)
        })
        .unwrap();
    let result = fixture
        .service
        .run(invocation, &OperationContext::default());
    assert!(
        result.is_err(),
        "queued request revived after its grant was revoked"
    );
    assert!(
        !fixture.path("invoked").exists(),
        "stale request reached the helper"
    );
}

#[test]
fn command_is_not_dispatched_when_authorization_is_revoked_during_startup() {
    let fixture = Fixture::new();
    std::fs::write(fixture.path("revoke-on-startup"), b"").unwrap();
    let result = fixture.invocation().run(&OperationContext::default(), || {
        if fixture.path("startup-revoked").exists() {
            // 给已发送的旧请求足够的调度时间，固定接收 Ready 与授权复核之间的时序。
            let _ = wait_for(&fixture.path("invoked"), Duration::from_millis(300));
            Ok(false)
        } else {
            Ok(true)
        }
    });
    assert_eq!(result.unwrap_err().kind, AppErrorKind::PermissionDenied);
    assert!(
        !fixture.path("invoked").exists(),
        "revoked command was dispatched after Ready"
    );
}

#[test]
fn cancellation_interrupts_startup_before_the_full_handshake_timeout() {
    let fixture = Fixture::new();
    std::fs::write(fixture.path("hold-startup"), b"").unwrap();
    let invocation = fixture.invocation();
    let service = fixture.service.clone();
    let context = OperationContext::default();
    let cancel = context.cancel.clone();
    let (send, receive) = mpsc::channel();
    let worker = thread::spawn(move || send.send(service.run(invocation, &context)).unwrap());
    assert!(wait_for(
        &fixture.path("startup-waiting"),
        Duration::from_secs(2)
    ));
    cancel.cancel();
    let result = receive.recv_timeout(Duration::from_millis(500));
    std::fs::remove_file(fixture.path("hold-startup")).unwrap();
    worker.join().unwrap();
    let result = result.expect("cancellation waited for Ready instead of reaping the helper");
    assert_eq!(result.unwrap_err().kind, AppErrorKind::Cancelled);
}

#[test]
fn cancellation_during_shutdown_does_not_publish_a_successful_result() {
    let fixture = Fixture::new();
    std::fs::write(fixture.path("hold-shutdown"), b"").unwrap();
    let invocation = fixture.invocation();
    let service = fixture.service.clone();
    let context = OperationContext::default();
    let cancel = context.cancel.clone();
    let worker = thread::spawn(move || service.run(invocation, &context));
    assert!(wait_for(
        &fixture.path("shutdown-waiting"),
        Duration::from_secs(2)
    ));
    cancel.cancel();
    std::fs::remove_file(fixture.path("hold-shutdown")).unwrap();
    let result = worker.join().unwrap();
    assert_eq!(result.unwrap_err().kind, AppErrorKind::Cancelled);
}

#[test]
fn cancellation_during_unresponsive_shutdown_keeps_the_cancelled_outcome() {
    let fixture = Fixture::new();
    std::fs::write(fixture.path("hold-shutdown"), b"").unwrap();
    let invocation = fixture.invocation();
    let service = fixture.service.clone();
    let context = OperationContext::default();
    let cancel = context.cancel.clone();
    let worker = thread::spawn(move || service.run(invocation, &context));
    assert!(wait_for(
        &fixture.path("shutdown-waiting"),
        Duration::from_secs(2)
    ));
    cancel.cancel();
    let result = worker.join().unwrap();
    assert_eq!(
        result.unwrap_err().kind,
        AppErrorKind::Cancelled,
        "forced cleanup replaced cancellation with a timeout failure"
    );
}

#[test]
fn revoked_events_are_not_delivered_after_the_event_wait_returns() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let fixture = Fixture::new();
    std::fs::write(fixture.path("hold-event"), b"").unwrap();
    let delivered = Arc::new(AtomicUsize::new(0));
    let reports = delivered.clone();
    let context = OperationContext {
        progress: Some(Arc::new(move |_| {
            reports.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    };
    let result = fixture.invocation().run(&context, || {
        if fixture.path("event-waiting").exists() && !fixture.path("release-event").exists() {
            // 撤销标记只在本次复核返回后出现，固定 receive_event 内的竞态。
            std::fs::write(fixture.path("release-event"), b"").unwrap();
            Ok(true)
        } else {
            Ok(!fixture.path("event-revoked").exists())
        }
    });
    assert_eq!(result.unwrap_err().kind, AppErrorKind::PermissionDenied);
    assert_eq!(
        delivered.load(Ordering::SeqCst),
        0,
        "revoked progress reached the task owner"
    );
}

#[test]
fn failed_activation_reclaims_only_the_failed_candidate_package() {
    let fixture = Fixture::new();
    let before = fixture.service.store.load_code_plugins().unwrap();
    let mut manifest = before.installed[0].manifest.clone();
    manifest.version = "2.0.0".into();
    let bytes = pack(&manifest);
    let failed_hash = PluginBundle::parse(&bytes).unwrap().sha256;
    std::fs::write(fixture.path("fail-startup"), b"").unwrap();
    assert!(
        fixture
            .service
            .install(&bytes, PluginSource::Local)
            .is_err()
    );
    assert_eq!(fixture.service.store.load_code_plugins().unwrap(), before);
    assert!(
        fixture.service.component(&fixture.hash).exists(),
        "working version was removed"
    );
    assert!(
        !fixture.service.component(&failed_hash).exists(),
        "failed activation leaked optional package bytes"
    );
}

#[test]
fn successful_invocations_release_the_slot_and_keep_the_installed_component() {
    let fixture = Fixture::new();
    for _ in 0..2 {
        let result = fixture
            .service
            .run(fixture.invocation(), &OperationContext::default())
            .unwrap();
        assert_eq!(result.rows[0].cells, vec!["done"]);
        assert!(fixture.service.component(&fixture.hash).exists());
    }
}

#[test]
fn disabling_and_reenabling_a_running_plugin_cannot_revive_its_cancelled_task() {
    let fixture = Fixture::new();
    let service = fixture.service.clone();
    let context = OperationContext {
        progress: Some(Arc::new(move |_| {
            service
                .change(|registry| registry.set_enabled(PLUGIN_ID, false))
                .unwrap();
            service
                .change(|registry| registry.set_enabled(PLUGIN_ID, true))
                .unwrap();
        })),
        ..Default::default()
    };
    let result = fixture.service.run(fixture.invocation(), &context);
    assert_eq!(result.unwrap_err().kind, AppErrorKind::Cancelled);
    assert!(
        fixture.service.component(&fixture.hash).exists(),
        "disable removed an installed package"
    );
    let result = fixture
        .service
        .run(fixture.invocation(), &OperationContext::default())
        .unwrap();
    assert_eq!(result.rows.len(), 1, "newly authorized task did not run");
}

#[test]
fn pre_cancelled_task_does_not_launch_a_helper_and_releases_the_running_slot() {
    let fixture = Fixture::new();
    let context = OperationContext::default();
    context.cancel.cancel();
    let result = fixture.service.run(fixture.invocation(), &context);
    assert_eq!(result.unwrap_err().kind, AppErrorKind::Cancelled);
    assert!(!fixture.path("invoked").exists());
    assert!(
        fixture
            .service
            .run(fixture.invocation(), &OperationContext::default())
            .is_ok()
    );
}
