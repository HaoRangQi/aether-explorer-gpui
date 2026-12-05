use aether_core::{transfer::TransferManager, *};

#[test]
fn queued_cancel_finishes_without_starting_or_waiting_for_a_slot() {
    let manager = TransferManager::new();
    manager.register("queued", "Copy", CancelToken::new());
    assert_eq!(manager.cancel("queued").unwrap(), TaskState::Cancelled);
    assert_eq!(
        manager.start("queued").unwrap_err().kind,
        AppErrorKind::Cancelled
    );
    let task = manager.task("queued").unwrap();
    assert_eq!(task.result.unwrap().state, TaskState::Cancelled);
    assert_eq!(manager.cancel("queued").unwrap(), TaskState::Cancelled);
}

#[test]
fn cancelling_retains_paths_and_first_request_time_until_worker_exits() {
    let manager = TransferManager::new();
    let paths = vec![std::path::PathBuf::from("/Volumes/Archive/large")];
    manager.register_with_paths("copy", "Copy", paths.clone(), CancelToken::new());
    manager.start("copy").unwrap();
    manager.cancel("copy").unwrap();
    let first = manager.task("copy").unwrap().cancel_requested_at.unwrap();
    manager.cancel("copy").unwrap();
    manager.report(
        "copy",
        Progress {
            phase: "Cleanup".into(),
            ..Default::default()
        },
    );
    let task = manager.task("copy").unwrap();
    assert_eq!(task.paths, paths);
    assert_eq!(task.cancel_requested_at, Some(first));
    assert_eq!(task.state, TaskState::Cancelling);
    assert!(task.result.is_none());
}

#[tokio::test]
async fn cancellation_wakes_waiters_and_observes_an_earlier_request() {
    let token = CancelToken::new();
    let other = token.clone();
    let waiter = tokio::spawn(async move { other.cancelled().await });
    tokio::task::yield_now().await;
    token.cancel();
    tokio::time::timeout(std::time::Duration::from_secs(1), waiter)
        .await
        .unwrap()
        .unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(1), token.cancelled())
        .await
        .unwrap();
}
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
