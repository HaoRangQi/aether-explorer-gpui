//! 两个官方入口共享 handler；验证精确路由、实际执行者的权限和撤回边界。
use std::{fs, path::PathBuf, sync::Arc};

use aether_core::{
    AppErrorKind, FileEntry, Location, OperationContext, Store,
    plugins::{PluginChange, PluginChangePlan, PluginSource},
};
use aether_plugin_protocol::{ContributionKind, ContributionRef, ipc::TableUpdate};
use aether_plugin_runtime::{
    installation::PluginService,
    invocation::{FileGrant, Invocation},
};

const OFFICIAL: &str = "example.data-preview";
const EXTERNAL: &str = "cleanroom.metadata-overrides";
const CSV: &str = "name,value\n甲,\"red,blue\"\n";

fn target(kind: ContributionKind, id: &str) -> ContributionRef {
    ContributionRef {
        kind,
        plugin_id: OFFICIAL.into(),
        contribution_id: id.into(),
    }
}

fn bind(target: &ContributionRef, id: &str) -> PluginChange {
    PluginChange::BindOverride {
        target: target.clone(),
        replacement: ContributionRef {
            kind: target.kind,
            plugin_id: EXTERNAL.into(),
            contribution_id: id.into(),
        },
    }
}

fn enabled(enabled: bool) -> PluginChange {
    PluginChange::SetEnabled {
        plugin_id: EXTERNAL.into(),
        enabled,
    }
}

fn unbind(target: &ContributionRef) -> PluginChange {
    PluginChange::RemoveOverride {
        target: target.clone(),
    }
}

struct Fixture {
    profile: tempfile::TempDir,
    service: PluginService,
    external: Vec<u8>,
}

impl Fixture {
    fn new() -> Self {
        let profile = tempfile::tempdir().unwrap();
        let store = Arc::new(Store::open(profile.path().join("profile.sqlite3")).unwrap());
        let service = PluginService::new(
            store,
            profile.path().join("plugins"),
            env!("CARGO_BIN_EXE_aether-plugin-host").into(),
        );
        let directory = PathBuf::from(
            std::env::var_os("AETHER_OFFICIAL_PLUGIN_DIR").expect("set AETHER_OFFICIAL_PLUGIN_DIR"),
        );
        let official = fs::read(directory.join("data-preview.aether-plugin")).unwrap();
        let external = fs::read(
            std::env::var_os("AETHER_OVERRIDE_PLUGIN_PACKAGE")
                .expect("set AETHER_OVERRIDE_PLUGIN_PACKAGE"),
        )
        .unwrap();
        fs::write(profile.path().join("数据.csv"), CSV).unwrap();
        let fixture = Self {
            profile,
            service,
            external,
        };
        fixture.install(&official, PluginSource::Official);
        fixture.install(&fixture.external, PluginSource::Local);
        fixture
    }

    fn install(&self, bytes: &[u8], source: PluginSource) {
        let review = self.service.review_install_enabled(bytes, source).unwrap();
        let registry = self.service.install_reviewed(&review).unwrap();
        assert!(registry.overrides.is_empty());
    }

    fn review(&self, action: PluginChange) -> PluginChangePlan {
        self.service.review_change(vec![action], vec![]).unwrap()
    }

    fn apply(&self, action: PluginChange) {
        self.service
            .apply_reviewed_change(&self.review(action))
            .unwrap();
    }

    fn request(&self, target: &ContributionRef) -> Invocation {
        let dir = self.profile.path();
        let entry = FileEntry::from_path(&dir.join("数据.csv")).unwrap();
        let grant = FileGrant::from_entry(&entry, &Location::Local(dir.into())).unwrap();
        self.service
            .invocation_contribution(target, vec![grant], "external-pane".into(), 1)
            .unwrap()
    }

    fn run(&self, request: Invocation) -> aether_core::Result<TableUpdate> {
        self.service.run(request, &OperationContext::default())
    }

