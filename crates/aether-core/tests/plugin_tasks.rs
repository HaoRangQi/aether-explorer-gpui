use aether_core::{
    AppError, AppErrorKind, CancelToken, OperationResult, TaskState,
    transfer::{PluginTaskResult, TransferManager},
};
use aether_plugin_protocol::ipc::{TableColumn, TableRow, TableUpdate};

fn result() -> PluginTaskResult {
    PluginTaskResult {
        state: TaskState::Succeeded,
        table: Some(TableUpdate {
            title: "Checksums".into(),
            columns: vec![TableColumn {
                id: "file".into(),
                title: "File".into(),
            }],
            offset: 0,
            rows: vec![TableRow {
                id: "one".into(),
                cells: vec!["file.txt".into()],
            }],
            complete: true,
        }),
        error: None,
    }
}

#[test]
fn plugin_tasks_share_existing_registry_but_never_manufacture_file_operation_results() {
    let manager = TransferManager::new();
    assert!(manager.register_plugin(
        "plugin-job",
        "Checksum",
        "example.checksum",
        vec![],
        CancelToken::new()
    ));
    assert!(!manager.register("plugin-job", "Copy", CancelToken::new()));
    manager.start("plugin-job").unwrap();
    let (_, receiver) = manager.subscribe();
    manager.finish_plugin("plugin-job", result()).unwrap();
    let task = manager.task("plugin-job").unwrap();
    assert_eq!(task.plugin_id.as_deref(), Some("example.checksum"));
    assert!(task.result.is_none());
    assert_eq!(
        task.plugin_result.unwrap().table.unwrap().rows[0].cells,
        ["file.txt"]
    );
    assert_eq!(receiver.try_recv().unwrap().state, TaskState::Succeeded);
    let mut late = result();
    late.state = TaskState::Failed;
    late.error = Some(AppError::new(AppErrorKind::Internal, "late error"));
    manager.finish_plugin("plugin-job", late).unwrap();
    assert_eq!(
        manager.task("plugin-job").unwrap().state,
        TaskState::Succeeded
    );
}

#[test]
fn file_refresh_only_consumes_new_file_terminals_in_snapshot_order() {
    let manager = TransferManager::new();
    manager.register_plugin("preview", "Browse", "sample", vec![], CancelToken::new());
    manager.finish_plugin("preview", result()).unwrap();
    manager.register("running", "Copy", CancelToken::new());
    manager.start("running").unwrap();
    for id in ["b", "a", "seen"] {
        manager.register(id, "Copy", CancelToken::new());
        manager.cancel(id).unwrap();
    }
    let mut seen = std::collections::HashSet::from(["seen".to_string()]);
    let tasks = manager.finished_file_tasks(&seen);
    assert_eq!(
        tasks.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
        ["a", "b"]
    );
    seen.extend(tasks.into_iter().map(|t| t.id));
    assert!(manager.finished_file_tasks(&seen).is_empty());
    assert_eq!(manager.finished_file_tasks(&Default::default()).len(), 3);
    assert_eq!(manager.snapshot().len(), 5);
}

#[test]
fn queued_plugin_cancel_is_immediate_and_running_cancel_waits_for_real_cleanup() {
    let manager = TransferManager::new();
    assert_eq!(manager.active_count(), 0);
    manager.register_plugin(
        "queued",
        "Preview",
        "example.preview",
        vec![],
        CancelToken::new(),
    );
    assert_eq!(manager.active_count(), 1);
    manager.cancel("queued").unwrap();
    assert_eq!(manager.active_count(), 0);
    let queued = manager.task("queued").unwrap();
    assert_eq!(queued.state, TaskState::Cancelled);
    assert!(queued.result.is_none());
    assert_eq!(queued.plugin_result.unwrap().state, TaskState::Cancelled);
    let cancel = CancelToken::new();
    manager.register_plugin(
        "running",
        "Preview",
        "example.preview",
        vec![],
        cancel.clone(),
    );
    manager.start("running").unwrap();
    manager.register("copy", "Copy", CancelToken::new());
    assert_eq!(manager.active_count(), 2);
    manager.cancel("running").unwrap();
    assert_eq!(manager.active_count(), 2);
    assert!(cancel.is_cancelled());
    assert_eq!(
        manager.task("running").unwrap().state,
        TaskState::Cancelling
    );
    assert!(manager.task("running").unwrap().plugin_result.is_none());
    manager
        .finish_plugin(
            "running",
            PluginTaskResult {
                state: TaskState::Cancelled,
                table: None,
                error: None,
            },
        )
        .unwrap();
    assert_eq!(manager.task("running").unwrap().state, TaskState::Cancelled);
    assert_eq!(manager.active_count(), 1);
    manager.clear_finished();
    assert_eq!(manager.active_count(), 1);
}

