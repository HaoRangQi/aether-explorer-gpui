mod support;
use aether_core::{history::*, import::*, operations::*, *};
use support::*;

#[test]
fn shortcut_undo_does_not_cross_a_non_restorable_operation() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let trash = TestTrash::new();
    let create = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "earlier.txt".into(),
            contents: b"keep".to_vec(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    execute_recorded_operation(
        &store,
        &create,
        &TestAtomic,
        &trash,
        &Default::default(),
        "manual",
        "Create",
    )
    .unwrap();
    let source = root.path().join("legacy-trash.txt");
    std::fs::write(&source, b"legacy").unwrap();
    let plan = prepare_operation(
        FileOperation::Trash {
            sources: vec![source],
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let mut result = execute_operation(&plan, &TestAtomic, &trash, &Default::default());
    result.effects[0].undo = UndoEligibility::Unavailable(
        "The trash service does not provide a verified restoration identifier".into(),
    );
    result.effects[0].undo_state = UndoState::Unavailable;
    let record = store
        .append_history(&result, "manual", "Legacy Trash")
        .unwrap();
    let latest = store.latest_file_operation_for_undo().unwrap().unwrap();
    assert_eq!(
        latest.id, record.id,
        "shortcut must explain the latest operation instead of undoing an older one"
    );
    assert!(!latest.can_undo);
    assert_eq!(
        std::fs::read(root.path().join("earlier.txt")).unwrap(),
        b"keep"
    );
}

#[test]
fn trash_undo_restores_real_contents_and_refuses_original_path_conflicts() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let trash = TestTrash::new();
    let source = root.path().join("deleted.txt");
    std::fs::write(&source, b"restore these bytes").unwrap();
    let plan = prepare_operation(
        FileOperation::Trash {
            sources: vec![source.clone()],
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_recorded_operation(
        &store,
        &plan,
        &TestAtomic,
        &trash,
        &Default::default(),
        "manual",
        "Trash",
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded);
    assert!(!source.exists());
    let record = store
        .history_session(&result.operation_id)
        .unwrap()
        .unwrap();
    assert!(
        record.can_undo,
        "Trash receipt must enable verified restore: {record:?}"
    );
    let actual = record.effects[0].actual_destination.clone().unwrap();
    assert_eq!(std::fs::read(&actual).unwrap(), b"restore these bytes");
    std::fs::write(&source, b"new occupant").unwrap();
    let failed = undo_session(
        &store,
        &record.id,
        record.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(failed.status, "undo_failed");
    assert_eq!(std::fs::read(&source).unwrap(), b"new occupant");
    assert_eq!(std::fs::read(&actual).unwrap(), b"restore these bytes");
    std::fs::remove_file(&source).unwrap();
    let restored = undo_session(
        &store,
        &failed.id,
        failed.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(restored.status, "undone", "{restored:?}");
    assert_eq!(std::fs::read(&source).unwrap(), b"restore these bytes");
    assert!(!actual.exists());
}

#[test]
fn trash_undo_refuses_a_replaced_receipt_item() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let trash = TestTrash::new();
    let source = root.path().join("deleted.txt");
    std::fs::write(&source, b"original bytes").unwrap();
    let plan = prepare_operation(
        FileOperation::Trash {
            sources: vec![source.clone()],
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_recorded_operation(
        &store,
        &plan,
        &TestAtomic,
        &trash,
        &Default::default(),
        "manual",
        "Trash",
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded);
    let record = store
        .history_session(&result.operation_id)
        .unwrap()
        .unwrap();
    let receipt = record.effects[0].actual_destination.clone().unwrap();
    let preserved = root.path().join("preserved-original.txt");
    std::fs::rename(&receipt, &preserved).unwrap();
    std::fs::write(&receipt, b"foreign occupant").unwrap();

    let failed = undo_session(
        &store,
        &record.id,
        record.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(failed.status, "undo_failed");
    assert_eq!(failed.effects[0].undo_state, UndoState::Failed);
    assert!(!source.exists());
    assert_eq!(std::fs::read(&receipt).unwrap(), b"foreign occupant");
    assert_eq!(std::fs::read(&preserved).unwrap(), b"original bytes");
}

#[test]
fn shortcut_undo_finds_latest_available_record_and_advances_after_undo() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let trash = TestTrash::new();
    assert!(store.latest_undoable_history().unwrap().is_none());
    let mut ids = Vec::new();
    for name in ["first", "second"] {
        let plan = prepare_operation(
            FileOperation::CreateFile {
                parent: root.path().into(),
                name: name.into(),
                contents: name.as_bytes().to_vec(),
            },
            ConflictStrategy::Abort,
        )
        .unwrap()
        .confirm();
        let result = execute_operation(&plan, &TestAtomic, &trash, &Default::default());
        ids.push(
            store
                .append_history(&result, "manual", "Create file")
                .unwrap()
                .id,
        );
    }
    let record = store.latest_undoable_history().unwrap().unwrap();
    assert_eq!(record.id, ids[1]);
    undo_session(
        &store,
        &record.id,
        record.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert!(!root.path().join("second").exists());
    assert_eq!(store.latest_undoable_history().unwrap().unwrap().id, ids[0]);
    store.delete_history(&ids[0]).unwrap();
    assert!(store.latest_undoable_history().unwrap().is_none());
}

#[test]
fn undo_refuses_replaced_inode_and_only_trashes_actual_keep_both_output() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let trash = TestTrash::new();
    std::fs::create_dir(root.path().join("foo")).unwrap();
    let plan = prepare_operation(
        FileOperation::CreateDirectory {
            parent: root.path().into(),
            name: "foo".into(),
        },
        ConflictStrategy::KeepBoth,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &TestAtomic, &trash, &Default::default());
    let session = store
        .append_history(&result, "ai", "Create folder")
        .unwrap();
    let undone = undo_session(
        &store,
        &session.id,
        session.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(undone.status, "undone");
    assert!(root.path().join("foo").exists());
    assert!(!root.path().join("foo copy").exists());
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "file".into(),
            contents: b"ours".to_vec(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &TestAtomic, &trash, &Default::default());
    let session = store
        .append_history(&result, "manual", "Create file")
        .unwrap();
    std::fs::rename(root.path().join("file"), root.path().join("ours")).unwrap();
    std::fs::write(root.path().join("file"), b"foreign").unwrap();
    let undone = undo_session(
        &store,
        &session.id,
        session.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(undone.status, "undo_failed");
    assert_eq!(std::fs::read(root.path().join("file")).unwrap(), b"foreign");
}
#[test]
fn legacy_import_is_read_only_deduplicated_and_source_revision_is_checked() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let mut files = Vec::new();
    for name in [
        "settings-backup-v1.json",
        "operation-history.json",
        "ai-ops.json",
        "remote-connections.json",
    ] {
        let destination = root.path().join(name);
        std::fs::copy(fixture(name), &destination).unwrap();
        files.push(destination);
    }
    let before: Vec<_> = files.iter().map(|p| std::fs::read(p).unwrap()).collect();
    let plan = inspect_import(&store, &files).unwrap();
    assert_eq!(plan.report.history_sessions, 3);
    let report = commit_import(&store, plan.confirm()).unwrap();
    assert!(!report.already_imported);
    assert_eq!(store.favorites().unwrap().len(), 2);
    assert_eq!(store.recents().unwrap().len(), 1);
    let sessions = store.history(&HistoryQuery::default()).unwrap();
    assert_eq!(sessions.len(), 3);
    assert_eq!(sessions.iter().map(|s| s.effects.len()).sum::<usize>(), 3);
    assert!(
        sessions
            .iter()
            .all(|s| !s.can_undo && s.origin == "LegacyImport")
    );
    assert!(
        sessions
            .iter()
            .any(|s| s.title == "Fixture current history wins")
    );
    assert!(
        commit_import(&store, inspect_import(&store, &files).unwrap().confirm())
            .unwrap()
            .already_imported
    );
    for (path, bytes) in files.iter().zip(before) {
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
    let plan = inspect_import(&store, &files).unwrap();
    std::fs::write(&files[0], b"{}").unwrap();
    assert_eq!(
        commit_import(&store, plan.confirm()).unwrap_err().kind,
        AppErrorKind::SourceChanged
    );
}
#[test]
fn import_ignores_secrets_and_unknown_future_schema_without_mutating_store() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let store = Store::open_memory().unwrap();
    std::fs::write(
        &path,
        r#"{"schemaVersion":99,"theme":{"aiApiKey":"test-only-secret"}}"#,
    )
    .unwrap();
    assert!(inspect_import(&store, std::slice::from_ref(&path)).is_err());
    assert_eq!(store.load_settings().unwrap().revision, 0);
    std::fs::write(
        &path,
        r#"{"theme":{"aiApiKey":"test-only-secret","showHiddenFiles":true}}"#,
    )
    .unwrap();
    let plan = inspect_import(&store, &[path]).unwrap();
    let report = commit_import(&store, plan.confirm()).unwrap();
    assert!(
        !serde_json::to_string(&report)
            .unwrap()
            .contains("test-only-secret")
    );
    assert!(store.load_settings().unwrap().bool("showHiddenFiles"));
}

#[test]
fn import_never_rebinds_remote_secret_references() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("remote-connections.json");
    let bytes=br#"{"connections":[{"id":"remote","name":"Import","protocol":"sftp","host":"example.invalid","secretId":"remote:existing:password:1","passwordSecretId":"remote:other:password:1","revision":999}]}"#;
    std::fs::write(&path, bytes).unwrap();
    let store = Store::open_memory().unwrap();
    commit_import(
        &store,
        inspect_import(&store, std::slice::from_ref(&path))
            .unwrap()
            .confirm(),
    )
    .unwrap();
    let connections = store
        .load_remotes::<aether_core::remote::RemoteConnection>()
        .unwrap();
    assert_eq!(connections.len(), 1);
    assert_eq!(connections[0].0, 1);
    assert!(connections[0].1.secret_id.is_none());
    assert_eq!(connections[0].1.revision, 0);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn partially_undone_directory_can_resume_without_repeating_trashed_children() {
    struct FailSecond {
        calls: std::sync::atomic::AtomicUsize,
        trash: TestTrash,
    }
    impl aether_core::platform::TrashService for FailSecond {
        fn trash(&self, path: &std::path::Path) -> Result<aether_core::platform::TrashReceipt> {
            if self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 1 {
                return Err(AppError::new(AppErrorKind::Busy, "injected trash failure"));
            }
            self.trash.trash(path)
        }
    }
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("input");
    let out = root.path().join("out");
    std::fs::create_dir(&input).unwrap();
    std::fs::create_dir(&out).unwrap();
    for name in ["a", "b"] {
        std::fs::write(input.join(name), name).unwrap();
    }
    let store = Store::open_memory().unwrap();
    let trash = TestTrash::new();
    let plan = prepare_operation(
        FileOperation::Copy {
            sources: vec![input],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &TestAtomic, &trash, &Default::default());
    let session = store
        .append_history(&result, "manual", "Copy directory")
        .unwrap();
    let failing = FailSecond {
        calls: Default::default(),
        trash: TestTrash::new(),
    };
    let partial = undo_session(
        &store,
        &session.id,
        session.revision,
        &TestAtomic,
        &failing,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(partial.status, "undo_partial");
    assert_eq!(std::fs::read_dir(out.join("input")).unwrap().count(), 1);
    let complete = undo_session(
        &store,
        &session.id,
        partial.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(complete.status, "undone");
    assert!(!out.join("input").exists());
}

#[test]
fn public_backup_roundtrips_collections_and_drops_secret_references() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let item = Location::Local("/fixture/中文".into());
    store.set_favorite(&item, true).unwrap();
    store.assign_tags(&item, &["work".into()]).unwrap();
    store.record_recent(&item).unwrap();
    let mut connection = aether_core::remote::RemoteConnection::new(
        "Example",
        aether_core::remote::RemoteProtocol::Sftp,
        "example.invalid",
    );
    connection.secret_id = Some(aether_core::secrets::SecretId(
        "remote:existing:password:1".into(),
    ));
    store
        .save_remote(&connection.id, &connection, None)
        .unwrap();
    let path = root.path().join("backup.json");
    let result = write_export(
        &store,
        &path,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded);
    let bytes = std::fs::read_to_string(&path).unwrap();
    assert!(!bytes.contains("remote:existing:password:1"));
    let restored = Store::open_memory().unwrap();
    commit_import(
        &restored,
        inspect_import(&restored, &[path]).unwrap().confirm(),
    )
    .unwrap();
    assert_eq!(restored.favorites().unwrap(), vec![item.clone()]);
    assert_eq!(restored.tags_for(&item).unwrap(), vec!["work"]);
    assert_eq!(restored.recents().unwrap(), vec![item]);
    assert!(
        restored
            .load_remotes::<aether_core::remote::RemoteConnection>()
            .unwrap()[0]
            .1
            .secret_id
            .is_none()
    );
}
