use aether_core::{
    ConflictStrategy, ObjectIdentity, Store, TaskState,
    history::{HistorySession, undo_session},
    operations::{FileOperation, execute_recorded_operation, prepare_operation},
};
use aether_platform_macos::{MacAtomicFs, MacTrash};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
};
use uuid::Uuid;

fn trash_files(store: &Store, sources: Vec<PathBuf>) -> HistorySession {
    let plan = prepare_operation(FileOperation::Trash { sources }, ConflictStrategy::Abort)
        .unwrap()
        .confirm();
    let result = execute_recorded_operation(
        store,
        &plan,
        &MacAtomicFs,
        &MacTrash,
        &Default::default(),
        "manual",
        "Native Trash fixture",
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    let record = store
        .history_session(&result.operation_id)
        .unwrap()
        .unwrap();
    assert!(record.can_undo, "{record:?}");
    record
}

fn undo(store: &Store, record: &HistorySession) -> HistorySession {
    undo_session(
        store,
        &record.id,
        record.revision,
        &MacAtomicFs,
        &MacTrash,
        &Default::default(),
    )
    .unwrap()
}

#[test]
fn native_trash_receipt_restores_file_and_directory_to_the_original_names() {
    let root = tempfile::tempdir().unwrap();
    let id = Uuid::new_v4();
    let file = root.path().join(format!("Aether {id} 中文.txt"));
    let folder = root.path().join(format!("Aether {id} folder"));
    fs::write(&file, b"native restore bytes").unwrap();
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("nested.txt"), b"nested bytes").unwrap();
    let store = Store::open_memory().unwrap();
    let record = trash_files(&store, vec![file.clone(), folder.clone()]);
    assert!(fs::read_dir(root.path()).unwrap().next().is_none());
    let restored = undo(&store, &record);
    assert_eq!(restored.status, "undone", "{restored:?}");
    assert_eq!(fs::read(file).unwrap(), b"native restore bytes");
    assert_eq!(
        fs::read(folder.join("nested.txt")).unwrap(),
        b"nested bytes"
    );
    // 只核对本次回执，确保系统废纸篓显示原名而非内部暂存名。
    for effect in &record.effects {
        let receipt = effect.actual_destination.as_ref().unwrap();
        let source = effect.source.as_ref().unwrap();
        assert_eq!(receipt.file_name(), source.file_name());
        assert!(!receipt.try_exists().unwrap());
    }
}

#[test]
fn native_trash_undo_retries_symlink_restore_without_overwriting_a_new_occupant() {
    let root = tempfile::tempdir().unwrap();
    let id = Uuid::new_v4();
    let target = root.path().join(format!("target-{id}.txt"));
    // 共享子目录不能直接交给系统，验证从同卷暂存目录取得的回执也能撤销。
    let shared = root.path().join("shared");
    fs::create_dir(&shared).unwrap();
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o770)).unwrap();
    let link = shared.join(format!("link-{id}"));
    fs::write(&target, b"keep target").unwrap();
    symlink(&target, &link).unwrap();
    let identity = ObjectIdentity::read(&link).unwrap();
    let store = Store::open_memory().unwrap();
    let record = trash_files(&store, vec![link.clone()]);
    let receipt = record.effects[0].actual_destination.as_ref().unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"keep target");
    assert!(identity.same_object(&ObjectIdentity::read(receipt).unwrap()));

    // 原位置被新目录占用时，保留两边内容，腾出位置后用同一条历史重试。
    fs::create_dir(&link).unwrap();
    fs::write(link.join("new"), b"new occupant").unwrap();
    let blocked = undo(&store, &record);
    assert_eq!(blocked.status, "undo_failed", "{blocked:?}");
    assert!(blocked.can_undo);
    assert_eq!(
        blocked.effects[0].warnings.last().unwrap().code,
        "undo.destination_exists"
    );
    assert_eq!(fs::read(link.join("new")).unwrap(), b"new occupant");
    assert!(identity.same_object(&ObjectIdentity::read(receipt).unwrap()));
    fs::rename(&link, root.path().join("saved")).unwrap();
    let restored = undo(&store, &blocked);
    assert_eq!(restored.status, "undone", "{restored:?}");
    assert!(!restored.can_undo);
    assert!(identity.same_object(&ObjectIdentity::read(&link).unwrap()));
    assert_eq!(fs::read_link(&link).unwrap(), target);
    assert_eq!(fs::read(&target).unwrap(), b"keep target");
}
