use aether_core::{
    CancelToken, OperationContext, TaskState,
    ai::{ApprovedInputs, execute_plan, parse_plan},
    platform::{TrashReceipt, TrashService},
};
use aether_platform_macos::MacAtomicFs;
struct NoTrash;
impl TrashService for NoTrash {
    fn trash(&self, _: &std::path::Path) -> aether_core::Result<TrashReceipt> {
        panic!("Fixture never authorizes Trash")
    }
}

#[test]
fn ai_dependency_uses_actual_created_directory_and_moved_result() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("source.txt");
    std::fs::write(&source, b"fixture bytes").unwrap();
    let inputs =
        ApprovedInputs::capture(std::slice::from_ref(&source), &[temp.path().to_owned()]).unwrap();
    let plan=parse_plan(r#"{"schemaVersion":1,"summary":"Organize","operations":[{"type":"create_directory","id":"folder","parent":"dir:0","name":"organized"},{"type":"move","id":"moved","source":"input:0","destination":"result:folder"},{"type":"rename","id":"renamed","source":"result:moved","new_name":"done.txt"}]}"#,&inputs).unwrap().confirm();
    let results = execute_plan(
        &plan,
        &MacAtomicFs,
        &NoTrash,
        &OperationContext::new(CancelToken::new()),
    )
    .unwrap();
    assert_eq!(results.len(), 3);
    assert!(results.iter().all(|r| r.state == TaskState::Succeeded));
    assert!(!source.exists());
    assert_eq!(
        std::fs::read(temp.path().join("organized/done.txt")).unwrap(),
        b"fixture bytes"
    );
}

#[test]
fn a_failed_dependent_step_keeps_prior_actual_effects() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("source.txt");
    std::fs::write(&source, b"fixture bytes").unwrap();
    let inputs =
        ApprovedInputs::capture(std::slice::from_ref(&source), &[temp.path().to_owned()]).unwrap();
    let plan=parse_plan(r#"{"schemaVersion":1,"summary":"Rename twice","operations":[{"type":"rename","id":"first","source":"input:0","new_name":"first.txt"},{"type":"rename","id":"second","source":"result:first","new_name":"blocked.txt"}]}"#,&inputs).unwrap().confirm();
    std::fs::write(temp.path().join("blocked.txt"), b"other user file").unwrap();
    let results = execute_plan(
        &plan,
        &MacAtomicFs,
        &NoTrash,
        &OperationContext::new(CancelToken::new()),
    )
    .unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].state, TaskState::Succeeded);
    assert!(!results[0].effects.is_empty());
    assert_eq!(results[1].state, TaskState::Failed);
    assert_eq!(
        std::fs::read(temp.path().join("first.txt")).unwrap(),
        b"fixture bytes"
    );
    assert_eq!(
        std::fs::read(temp.path().join("blocked.txt")).unwrap(),
        b"other user file"
    );
}

#[test]
fn ai_plan_records_success_and_failure_for_history_and_recovery() {
    let temp = tempfile::tempdir().unwrap();
    let store = aether_core::Store::open_memory().unwrap();
    let source = temp.path().join("source.txt");
    std::fs::write(&source, b"fixture bytes").unwrap();
    let inputs =
        ApprovedInputs::capture(std::slice::from_ref(&source), &[temp.path().to_owned()]).unwrap();
    let plan = parse_plan(r#"{"schemaVersion":1,"summary":"Rename twice","operations":[{"type":"rename","id":"first","source":"input:0","new_name":"first.txt"},{"type":"rename","id":"second","source":"result:first","new_name":"blocked.txt"}]}"#, &inputs).unwrap().confirm();
    std::fs::write(temp.path().join("blocked.txt"), b"unrelated").unwrap();
    let results = aether_core::ai::execute_recorded_plan(
        &store,
        &plan,
        &MacAtomicFs,
        &NoTrash,
        &OperationContext::default(),
    )
    .unwrap();
    assert_eq!(results[0].state, TaskState::Succeeded);
    assert_eq!(results[1].state, TaskState::Failed);
    let history = store
        .history(&aether_core::history::HistoryQuery::default())
        .unwrap();
    assert_eq!(
        history.len(),
        2,
        "both AI steps need the same persistent journal as manual actions"
    );
    assert!(history.iter().all(|item| item.source == "ai"));
    let first = history
        .iter()
        .find(|item| item.id == results[0].operation_id)
        .unwrap();
    assert!(first.can_undo);
    assert_eq!(
        first.effects[0].actual_destination.as_deref(),
        Some(
            temp.path()
                .join("first.txt")
                .canonicalize()
                .unwrap()
                .as_path()
        )
    );
    assert!(store.active_operations().unwrap().is_empty());
    assert_eq!(
        std::fs::read(temp.path().join("blocked.txt")).unwrap(),
        b"unrelated"
    );
}
