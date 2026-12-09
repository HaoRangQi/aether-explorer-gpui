mod support;

use aether_core::{operations::*, transfer::TransferManager, *};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Instant,
};
use support::{TestAtomic, TestTrash};

fn recorded_progress(operation: FileOperation) -> (OperationResult, Vec<Progress>) {
    let plan = prepare_operation(operation, ConflictStrategy::Abort)
        .unwrap()
        .confirm();
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let context = OperationContext {
        progress: Some(Arc::new(move |progress| {
            sink.lock().unwrap().push(progress)
        })),
        ..Default::default()
    };
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &context);
    let progress = events.lock().unwrap().clone();
    (result, progress)
}

fn fixture(root: &Path, name: &str, size: usize) -> std::path::PathBuf {
    let path = root.join(name);
    std::fs::write(&path, vec![0x5a; size]).unwrap();
    path
}

#[test]
fn copy_progress_has_the_confirmed_file_total_and_cumulative_bytes_before_commit() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let first = fixture(root.path(), "first", 64 * 1024);
    let second = fixture(root.path(), "second", 128 * 1024);
    let total = 192 * 1024;
    let started = Instant::now();
    let (result, progress) = recorded_progress(FileOperation::Copy {
        sources: vec![first.clone(), second.clone()],
        target_dir: out.clone(),
    });
    eprintln!("copied {total} bytes in {:?}", started.elapsed());
    assert_eq!(result.state, TaskState::Succeeded);
    assert!(
        progress
            .iter()
            .all(|event| event.bytes_total == Some(total))
    );
    assert!(
        progress
            .windows(2)
            .all(|pair| pair[0].bytes_completed <= pair[1].bytes_completed)
    );
    assert!(progress.iter().any(|event| event.phase == "Syncing"
        && event.items_completed == 0
        && event.bytes_completed == 64 * 1024));
    assert!(progress.iter().any(|event| event.phase == "Syncing"
        && event.items_completed == 1
        && event.bytes_completed == total));
    let finished = progress.last().unwrap();
    assert_eq!(
        (
            finished.bytes_completed,
            finished.items_completed,
            finished.items_total
        ),
        (total, 2, Some(2))
    );
    for source in [first, second] {
        assert_eq!(
            std::fs::read(&source).unwrap(),
            std::fs::read(out.join(source.file_name().unwrap())).unwrap()
        );
    }
}

#[test]
fn directory_copy_reports_accumulated_bytes_without_inventing_a_total() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let out = root.path().join("out");
    std::fs::create_dir_all(source.join("nested")).unwrap();
    std::fs::create_dir(&out).unwrap();
    fixture(&source, "first", 64 * 1024);
    fixture(&source.join("nested"), "second", 128 * 1024);
    let (result, progress) = recorded_progress(FileOperation::Copy {
        sources: vec![source],
        target_dir: out,
    });
    assert_eq!(result.state, TaskState::Succeeded);
    assert!(progress.iter().all(|event| event.bytes_total.is_none()));
    let syncing = progress
        .iter()
        .filter(|event| event.phase == "Syncing")
        .collect::<Vec<_>>();
    assert_eq!(syncing.len(), 2);
    assert!(syncing[1].bytes_completed > syncing[0].bytes_completed);
    assert_eq!(syncing[1].bytes_completed, 192 * 1024);
    assert_eq!(progress.last().unwrap().items_completed, 1);
}

#[test]
fn same_volume_move_reports_the_metadata_move_without_claiming_data_was_copied() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let source = fixture(root.path(), "file", 64 * 1024);
    let original = ObjectIdentity::read(&source).unwrap();
    let (result, progress) = recorded_progress(FileOperation::Move {
        sources: vec![source.clone()],
        target_dir: out.clone(),
    });
    assert_eq!(result.state, TaskState::Succeeded);
    assert_eq!(result.effects[0].outcome, ItemOutcome::Moved);
    assert!(original.same_object(&ObjectIdentity::read(&out.join("file")).unwrap()));
    assert!(!source.exists());
    assert!(progress.iter().all(|event| event.bytes_completed == 0
        && event.bytes_total.is_none()
        && event.phase != "Copying"));
    assert_eq!(progress.last().unwrap().phase, "Moved");
    assert_eq!(progress.last().unwrap().items_completed, 1);
}

#[test]
fn fast_recorded_copy_is_retained_in_the_shared_registry_and_history() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let source = fixture(root.path(), "file", 1024);
    let store = Store::open(&root.path().join("history.sqlite3")).unwrap();
    let plan = prepare_operation(
        FileOperation::Copy {
            sources: vec![source],
            target_dir: out,
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let manager = Arc::new(TransferManager::new());
    let id = plan.id().to_owned();
    manager.register(&id, "Copy", CancelToken::new());
    manager.start(&id).unwrap();
    let tasks = manager.clone();
    let task_id = id.clone();
    let context = OperationContext {
        progress: Some(Arc::new(move |progress| tasks.report(&task_id, progress))),
        ..Default::default()
    };
    let result = execute_recorded_operation(
        &store,
        &plan,
        &TestAtomic,
        &TestTrash::new(),
        &context,
        "manual",
        "Copy",
    )
    .unwrap();
    manager.finish(&id, result);
    let snapshot = manager.task(&id).unwrap();
    assert_eq!(snapshot.state, TaskState::Succeeded);
    assert!(snapshot.result.is_some());
    assert_eq!(store.history_session(&id).unwrap().unwrap().id, id);
}
