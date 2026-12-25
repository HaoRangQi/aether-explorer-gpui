mod support;

use aether_core::{history::undo_session, operations::*, *};
use rusqlite::Connection;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};
use support::{TestAtomic, TestTrash};

fn contents(index: usize) -> Vec<u8> {
    format!("item-{index:04}\n").repeat(128).into_bytes()
}

fn create_files(dir: &Path, count: usize) -> Vec<PathBuf> {
    (0..count)
        .map(|i| {
            let path = dir.join(i.to_string());
            fs::write(&path, contents(i)).unwrap();
            path
        })
        .collect()
}

fn copy_plan(sources: Vec<PathBuf>, dst: &Path) -> ConfirmedPlan {
    fs::create_dir(dst).unwrap();
    prepare_operation(
        FileOperation::Copy {
            sources,
            target_dir: dst.into(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm()
}

fn check_files(dir: &Path, count: usize) {
    // 同时检查目标内容和目录项总数，暂存目录或半份输出不得残留。
    assert_eq!(fs::read_dir(dir).unwrap().count(), count);
    for i in 0..count {
        assert_eq!(fs::read(dir.join(i.to_string())).unwrap(), contents(i));
    }
}

#[test]
fn batch_cancel_undo_and_retry_preserve_bytes_and_only_checkpoint_changed_items() {
    const COUNT: usize = 256;
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("src");
    let dst = root.path().join("dst");
    fs::create_dir(&src).unwrap();
    let sources = create_files(&src, COUNT);
    let db = root.path().join("history.sqlite3");
    let store = Store::open(&db).unwrap();
    let trash = TestTrash::new();
    let copy = copy_plan(sources.clone(), &dst);
    // 第 129 项已写完但尚未发布，不靠定时器碰运气。
    let cancel = CancelToken::new();
    let signal = cancel.clone();
    let context = OperationContext {
        cancel,
        progress: Some(Arc::new(move |p| {
            if p.items_completed == COUNT / 2 && p.phase == "Syncing" {
                signal.cancel();
            }
        })),
    };
    let start = Instant::now();
    let result = execute_recorded_operation(
        &store,
        &copy,
        &TestAtomic,
        &trash,
        &context,
        "manual",
        "Copy",
    )
    .unwrap();
    eprintln!("copy {COUNT} with cancellation: {:?}", start.elapsed());
    assert_eq!(result.state, TaskState::Partial);
    assert!(result.warnings.is_empty());
    assert_eq!(result.effects.len(), COUNT);
    for (i, effect) in result.effects.iter().enumerate() {
        let expected = if i < COUNT / 2 {
            ItemOutcome::Copied
        } else {
            ItemOutcome::Cancelled
        };
        assert_eq!(effect.outcome, expected);
    }
    check_files(&src, COUNT);
    check_files(&dst, COUNT / 2);
    drop(store);
    let store = Store::open(&db).unwrap();
    assert!(store.recover_interrupted_operations().unwrap().is_empty());
    let undo = |store: &Store, id: &str| {
        let revision = store.history_session(id).unwrap().unwrap().revision;
        let start = Instant::now();
        let session = undo_session(
            store,
            id,
            revision,
            &TestAtomic,
            &trash,
            &Default::default(),
        )
        .unwrap();
        eprintln!(
            "undo {} rev {revision}: {:?}",
            session.category,
            start.elapsed()
        );
        session
    };
    assert_eq!(undo(&store, copy.id()).status, "undone");
    check_files(&dst, 0);
    assert_eq!(fs::read_dir(trash.path()).unwrap().count(), COUNT / 2);

    let transfer = prepare_operation(
        FileOperation::Move {
            sources,
            target_dir: dst.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let start = Instant::now();
    let result = execute_recorded_operation(
        &store,
        &transfer,
        &TestAtomic,
        &trash,
        &Default::default(),
        "manual",
        "Move",
    )
    .unwrap();
    eprintln!("move {COUNT}: {:?}", start.elapsed());
    assert_eq!(result.state, TaskState::Succeeded);
    assert!(result.warnings.is_empty());
    check_files(&src, 0);
    check_files(&dst, COUNT);

    // 恢复时原位置被其他文件占用，其余文件仍应还原，重启后只补做这一项。
    let occupied = src.join("0");
    fs::write(&occupied, b"foreign").unwrap();
    let partial = undo(&store, transfer.id());
    assert_eq!(partial.status, "undo_partial");
    assert!(partial.can_undo);
    assert_eq!(fs::read(&occupied).unwrap(), b"foreign");
    check_files(&dst, 1);
    drop(store);
    fs::remove_file(occupied).unwrap();
    let store = Store::open(&db).unwrap();
    let sql = Connection::open(&db).unwrap();
    sql.execute_batch(
        "CREATE TABLE changes(ordinal INTEGER);
         CREATE TRIGGER track_retry AFTER UPDATE ON operation_effects
         BEGIN INSERT INTO changes VALUES (NEW.ordinal); END;",
    )
    .unwrap();
    let retried = undo(&store, transfer.id());
    assert_eq!(retried.status, "undone");
    assert!(!retried.can_undo);
    check_files(&src, COUNT);
    check_files(&dst, 0);
    assert!(store.active_operations().unwrap().is_empty());
    let writes: (i64, i64) = sql
        .query_row("SELECT count(*), max(ordinal) FROM changes", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(writes, (2, 0), "only checkpoint the retried move");
}

#[test]
fn interrupted_and_cancelled_undo_items_survive_reopening() {
    let root = tempfile::tempdir().unwrap();
    let db = root.path().join("history.sqlite3");
    let store = Store::open(&db).unwrap();
    let out = root.path().join("dst");
    let plan = copy_plan(create_files(root.path(), 3), &out);
    let trash = TestTrash::new();
    let mut result = execute_operation(&plan, &TestAtomic, &trash, &Default::default());
    assert_eq!(result.state, TaskState::Succeeded);
    // 模拟最后一项处在已经写入 Running、尚未记录结果的检查点。
    result.effects[2].undo_state = UndoState::Running;
    let session = store.append_history(&result, "manual", "Copy").unwrap();
    let context = OperationContext::default();
    context.cancel.cancel();
    undo_session(
        &store,
        plan.id(),
        session.revision,
        &TestAtomic,
        &trash,
        &context,
    )
    .unwrap();
    drop(store);

    let store = Store::open(&db).unwrap();
    let current = store.history_session(plan.id()).unwrap().unwrap();
    assert_eq!(current.status, "undo_failed");
    assert!(current.can_undo);
    assert_eq!(current.effects[2].undo_state, UndoState::Unavailable);
    assert!(
        current.effects[..2]
            .iter()
            .all(|effect| effect.undo_state == UndoState::Cancelled)
    );
    check_files(&out, 3);
    undo_session(
        &store,
        plan.id(),
        current.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(fs::read_dir(&out).unwrap().count(), 1);
    assert_eq!(fs::read(out.join("2")).unwrap(), contents(2));
}

#[test]
fn missing_undo_checkpoint_rolls_back_revision_before_touching_files() {
    let root = tempfile::tempdir().unwrap();
    let db = root.path().join("history.sqlite3");
    let store = Store::open(&db).unwrap();
    let out = root.path().join("dst");
    let plan = copy_plan(create_files(root.path(), 2), &out);
    let trash = TestTrash::new();
    let result = execute_operation(&plan, &TestAtomic, &trash, &Default::default());
    assert_eq!(result.state, TaskState::Succeeded);
    let session = store.append_history(&result, "manual", "Copy").unwrap();
    let sql = Connection::open(&db).unwrap();
    sql.execute_batch(
        "CREATE TRIGGER skip_update BEFORE UPDATE ON operation_effects
         BEGIN SELECT RAISE(IGNORE); END;",
    )
    .unwrap();
    let undo = || {
        undo_session(
            &store,
            plan.id(),
            session.revision,
            &TestAtomic,
            &trash,
            &Default::default(),
        )
    };
    assert_eq!(undo().unwrap_err().kind, AppErrorKind::NotFound);
    check_files(&out, 2);
    sql.execute_batch("DROP TRIGGER skip_update").unwrap();
    assert_eq!(undo().unwrap().status, "undone");
    check_files(&out, 0);
}

#[test]
fn failed_history_commit_recovers_journal_without_replaying_the_batch() {
    let root = tempfile::tempdir().unwrap();
    let db = root.path().join("history.sqlite3");
    let store = Store::open(&db).unwrap();
    Connection::open(&db)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER fail_history BEFORE INSERT ON operation_sessions
             BEGIN SELECT RAISE(ABORT, 'injected history write failure'); END;",
        )
        .unwrap();
    let out = root.path().join("dst");
    let plan = copy_plan(create_files(root.path(), 8), &out);
    let execute = |store: &Store| {
        execute_recorded_operation(
            store,
            &plan,
            &TestAtomic,
            &TestTrash::new(),
            &Default::default(),
            "manual",
            "Copy",
        )
    };
    let result = execute(&store).unwrap();
    assert_eq!(result.state, TaskState::Succeeded);
    assert_eq!(result.warnings[0].code, "HistorySaveFailed");
    check_files(&out, 8);
    drop(store);

    fs::remove_file(out.join("7")).unwrap();
    let store = Store::open(&db).unwrap();
    let recovered = store.recover_interrupted_operations().unwrap();
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].id, plan.id());
    assert_eq!(recovered[0].phase, "interrupted");
    assert_eq!(recovered[0].payload["effects"].as_array().unwrap().len(), 8);
    assert!(store.history_session(plan.id()).unwrap().is_none());
    assert_eq!(execute(&store).unwrap_err().kind, AppErrorKind::Conflict);
    check_files(&out, 7);
}
