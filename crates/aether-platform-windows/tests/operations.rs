#![cfg(windows)]
use aether_core::{
    history,
    operations::*,
    platform::{TrashReceipt, TrashService},
    *,
};
use aether_platform_windows::NativeAtomicFs;
use std::path::Path;
struct LocalTrash(tempfile::TempDir);
impl TrashService for LocalTrash {
    fn trash(&self, path: &Path) -> Result<TrashReceipt> {
        let target = self.0.path().join(uuid::Uuid::new_v4().to_string());
        std::fs::rename(path, &target).map_err(|error| AppError::from_io(&error, path))?;
        Ok(TrashReceipt {
            original: path.into(),
            restore_token: Some(url::Url::from_file_path(target).unwrap().to_string()),
        })
    }
}
fn run(operation: FileOperation, store: &Store, trash: &LocalTrash) -> OperationResult {
    let plan = prepare_operation(operation, ConflictStrategy::Abort)
        .unwrap()
        .confirm();
    execute_recorded_operation(
        store,
        &plan,
        &NativeAtomicFs,
        trash,
        &Default::default(),
        "manual",
        "Windows integration",
    )
    .unwrap()
}
#[test]
fn copy_move_and_undo_use_the_same_shared_operation_engine() {
    let root = tempfile::tempdir().unwrap();
    let trash = LocalTrash(tempfile::tempdir().unwrap());
    let store = Store::open(root.path().join("state.sqlite3")).unwrap();
    let source = root.path().join("source");
    let destination = root.path().join("out");
    std::fs::create_dir_all(source.join("nested")).unwrap();
    std::fs::create_dir(&destination).unwrap();
    std::fs::write(source.join("nested/中文.txt"), b"original").unwrap();
    let result = run(
        FileOperation::Copy {
            sources: vec![source.clone()],
            target_dir: destination.clone(),
        },
        &store,
        &trash,
    );
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert_eq!(
        std::fs::read(destination.join("source/nested/中文.txt")).unwrap(),
        b"original"
    );
    let record = store.latest_undoable_history().unwrap().unwrap();
    let undone = history::undo_session(
        &store,
        &record.id,
        record.revision,
        &NativeAtomicFs,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(undone.status, "undone");
    assert!(!destination.join("source").exists());
    assert!(source.is_dir());
    let before = ObjectIdentity::read(&source).unwrap();
    let result = run(
        FileOperation::Move {
            sources: vec![source.clone()],
            target_dir: destination.clone(),
        },
        &store,
        &trash,
    );
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert!(
        ObjectIdentity::read(&destination.join("source"))
            .unwrap()
            .same_object(&before)
    );
    let record = store.latest_undoable_history().unwrap().unwrap();
    assert_eq!(
        history::undo_session(
            &store,
            &record.id,
            record.revision,
            &NativeAtomicFs,
            &trash,
            &Default::default()
        )
        .unwrap()
        .status,
        "undone"
    );
    assert!(source.join("nested/中文.txt").is_file());
}
#[test]
fn compression_and_extraction_preserve_unicode_contents() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let trash = LocalTrash(tempfile::tempdir().unwrap());
    let source = root.path().join("中文.txt");
    let archive = root.path().join("data.zip");
    let out = root.path().join("extracted");
    std::fs::write(&source, b"archive contents").unwrap();
    std::fs::create_dir(&out).unwrap();
    let result = run(
        FileOperation::Compress {
            sources: vec![source],
            output: archive.clone(),
        },
        &store,
        &trash,
    );
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    let result = run(
        FileOperation::Extract {
            archive,
            output_dir: out.clone(),
        },
        &store,
        &trash,
    );
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert_eq!(
        std::fs::read(out.join("中文.txt")).unwrap(),
        b"archive contents"
    );
}
#[test]
fn changes_after_confirmation_and_cancellation_keep_user_files() {
    let root = tempfile::tempdir().unwrap();
    let trash = LocalTrash(tempfile::tempdir().unwrap());
    let source = root.path().join("source.txt");
    std::fs::write(&source, b"confirmed").unwrap();
    let plan = prepare_operation(
        FileOperation::Rename {
            source: source.clone(),
            new_name: "renamed.txt".into(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    std::fs::rename(&source, root.path().join("original.txt")).unwrap();
    std::fs::write(&source, b"replacement").unwrap();
    let result = execute_operation(&plan, &NativeAtomicFs, &trash, &Default::default());
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    assert_eq!(std::fs::read(&source).unwrap(), b"replacement");
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "cancelled.txt".into(),
            contents: vec![1],
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let context = OperationContext::default();
    context.cancel.cancel();
    let result = execute_operation(&plan, &NativeAtomicFs, &trash, &context);
    assert_eq!(result.state, TaskState::Cancelled);
    assert!(!root.path().join("cancelled.txt").exists());
}

#[test]
fn completed_file_operations_remove_empty_private_stages() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let trash = LocalTrash(tempfile::tempdir().unwrap());
    let result = run(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "created.txt".into(),
            contents: b"created".to_vec(),
        },
        &store,
        &trash,
    );
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    let entries: Vec<_> = std::fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(entries, ["created.txt"]);
}

#[test]
fn trash_keeps_its_private_stage_stable_during_shell_handoff() {
    struct GuardedTrash(LocalTrash);
    impl TrashService for GuardedTrash {
        fn trash(&self, path: &Path) -> Result<TrashReceipt> {
            let stage = path.parent().unwrap();
            assert!(std::fs::rename(stage, stage.with_extension("relocated")).is_err());
            self.0.trash(path)
        }
    }
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source.txt");
    std::fs::write(&source, b"owned").unwrap();
    let plan = prepare_operation(
        FileOperation::Trash {
            sources: vec![source.clone()],
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let trash = GuardedTrash(LocalTrash(tempfile::tempdir().unwrap()));
    let result = execute_operation(&plan, &NativeAtomicFs, &trash, &Default::default());
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert!(!source.exists());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn copying_links_preserves_absolute_targets_and_dangling_directory_kind() {
    use std::os::windows::fs::{FileTypeExt, symlink_dir, symlink_file};
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let out = root.path().join("out");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&out).unwrap();
    let target_file = root.path().join("file.txt");
    let target_dir = root.path().join("directory");
    std::fs::write(&target_file, b"contents").unwrap();
    std::fs::create_dir(&target_dir).unwrap();
    for (name, target, directory) in [
        ("absolute-file", target_file.as_path(), false),
        ("absolute-directory", target_dir.as_path(), true),
        ("dangling-directory", Path::new("missing-directory"), true),
    ] {
        let link = source.join(name);
        let created = if directory {
            symlink_dir(target, &link)
        } else {
            symlink_file(target, &link)
        };
        created.expect("Enable Windows Developer Mode or grant Create symbolic links privilege");
        let store = Store::open_memory().unwrap();
        let trash = LocalTrash(tempfile::tempdir().unwrap());
        let result = run(
            FileOperation::Copy {
                sources: vec![link.clone()],
                target_dir: out.clone(),
            },
            &store,
            &trash,
        );
        assert_eq!(result.state, TaskState::Succeeded, "{name}: {result:?}");
        let copied = out.join(name);
        assert_eq!(
            std::fs::read_link(&copied).unwrap(),
            std::fs::read_link(&link).unwrap()
        );
        let kind = std::fs::symlink_metadata(&copied).unwrap().file_type();
        assert_eq!(kind.is_symlink_dir(), directory);
        assert_eq!(kind.is_symlink_file(), !directory);
    }
}
