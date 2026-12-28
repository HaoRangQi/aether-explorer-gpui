mod support;
use aether_core::{
    ObjectIdentity, OperationContext, Store, TaskState,
    history::{PluginProvenance, undo_session},
    plans::{RenameInputs, batch_state, execute_recorded_plan},
};
use std::{fs, path::PathBuf, sync::Arc};
use support::{TestAtomic, TestTrash};

fn files() -> (tempfile::TempDir, [PathBuf; 2], RenameInputs) {
    let root = tempfile::tempdir().unwrap();
    let paths = ["a", "b"].map(|f| root.path().join(f));
    let sources = paths.each_ref().map(|p| {
        fs::write(p, b"original").unwrap();
        (p.clone(), ObjectIdentity::read(p).unwrap())
    });
    (root, paths, RenameInputs::capture(&sources).unwrap())
}
fn provider() -> PluginProvenance {
    PluginProvenance {
        plugin_id: "org.example.rename".into(),
        version: "1.0.0".into(),
        contribution_id: "prefix".into(),
        slot: "rename.propose".into(),
        package_hash: "a".repeat(64),
    }
}
fn changes() -> Vec<(usize, String)> {
    vec![(0, "one".into()), (1, "two".into())]
}

#[test]
fn refuses_unbound_sources_and_unsafe_names() {
    let (root, paths, input) = files();
    for bad in [
        vec![],
        vec![(2, "c")],
        vec![(0, "c"), (0, "d")],
        vec![(0, "c"), (1, "c")],
        vec![(0, "Cover.JPG"), (1, "cover.jpg")],
        vec![(0, "  ")],
        vec![(0, "cover\u{202e}gpj.exe")],
        vec![(0, "b"), (1, "a")],
        vec![(0, "a")],
        vec![(0, "../c")],
        vec![(0, "a/b")],
        vec![(0, "a\\b")],
        vec![(0, "a\nb")],
        vec![(0, ".")],
        vec![(0, "x"); 501],
    ] {
        assert!(
            input
                .propose(
                    bad.into_iter().map(|(i, n)| (i, n.into())).collect(),
                    provider()
                )
                .is_err()
        );
    }
    let dir = root.path();
    assert!(RenameInputs::capture(&[(dir.into(), ObjectIdentity::read(dir).unwrap())]).is_err());
    #[cfg(unix)]
    {
        let link = dir.join("link");
        std::os::unix::fs::symlink(&paths[0], &link).unwrap();
        assert!(
            RenameInputs::capture(&[(link.clone(), ObjectIdentity::read(&link).unwrap())]).is_err()
        );
    }
    let old = ObjectIdentity::read(&paths[0]).unwrap();
    fs::rename(&paths[0], dir.join("aside")).unwrap();
    fs::write(&paths[0], "different").unwrap();
    assert!(RenameInputs::capture(&[(paths[0].clone(), old)]).is_err());
    assert!(input.propose(changes(), provider()).is_err());
}

