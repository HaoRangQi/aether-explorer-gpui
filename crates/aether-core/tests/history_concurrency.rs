mod support;
use aether_core::{
    history::undo_session,
    operations::*,
    platform::{TrashReceipt, TrashService},
    *,
};
use std::sync::{Arc, Mutex, mpsc};
use support::{TestAtomic, TestTrash};

struct PausedTrash {
    entered: mpsc::SyncSender<()>,
    resume: Mutex<mpsc::Receiver<()>>,
    inner: TestTrash,
}
impl TrashService for PausedTrash {
    fn trash(&self, path: &std::path::Path) -> Result<TrashReceipt> {
        self.entered.send(()).unwrap();
        self.resume.lock().unwrap().recv().unwrap();
        self.inner.trash(path)
    }
}

#[test]
fn retention_does_not_delete_a_session_while_undo_is_committing() {
    let root = tempfile::tempdir().unwrap();
    let database = root.path().join("app.sqlite3");
    let store = Arc::new(Store::open(&database).unwrap());
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "created.txt".into(),
            contents: b"owned".to_vec(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    let history = store
        .append_history(&result, "manual", "Create file")
        .unwrap();
    assert!(history.can_undo, "{history:?}");
    rusqlite::Connection::open(&database)
        .unwrap()
        .execute(
            "UPDATE operation_sessions SET timestamp_ms=0 WHERE id=?1",
            [&history.id],
        )
        .unwrap();
    let (entered_tx, entered_rx) = mpsc::sync_channel(1);
    let deletion = store
        .prepare_history_deletion(&aether_core::history::HistoryQuery::default())
        .unwrap();
    let (resume_tx, resume_rx) = mpsc::sync_channel(1);
    let worker_store = store.clone();
    let id = history.id.clone();
    let worker = std::thread::spawn(move || {
        let trash = PausedTrash {
            entered: entered_tx,
            resume: Mutex::new(resume_rx),
            inner: TestTrash::new(),
        };
        undo_session(
            &worker_store,
            &id,
            history.revision,
            &TestAtomic,
            &trash,
            &Default::default(),
        )
    });
    if entered_rx
        .recv_timeout(std::time::Duration::from_secs(3))
        .is_err()
    {
        panic!("Undo did not reach Trash: {:?}", worker.join().unwrap());
    }
    let deleted = store.purge_history(1, 1).unwrap();
    let explicit_delete = store.delete_history_confirmed(&deletion).unwrap_err();
    let remains = store.history_session(&history.id).unwrap().is_some();
    resume_tx.send(()).unwrap();
    let completed = worker.join().unwrap();
    assert_eq!(deleted, 0);
    assert_eq!(explicit_delete.kind, AppErrorKind::Busy);
    assert!(remains);
    assert_eq!(completed.unwrap().status, "undone");
}
