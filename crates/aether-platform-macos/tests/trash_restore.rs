use aether_core::{
    ConflictStrategy, Store, TaskState,
    history::undo_session,
    operations::{FileOperation, execute_recorded_operation, prepare_operation},
};
use aether_platform_macos::{MacAtomicFs, MacTrash};

#[test]
fn native_trash_receipt_restores_file_and_directory_to_the_original_names() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("Aether undo fixture 中文.txt");
    let folder = root.path().join("Aether undo fixture folder");
    std::fs::write(&file, b"native restore bytes").unwrap();
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("nested.txt"), b"nested bytes").unwrap();
    let store = Store::open_memory().unwrap();
    let plan = prepare_operation(
        FileOperation::Trash {
            sources: vec![file.clone(), folder.clone()],
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_recorded_operation(
        &store,
        &plan,
        &MacAtomicFs,
        &MacTrash,
        &Default::default(),
        "manual",
        "Native Trash fixture",
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert!(!file.exists() && !folder.exists());
    let record = store
        .history_session(&result.operation_id)
        .unwrap()
        .unwrap();
    assert!(record.can_undo, "{record:?}");
    let restored = undo_session(
        &store,
        &record.id,
        record.revision,
        &MacAtomicFs,
        &MacTrash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(restored.status, "undone", "{restored:?}");
    assert_eq!(std::fs::read(file).unwrap(), b"native restore bytes");
    assert_eq!(
        std::fs::read(folder.join("nested.txt")).unwrap(),
        b"nested bytes"
    );
}
