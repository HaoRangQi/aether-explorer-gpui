mod support;
use aether_core::{operations::*, *};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use support::*;
fn run(op: FileOperation, strategy: ConflictStrategy) -> OperationResult {
    let plan = prepare_operation(op, strategy).unwrap().confirm();
    execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default())
}

#[test]
fn create_keep_both_preserves_existing_and_records_actual_path() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("note.txt"), b"original").unwrap();
    let result = run(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "note.txt".into(),
            contents: b"new".to_vec(),
        },
        ConflictStrategy::KeepBoth,
    );
    assert_eq!(result.state, TaskState::Succeeded);
    assert_eq!(
        result.effects[0].actual_destination.as_deref(),
        Some(
            root.path()
                .canonicalize()
                .unwrap()
                .join("note copy.txt")
                .as_path()
        )
    );
    assert_eq!(
        std::fs::read(root.path().join("note.txt")).unwrap(),
        b"original"
    );
    assert_eq!(
        std::fs::read(root.path().join("note copy.txt")).unwrap(),
        b"new"
    );
}
#[test]
fn copy_symlink_does_not_follow_it_and_file_permissions_are_preserved() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let source = root.path().join("private");
    std::fs::write(&source, b"private").unwrap();
    #[cfg(unix)]
    std::fs::set_permissions(&source, std::fs::Permissions::from_mode(0o600)).unwrap();
    symlink("private", root.path().join("link")).unwrap();
    let result = run(
        FileOperation::Copy {
            sources: vec![source, root.path().join("link")],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    );
    assert_eq!(result.state, TaskState::Succeeded);
    assert!(
        std::fs::symlink_metadata(out.join("link"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        std::fs::read_link(out.join("link")).unwrap(),
        Path::new("private")
    );
    #[cfg(unix)]
    assert_eq!(
        std::fs::metadata(out.join("private"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
}
#[test]
fn cancelled_copy_does_not_publish_partial_file() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let source = root.path().join("file");
    std::fs::write(&source, b"payload").unwrap();
    let plan = prepare_operation(
        FileOperation::Copy {
            sources: vec![source.clone()],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let context = OperationContext::default();
    context.cancel.cancel();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &context);
    assert_eq!(result.state, TaskState::Cancelled);
    assert!(source.exists());
    assert_eq!(std::fs::read_dir(out).unwrap().count(), 0);
}
#[test]
fn abort_preflights_whole_batch_and_same_directory_move_is_skipped() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    for path in [root.path().join("a"), root.path().join("b"), out.join("b")] {
        std::fs::write(path, b"original").unwrap();
    }
    assert!(
        prepare_operation(
            FileOperation::Copy {
                sources: vec![root.path().join("a"), root.path().join("b")],
                target_dir: out.clone()
            },
            ConflictStrategy::Abort
        )
        .is_err()
    );
    assert!(!out.join("a").exists());
    let result = run(
        FileOperation::Move {
            sources: vec![root.path().join("a")],
            target_dir: root.path().into(),
        },
        ConflictStrategy::Abort,
    );
    assert_eq!(result.effects[0].outcome, ItemOutcome::SkippedSameDirectory);
    assert!(root.path().join("a").exists());
}
#[test]
fn changed_replace_target_is_not_overwritten() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("note"), b"old").unwrap();
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "note".into(),
            contents: b"new".to_vec(),
        },
        ConflictStrategy::Replace,
    )
    .unwrap()
    .confirm();
    std::fs::rename(root.path().join("note"), root.path().join("old")).unwrap();
    std::fs::write(root.path().join("note"), b"foreign").unwrap();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(
        result.effects[0].error.as_ref().unwrap().kind,
        AppErrorKind::SourceChanged
    );
    assert_eq!(std::fs::read(root.path().join("note")).unwrap(), b"foreign");
}