    fn assert_csv(&self, target: &ContributionRef) {
        let request = self.request(target);
        assert_eq!(request.plugin_id, OFFICIAL);
        assert_eq!(request.handler, "preview");
        assert!(request.read_allowed);
        let table = self.run(request).unwrap();
        assert!(table.complete);
        assert_eq!(table.rows.len(), 1);
        assert_eq!(table.rows[0].cells, ["甲", "red,blue"]);
    }

    fn assert_metadata(&self, target: &ContributionRef, expected_id: &str) {
        let registry = self.service.store.load_code_plugins().unwrap();
        let actual = registry
            .effective_contribution(target)
            .unwrap()
            .contribution;
        assert_eq!(actual.kind, target.kind);
        assert_eq!(actual.contribution_id, expected_id);
        let request = self.request(target);
        assert_eq!(request.plugin_id, EXTERNAL);
        assert_eq!(request.handler, "metadata");
        assert!(!request.read_allowed);
        let table = self.run(request).unwrap();
        assert!(table.complete);
        assert_eq!(table.title, "Selection metadata");
        assert_eq!(table.rows.len(), 1);
        assert_eq!(
            table.rows[0].cells,
            ["数据.csv".to_owned(), CSV.len().to_string()]
        );
    }

    fn assert_stale(&self, request: Invocation) {
        let error = self.run(request).unwrap_err();
        assert_eq!(error.kind, AppErrorKind::SourceChanged);
    }
}

#[test]
#[ignore = "run fixtures/metadata-probe/run_overrides.py with the official data-preview package"]
fn command_and_preview_with_a_shared_handler_can_be_replaced_and_removed_independently() {
    let f = Fixture::new();
    let command = target(ContributionKind::Command, "preview-data");
    let preview = target(ContributionKind::Preview, "data-table");
    let review = f.review(bind(&command, "describe"));
    assert_eq!(review.override_changes().len(), 1);
    assert_eq!(review.override_changes()[0].target, command);
    f.assert_csv(&command);
    f.assert_csv(&preview);

    f.service.apply_reviewed_change(&review).unwrap();
    f.assert_metadata(&command, "describe");
    f.assert_csv(&preview);
    f.apply(bind(&preview, "card"));
    f.assert_metadata(&command, "describe");
    f.assert_metadata(&preview, "card");
    f.apply(unbind(&command));
    f.assert_csv(&command);
    f.assert_metadata(&preview, "card");
    f.apply(unbind(&preview));
    f.assert_csv(&preview);

    // 从官方入口进入故意读取文件的第三方组件，不能继承官方读取权。
    f.apply(bind(&command, "probe-read"));
    let denied = f.request(&command);
    assert_eq!(denied.handler, "probe-read");
    assert!(!denied.read_allowed);
    let error = f.run(denied).unwrap_err();
    assert_eq!(error.kind, AppErrorKind::PermissionDenied);
    f.assert_csv(&preview);
}

#[test]
#[ignore = "run fixtures/metadata-probe/run_overrides.py with the official data-preview package"]
fn old_requests_and_revoked_bindings_do_not_survive_reenable_or_identical_reinstall() {
    let f = Fixture::new();
    let preview = target(ContributionKind::Preview, "data-table");
    f.apply(bind(&preview, "card"));
    f.assert_metadata(&preview, "card");
    let queued = f.request(&preview);
    let before_disable = f.request(&preview);
    f.apply(enabled(false));
    f.assert_stale(queued);
    // 停用只挂起未解除的关系；确认恢复前仍走原入口。
    let resume = f.review(enabled(true));
    assert_eq!(resume.override_changes().len(), 1);
    assert!(resume.override_changes()[0].after_active);
    f.assert_csv(&preview);
    f.service.apply_reviewed_change(&resume).unwrap();
    f.assert_stale(before_disable);
    f.assert_metadata(&preview, "card");

    f.apply(unbind(&preview));
    f.apply(enabled(false));
    f.apply(enabled(true));
    f.assert_csv(&preview);

    f.apply(bind(&preview, "card"));
    let before_reinstall = f.request(&preview);
    assert_eq!(before_reinstall.plugin_id, EXTERNAL);
    f.install(&f.external, PluginSource::Local);
    f.assert_stale(before_reinstall);
    f.assert_csv(&preview);
}
