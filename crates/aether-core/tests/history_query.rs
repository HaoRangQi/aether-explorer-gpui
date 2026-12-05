mod support;
use aether_core::{history::HistoryQuery, operations::*, *};
use support::*;

fn record(store: &Store, directory: &std::path::Path, name: &str, source: &str) -> String {
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: directory.into(),
            name: name.into(),
            contents: b"query fixture".to_vec(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    store
        .append_history(&result, source, "Create file")
        .unwrap()
        .id
}

#[test]
fn history_query_combines_search_source_status_category_and_dates() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let first = record(&store, root.path(), "Alpha.txt", "manual");
    record(&store, root.path(), "Beta.txt", "ai");
    let mut query = HistoryQuery {
        search: "ALPHA".into(),
        source: Some("manual".into()),
        status: Some("success".into()),
        category: Some("create-file".into()),
        ..Default::default()
    };
    let page = store.history_page(&query).unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.records[0].id, first);
    query.status = Some("failed".into());
    assert!(store.history(&query).unwrap().is_empty());
    query.status = None;
    query.category = Some("rename".into());
    assert_eq!(store.history_page(&query).unwrap().total, 0);
    query.category = None;
    query.from_ms = Some(i64::MAX);
    assert_eq!(store.history_page(&query).unwrap().total, 0);
    query.from_ms = None;
    query.to_ms = Some(0);
    assert_eq!(store.history_page(&query).unwrap().total, 0);
    query.to_ms = None;
    query.search = "%' OR 1=1 --".into();
    assert_eq!(store.history_page(&query).unwrap().total, 0);
}

#[test]
fn history_page_counts_and_clamps_deleted_last_page_without_changing_history_api() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    for name in ["one.txt", "two.txt", "three.txt"] {
        record(&store, root.path(), name, "manual");
    }
    let mut query = HistoryQuery {
        limit: 2,
        offset: 2,
        ..Default::default()
    };
    let page = store.history_page(&query).unwrap();
    assert_eq!((page.total, page.offset, page.records.len()), (3, 2, 1));
    store.delete_history(&page.records[0].id).unwrap();
    let page = store.history_page(&query).unwrap();
    assert_eq!((page.total, page.offset, page.records.len()), (2, 0, 2));
    // 既有 history 调用者的 offset 合同不因页面回退而变化。
    assert!(store.history(&query).unwrap().is_empty());
    query.search = "missing".into();
    let page = store.history_page(&query).unwrap();
    assert_eq!((page.total, page.offset, page.records.len()), (0, 0, 0));
}

#[test]
fn failed_requested_destination_remains_searchable_without_an_output() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let target = root.path().join("planned-target.txt");
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "planned-target.txt".into(),
            contents: b"new contents".to_vec(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    std::fs::write(&target, b"arrived after preparation").unwrap();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed);
    assert!(result.effects[0].actual_destination.is_none());
    store
        .append_history(&result, "manual", "Create file")
        .unwrap();
    let page = store
        .history_page(&HistoryQuery {
            search: "planned-target.txt".into(),
            status: Some("failed".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(std::fs::read(target).unwrap(), b"arrived after preparation");
}

#[test]
fn confirmed_history_deletion_uses_full_filter_snapshot_and_leaves_files() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let first = record(&store, root.path(), "manual-one", "manual");
    let second = record(&store, root.path(), "manual-two", "manual");
    let ai = record(&store, root.path(), "ai-kept", "ai");
    let query = HistoryQuery {
        source: Some("manual".into()),
        limit: 1,
        offset: 1,
        ..Default::default()
    };
    let deletion = store.prepare_history_deletion(&query).unwrap();
    assert_eq!(deletion.len(), 2);
    let newer = record(&store, root.path(), "manual-after-confirmation", "manual");
    assert_eq!(store.delete_history_confirmed(&deletion).unwrap(), 2);
    for id in [first, second] {
        assert!(store.history_session(&id).unwrap().is_none());
    }
    for id in [ai, newer] {
        assert!(store.history_session(&id).unwrap().is_some());
    }
    assert!(root.path().join("manual-one").exists());
    assert_eq!(store.delete_history_confirmed(&deletion).unwrap(), 0);
    let empty = store
        .prepare_history_deletion(&HistoryQuery {
            search: "%' OR 1=1 --".into(),
            ..Default::default()
        })
        .unwrap();
    assert!(empty.is_empty());
}

#[test]
fn history_deletion_rejects_a_snapshot_changed_by_undo() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let id = record(&store, root.path(), "undo-me", "manual");
    let deletion = store
        .prepare_history_deletion(&HistoryQuery::default())
        .unwrap();
    let session = store.history_session(&id).unwrap().unwrap();
    aether_core::history::undo_session(
        &store,
        &id,
        session.revision,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
    )
    .unwrap();
    assert_eq!(
        store.delete_history_confirmed(&deletion).unwrap_err().kind,
        AppErrorKind::Conflict
    );
    assert!(store.history_session(&id).unwrap().is_some());
}