struct FaultAtomic {
    calls: std::sync::atomic::AtomicUsize,
    fail_on: usize,
    error: AppError,
}
impl aether_core::platform::AtomicFs for FaultAtomic {
    type Dir = std::fs::File;
    fn clone_dir_file(&self, p: &Self::Dir) -> Result<std::fs::File> {
        TestAtomic.clone_dir_file(p)
    }
    fn open_root(&self, p: &Path) -> Result<Self::Dir> {
        TestAtomic.open_root(p)
    }
    fn open_child_no_follow(&self, p: &Self::Dir, n: &std::ffi::OsStr) -> Result<Self::Dir> {
        TestAtomic.open_child_no_follow(p, n)
    }
    fn create_new_file(&self, p: &Self::Dir, n: &std::ffi::OsStr) -> Result<std::fs::File> {
        TestAtomic.create_new_file(p, n)
    }
    fn create_new_dir(&self, p: &Self::Dir, n: &std::ffi::OsStr) -> Result<Self::Dir> {
        TestAtomic.create_new_dir(p, n)
    }
    fn rename_no_replace(
        &self,
        p: &Self::Dir,
        n: &std::ffi::OsStr,
        t: &Self::Dir,
        d: &std::ffi::OsStr,
    ) -> Result<()> {
        if self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1 == self.fail_on {
            return Err(self.error.clone());
        }
        TestAtomic.rename_no_replace(p, n, t, d)
    }
    fn directory_path(&self, p: &Self::Dir) -> Result<std::path::PathBuf> {
        TestAtomic.directory_path(p)
    }
    fn copy_directory_metadata(&self, s: &std::fs::File, d: &Self::Dir) -> Result<()> {
        TestAtomic.copy_directory_metadata(s, d)
    }
}
#[test]
fn cross_device_move_copies_and_retains_source() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let source = root.path().join("source");
    std::fs::write(&source, b"original").unwrap();
    let atomic = FaultAtomic {
        calls: Default::default(),
        fail_on: 1,
        error: AppError::from_io(&std::io::ErrorKind::CrossesDevices.into(), &source),
    };
    let plan = prepare_operation(
        FileOperation::Move {
            sources: vec![source.clone()],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let progress = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let observed = progress.clone();
    let context = OperationContext {
        progress: Some(std::sync::Arc::new(move |event| {
            observed.lock().unwrap().push(event);
        })),
        ..Default::default()
    };
    let result = execute_operation(&plan, &atomic, &TestTrash::new(), &context);
    assert_eq!(result.effects[0].outcome, ItemOutcome::CopiedCrossDevice);
    assert!(result.effects[0].source_retained);
    assert_eq!(std::fs::read(&source).unwrap(), b"original");
    assert_eq!(std::fs::read(out.join("source")).unwrap(), b"original");
    let progress = progress.lock().unwrap();
    assert!(
        progress
            .iter()
            .any(|event| event.phase == "Copying" && event.bytes_completed == 0)
    );
    assert!(
        progress
            .iter()
            .any(|event| event.phase == "Syncing" && event.bytes_completed == 8)
    );
    assert_eq!(progress.last().unwrap().bytes_completed, 8);
}
#[test]
fn cross_device_replace_retains_source_and_replaces_confirmed_target() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let source = root.path().join("source");
    std::fs::write(&source, b"new").unwrap();
    std::fs::write(out.join("source"), b"old").unwrap();
    let atomic = FaultAtomic {
        calls: Default::default(),
        fail_on: 2,
        error: AppError::from_io(&std::io::ErrorKind::CrossesDevices.into(), &source),
    };
    let plan = prepare_operation(
        FileOperation::Move {
            sources: vec![source.clone()],
            target_dir: out.clone(),
        },
        ConflictStrategy::Replace,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &atomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.effects[0].outcome, ItemOutcome::CopiedCrossDevice);
    assert_eq!(std::fs::read(source).unwrap(), b"new");
    assert_eq!(std::fs::read(out.join("source")).unwrap(), b"new");
    assert!(result.effects[0].overwritten);
}
#[test]
fn replace_commit_failure_restores_original_target() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("note");
    std::fs::write(&path, b"original").unwrap();
    let atomic = FaultAtomic {
        calls: Default::default(),
        fail_on: 2,
        error: AppError::internal("injected commit failure"),
    };
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "note".into(),
            contents: b"new".to_vec(),
        },
        ConflictStrategy::Replace,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &atomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed);
    assert_eq!(std::fs::read(path).unwrap(), b"original");
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
}
#[test]
fn keep_both_exhaustion_does_not_overwrite_original() {
    let root = tempfile::tempdir().unwrap();
    for index in 0..1000 {
        let name = if index == 0 {
            "file.txt".into()
        } else if index == 1 {
            "file copy.txt".into()
        } else {
            format!("file copy {index}.txt")
        };
        std::fs::write(root.path().join(name), b"original").unwrap();
    }
    let result = run(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "file.txt".into(),
            contents: b"new".to_vec(),
        },
        ConflictStrategy::KeepBoth,
    );
    assert_eq!(result.state, TaskState::Failed);
    assert_eq!(
        result.effects[0].error.as_ref().unwrap().kind,
        AppErrorKind::Conflict
    );
    assert_eq!(
        std::fs::read(root.path().join("file.txt")).unwrap(),
        b"original"
    );
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1000);
}
#[test]
fn cancellation_after_first_item_preserves_committed_output() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    for name in ["a", "b"] {
        std::fs::write(root.path().join(name), b"original").unwrap();
    }
    let token = CancelToken::new();
    let signal = token.clone();
    let context = OperationContext {
        cancel: token,
        progress: Some(std::sync::Arc::new(move |p| {
            if p.items_completed == 1 {
                signal.cancel();
            }
        })),
    };
    let plan = prepare_operation(
        FileOperation::Copy {
            sources: vec![root.path().join("a"), root.path().join("b")],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &context);
    assert_eq!(result.state, TaskState::Partial);
    assert_eq!(result.effects[0].outcome, ItemOutcome::Copied);
    assert_eq!(result.effects[1].outcome, ItemOutcome::Cancelled);
    assert!(out.join("a").exists());
    assert!(!out.join("b").exists());
}

#[test]
fn recorded_execution_clears_journal_only_after_history_and_rejects_replay() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let trash = TestTrash::new();
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "recorded".into(),
            contents: b"committed".to_vec(),
        },
        ConflictStrategy::KeepBoth,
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
        "Create file",
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded);
    assert!(store.active_operations().unwrap().is_empty());
    assert_eq!(
        store.history_session(plan.id()).unwrap().unwrap().effects[0].actual_destination,
        result.effects[0].actual_destination
    );
    assert!(
        execute_recorded_operation(
            &store,
            &plan,
            &TestAtomic,
            &trash,
            &Default::default(),
            "manual",
            "Create file"
        )
        .is_err()
    );
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
}