#[test]
fn result_type_and_terminal_size_validation_protect_the_common_registry() {
    let manager = TransferManager::new();
    manager.register("native", "Copy", CancelToken::new());
    assert!(manager.finish_plugin("native", result()).is_err());
    assert!(manager.finish_plugin("missing", result()).is_err());
    manager.register_plugin(
        "plugin",
        "Check",
        "example.checksum",
        vec![],
        CancelToken::new(),
    );
    manager.start("plugin").unwrap();
    manager.finish(
        "plugin",
        OperationResult {
            operation_id: "plugin".into(),
            state: TaskState::Succeeded,
            effects: vec![],
            warnings: vec![],
        },
    );
    assert_eq!(manager.task("plugin").unwrap().state, TaskState::Running);
    for kind in 0..4 {
        let mut invalid = result();
        match kind {
            0 => invalid.state = TaskState::Running,
            1 => invalid.table.as_mut().unwrap().rows[0].cells.clear(),
            2 => {
                invalid.table.as_mut().unwrap().rows = (0..10001)
                    .map(|id| TableRow {
                        id: id.to_string(),
                        cells: vec!["x".into()],
                    })
                    .collect()
            }
            _ => invalid.error = Some(AppError::new(AppErrorKind::Internal, "error on success")),
        }
        assert!(
            manager.finish_plugin("plugin", invalid).is_err(),
            "accepted {kind}"
        );
        assert_eq!(manager.task("plugin").unwrap().state, TaskState::Running);
    }
    manager.finish_plugin("plugin", result()).unwrap();
}

#[test]
fn completed_table_is_shared_across_subscribers_and_task_queries() {
    let manager = TransferManager::new();
    manager.register_plugin("snapshot", "Browse", "sample", vec![], CancelToken::new());
    manager.start("snapshot").unwrap();
    let mut large = result();
    large.table.as_mut().unwrap().rows = (0..10_000)
        .map(|id| TableRow {
            id: id.to_string(),
            cells: vec![format!("file-{id}")],
        })
        .collect();
    let (_, rx) = manager.subscribe();
    manager.finish_plugin("snapshot", large).unwrap();
    let event = rx.try_recv().unwrap();
    let table = event.plugin_result.unwrap().table.unwrap();
    for task in [
        manager.task("snapshot").unwrap(),
        manager.snapshot().pop().unwrap(),
    ] {
        let another = task.plugin_result.unwrap().table.unwrap();
        assert_eq!(another.rows.as_ptr(), table.rows.as_ptr());
    }
    manager.clear_finished();
    assert_eq!(table.rows.len(), 10_000);
}

#[test]
fn cancelled_plugin_does_not_publish_a_late_success() {
    let manager = TransferManager::new();
    manager.register_plugin("late", "Browse", "sample", vec![], CancelToken::new());
    manager.start("late").unwrap();
    manager.cancel("late").unwrap();
    manager.finish_plugin("late", result()).unwrap();
    let task = manager.task("late").unwrap();
    assert_eq!(task.state, TaskState::Cancelled);
    assert!(task.plugin_result.unwrap().table.is_none());
}

#[test]
fn aggregated_result_checks_encoded_bytes_and_accepts_more_than_one_ipc_page() {
    let mut aggregated = result();
    aggregated.table.as_mut().unwrap().rows = (0..256)
        .map(|id| TableRow {
            id: id.to_string(),
            cells: vec!["value".into()],
        })
        .collect();
    aggregated.validate().unwrap();
    aggregated.table.as_mut().unwrap().rows = (0..1024)
        .map(|id| TableRow {
            id: id.to_string(),
            cells: vec!["\\".repeat(16 * 1024)],
        })
        .collect();
    assert!(
        aggregated.validate().is_err(),
        "escaped bytes must count toward the 16 MiB result limit"
    );
}
