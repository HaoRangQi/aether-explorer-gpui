#[path = "archive/encoder.rs"]
mod encoder;
mod support;
use aether_core::{
    OperationContext, Store, TaskState,
    ai::{ApprovedInputs, execute_plan, execute_recorded_plan_with_archive, parse_plan},
};
use encoder::{Behavior, TestEncoder};
use support::{TestAtomic, TestTrash};

fn plan(root: &std::path::Path) -> aether_core::ai::ConfirmedAiPlan {
    let path = root.join("input.txt");
    std::fs::write(&path, b"approved AI content").unwrap();
    let inputs = ApprovedInputs::capture(&[path], &[root.into()]).unwrap();
    parse_plan(r#"{"schemaVersion":1,"summary":"ZIP with reviewed provider","operations":[{"type":"compress","id":"archive","sources":["input:0"],"destination":"dir:0","name":"result.zip"}]}"#,&inputs).unwrap().confirm()
}

#[test]
fn legacy_ai_compression_cannot_bypass_plugin_selection() {
    let root = tempfile::tempdir().unwrap();
    let results = execute_plan(
        &plan(root.path()),
        &TestAtomic,
        &TestTrash::new(),
        &OperationContext::default(),
    )
    .unwrap();
    assert_eq!(results[0].state, TaskState::Failed);
    assert_eq!(
        results[0].effects[0].error.as_ref().unwrap().code,
        "archive.provider_required"
    );
    assert!(!root.path().join("result.zip").exists());
}

#[test]
fn ai_archive_uses_the_injected_encoder_and_the_existing_history_source() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let results = execute_recorded_plan_with_archive(
        &store,
        &plan(root.path()),
        &TestAtomic,
        &TestTrash::new(),
        &OperationContext::default(),
        &TestEncoder::default(),
    )
    .unwrap();
    assert_eq!(results[0].state, TaskState::Succeeded, "{:?}", results[0]);
    let record = store
        .history_session(&results[0].operation_id)
        .unwrap()
        .unwrap();
    assert_eq!(record.source, "ai");
    assert!(root.path().join("result.zip").is_file());
}

#[test]
fn ai_archive_rejects_invalid_guest_output_without_falling_back() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open_memory().unwrap();
    let results = execute_recorded_plan_with_archive(
        &store,
        &plan(root.path()),
        &TestAtomic,
        &TestTrash::new(),
        &OperationContext::default(),
        &TestEncoder::new(Behavior::AlterContents),
    )
    .unwrap();
    assert_eq!(results[0].state, TaskState::Failed);
    assert!(!root.path().join("result.zip").exists());
}