#[test]
fn edits_preserve_provenance_and_only_checked_steps_execute_and_undo() {
    let (root, paths, input) = files();
    let mut plan = input.propose(changes(), provider()).unwrap();
    assert!(plan.edited(0, "a".into()).is_err());
    plan.select_step(0, false);
    let plan = plan.edited(1, "edited".into()).unwrap();
    assert_eq!(plan.plugin(), Some(&provider()));
    assert!(!plan.is_model());
    assert!(paths.iter().all(|p| p.exists()));
    let stale = plan.clone().confirm();
    let store = Store::open_memory().unwrap();
    let trash = TestTrash::new();
    let results = execute_recorded_plan(
        &store,
        &plan.confirm(),
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(batch_state(&results), TaskState::Succeeded);
    assert_eq!(results.len(), 1);
    assert!(paths[0].exists() && root.path().join("edited").exists());
    let replay =
        execute_recorded_plan(&store, &stale, &TestAtomic, &trash, &Default::default()).unwrap();
    assert_eq!(batch_state(&replay), TaskState::Failed);
    assert_eq!(
        replay[0].warnings[0].kind,
        aether_core::AppErrorKind::SourceChanged
    );
    let session = store
        .history_session(&results[0].operation_id)
        .unwrap()
        .unwrap();
    assert_eq!(session.source, "manual");
    assert_eq!(session.plugin_provenance, Some(provider()));
    undo_session(
        &store,
        &session.id,
        session.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(fs::read(&paths[1]).unwrap(), b"original");
}

#[test]
fn rechecks_all_destinations_and_original_identity_after_review() {
    let (root, paths, input) = files();
    let plan = input.propose(changes(), provider()).unwrap();
    let store = Store::open_memory().unwrap();
    let run = |expected| {
        let rejected = execute_recorded_plan(
            &store,
            &plan.clone().confirm(),
            &TestAtomic,
            &TestTrash::new(),
            &Default::default(),
        )
        .unwrap();
        assert_eq!(batch_state(&rejected), TaskState::Failed);
        assert_eq!(rejected.len(), 1);
        assert!(rejected[0].effects.is_empty());
        assert_eq!(rejected[0].warnings[0].kind, expected);
        let session = store
            .history_session(&rejected[0].operation_id)
            .unwrap()
            .unwrap();
        assert!(!session.can_undo);
        assert_eq!(session.status, "failed");
        assert_eq!(session.plugin_provenance, Some(provider()));
    };
    fs::write(root.path().join("two"), "other").unwrap();
    run(aether_core::AppErrorKind::Conflict);
    assert!(paths[0].exists());
    fs::remove_file(root.path().join("two")).unwrap();
    fs::rename(&paths[1], root.path().join("aside")).unwrap();
    fs::write(&paths[1], "replacement").unwrap();
    assert!(plan.edited(0, "new".into()).is_err());
    run(aether_core::AppErrorKind::SourceChanged);
    assert!(paths[0].exists());
}

#[test]
fn cancellation_racing_with_candidate_delivery_cannot_publish_a_review() {
    use aether_core::{CancelToken, plans::RenameReview, transfer::TransferManager};
    use aether_plugin_protocol::{ContributionKind, ContributionRef};
    let (_root, _, input) = files();
    let proposal = || {
        Box::new(RenameReview {
            plan: input.propose(changes(), provider()).unwrap(),
            requested: ContributionRef {
                kind: ContributionKind::Command,
                plugin_id: provider().plugin_id,
                contribution_id: "prefix".into(),
            },
            registry_revision: 1,
            workbench_revision: 1,
        })
    };
    let tasks = TransferManager::new();
    tasks.register_plugin(
        "first",
        "Rename",
        provider().plugin_id,
        vec![],
        CancelToken::new(),
    );
    tasks.start("first").unwrap();
    tasks.cancel("first").unwrap();
    tasks.finish_rename("first", proposal()).unwrap();
    let task = tasks.task("first").unwrap();
    assert_eq!(task.state, TaskState::Cancelled);
    assert!(task.rename_review.is_none() && task.result.is_none());
    tasks.register_plugin(
        "second",
        "Different",
        "example.other",
        vec![],
        CancelToken::new(),
    );
    tasks.start("second").unwrap();
    assert!(tasks.finish_rename("second", proposal()).is_err());
}

#[test]
fn late_collision_or_cancel_is_partial_and_never_overwrites() {
    for cancel in [false, true] {
        let (root, paths, input) = files();
        let plan = input.propose(changes(), provider()).unwrap().confirm();
        let store = Store::open_memory().unwrap();
        let mut context = OperationContext::default();
        let token = context.cancel.clone();
        let dest = root.path().join("two");
        context.progress = Some(Arc::new(move |p| {
            if p.items_completed == 1 {
                if cancel {
                    token.cancel();
                } else {
                    fs::write(&dest, "other").unwrap();
                }
            }
        }));
        let results =
            execute_recorded_plan(&store, &plan, &TestAtomic, &TestTrash::new(), &context).unwrap();
        assert_eq!(batch_state(&results), TaskState::Partial);
        assert_eq!(results[0].state, TaskState::Succeeded);
        assert_eq!(
            results[1].state,
            if cancel {
                TaskState::Cancelled
            } else {
                TaskState::Failed
            }
        );
        assert!(root.path().join("one").exists() && paths[1].exists());
        if !cancel {
            assert_eq!(fs::read(root.path().join("two")).unwrap(), b"other");
        }
        for result in results {
            assert_eq!(
                store
                    .history_session(&result.operation_id)
                    .unwrap()
                    .unwrap()
                    .plugin_provenance,
                Some(provider())
            );
        }
    }
}
