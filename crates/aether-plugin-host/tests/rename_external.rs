//! 仓库外编译的真实组件：宿主保留身份、撤权、确认、写盘与撤销。
use aether_core::{
    FileEntry, Location, OperationContext, Store, TaskState,
    history::undo_session,
    plans::{batch_state, execute_recorded_plan},
    plugins::PluginSource,
};
use aether_platform::{NativeAtomicFs, NativeTrash};
use aether_plugin_runtime::{
    installation::PluginService,
    invocation::{CommandOutput, FileGrant},
};
use std::{fs, sync::Arc};

const ID: &str = "example.batch-rename";

#[test]
#[ignore = "requires AETHER_RENAME_PACKAGE built outside the workspace"]
fn only_current_review_can_submit_then_history_is_independent_of_component() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(dir.path().join("profile.db")).unwrap());
    let service = PluginService::new(
        store.clone(),
        dir.path().join("plugins"),
        env!("CARGO_BIN_EXE_aether-plugin-host").into(),
    );
    let bytes = fs::read(std::env::var_os("AETHER_RENAME_PACKAGE").unwrap()).unwrap();
    let install = service
        .review_install_enabled(&bytes, PluginSource::Local)
        .unwrap();
    service.install_reviewed(&install).unwrap();
    let paths = ["旅行.txt", "b.csv", "sorted-skip"].map(|f| dir.path().join(f));
    for path in &paths {
        fs::write(path, b"unchanged").unwrap();
    }
    let mut browse_only = FileEntry::from_path(&paths[0]).unwrap();
    browse_only.capabilities.rename = false;
    let grant = FileGrant::from_entry(&browse_only, &Location::Local(dir.path().into())).unwrap();
    assert!(
        service
            .invocation(ID, "prefix", vec![grant], "pane".into(), 1)
            .is_err()
    );
    let request = || {
        let files = paths
            .iter()
            .map(|path| {
                FileGrant::from_entry(
                    &FileEntry::from_path(path).unwrap(),
                    &Location::Local(dir.path().into()),
                )
                .unwrap()
            })
            .collect();
        service
            .invocation(ID, "prefix", files, "pane".into(), 1)
            .unwrap()
    };
    let review = || {
        let invocation = request();
        assert!(!invocation.read_allowed);
        let CommandOutput::Rename(review) = service
            .run_command(invocation, &Default::default())
            .unwrap()
        else {
            panic!("expected rename review")
        };
        store.validate_rename_review(&review).unwrap();
        assert_eq!(review.plan.rows().len(), 2);
        assert!(review.plan.preview()[0].contains("sorted-旅行.txt"));
        assert!(paths.iter().all(|path| path.exists()));
        review
    };
    let mut unchanged = request();
    unchanged.files.drain(..2);
    let Err(empty) = service.run_command(unchanged, &Default::default()) else {
        panic!("expected no proposals")
    };
    assert_eq!(empty.code, "plugins.rename_no_suggestion");
    let stale = review();
    let expired = request();
    let profiles = store.load_workbench_profiles().unwrap();
    store
        .save_workbench_profiles(&profiles, profiles.revision)
        .unwrap();
    assert!(store.validate_rename_review(&stale).is_err());
    let Err(error) = service.run_command(expired, &Default::default()) else {
        panic!("expired workbench")
    };
    assert_eq!(error.code, "plugins.rename_review_expired");
    let disabled = review();
    let queued = request();
    service.change(|r| r.set_enabled(ID, false)).unwrap();
    assert!(service.run_command(queued, &Default::default()).is_err());
    assert!(store.validate_rename_review(&disabled).is_err());
    service.change(|r| r.set_enabled(ID, true)).unwrap();
    assert!(store.validate_rename_review(&disabled).is_err());
    let mut ready = review();
    ready.plan.select_step(1, false);
    let edited = ready.plan.edited(0, "封面.txt".into()).unwrap();
    store.validate_rename_review(&ready).unwrap();
    let ctx = OperationContext::default();
    let result = execute_recorded_plan(
        &store,
        &edited.confirm(),
        &NativeAtomicFs,
        &NativeTrash,
        &ctx,
    )
    .unwrap();
    assert_eq!(batch_state(&result), TaskState::Succeeded);
    assert_eq!(result.len(), 1);
    assert!(paths[1].exists() && paths[2].exists());
    assert_eq!(fs::read(dir.path().join("封面.txt")).unwrap(), b"unchanged");
    let session = store
        .history_session(&result[0].operation_id)
        .unwrap()
        .unwrap();
    assert_eq!(session.plugin_provenance.as_ref().unwrap().plugin_id, ID);
    service.change(|r| r.grant(ID, vec![])).unwrap();
    assert!(store.validate_rename_review(&ready).is_err());
    undo_session(
        &store,
        &session.id,
        session.revision,
        &NativeAtomicFs,
        &NativeTrash,
        &ctx,
    )
    .unwrap();
    assert_eq!(fs::read(&paths[0]).unwrap(), b"unchanged");
}
