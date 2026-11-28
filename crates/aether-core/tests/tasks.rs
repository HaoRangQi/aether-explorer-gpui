use aether_core::{transfer::TransferManager, *};
#[test]
fn cancellation_waits_for_worker_and_registration_is_idempotent() {
    let manager = TransferManager::new();
    let cancel = CancelToken::new();
    assert!(manager.register("same", "Copy", cancel.clone()));
    assert!(!manager.register("same", "Copy", CancelToken::new()));
    manager.start("same").unwrap();
    manager.cancel("same").unwrap();
    assert!(cancel.is_cancelled());
    assert_eq!(manager.task("same").unwrap().state, TaskState::Cancelling);
    manager.clear_finished();
    assert!(manager.task("same").is_some());
    manager.finish(
        "same",
        OperationResult {
            operation_id: "same".into(),
            state: TaskState::Cancelled,
            effects: vec![],
            warnings: vec![],
        },
    );
    assert_eq!(manager.task("same").unwrap().state, TaskState::Cancelled);
    manager.clear_finished();
    assert!(manager.task("same").is_none());
}
#[test]
fn subscribers_can_recover_terminal_state_from_snapshot() {
    let manager = TransferManager::new();
    manager.register("job", "Copy", CancelToken::new());
    let (_, receiver) = manager.subscribe();
    manager.start("job").unwrap();
    manager.finish(
        "job",
        OperationResult {
            operation_id: "job".into(),
            state: TaskState::Succeeded,
            effects: vec![],
            warnings: vec![],
        },
    );
    manager.finish(
        "job",
        OperationResult {
            operation_id: "job".into(),
            state: TaskState::Failed,
            effects: vec![],
            warnings: vec![],
        },
    );
    let events: Vec<_> = receiver.try_iter().collect();
    assert_eq!(events.iter().filter(|e| e.state.is_terminal()).count(), 1);
    assert_eq!(manager.snapshot()[0].state, TaskState::Succeeded);
}

#[test]
fn interrupted_journal_never_replays_a_filesystem_operation() {
    let root = tempfile::tempdir().unwrap();
    let database = root.path().join("app.sqlite3");
    let target = root.path().join("must-not-be-created");
    let store = Store::open(&database).unwrap();
    store
        .begin_active_operation(
            "interrupted",
            "CreateFile",
            &serde_json::json!({"destination":Location::Local(target.clone())}),
        )
        .unwrap();
    drop(store);
    let store = Store::open(&database).unwrap();
    let recovered = store.recover_interrupted_operations().unwrap();
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].phase, "interrupted");
    assert!(!target.exists());
    assert!(
        store
            .begin_active_operation("interrupted", "CreateFile", &serde_json::json!({}))
            .is_err()
    );
}
