mod support;

use aether_core::{history::*, operations::*, *};
use rusqlite::{Connection, params};
use std::path::{Path, PathBuf};
use support::{TestAtomic, TestTrash};

struct Fixture {
    _root: tempfile::TempDir,
    store: Store,
    database: Connection,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("history.sqlite3");
        let store = Store::open(&path).unwrap();
        let database = Connection::open(path).unwrap();
        Self {
            _root: root,
            store,
            database,
        }
    }

    fn record(
        &self,
        mut effects: Vec<OperationEffect>,
        source: &str,
        state: TaskState,
        timestamp_ms: i64,
    ) -> HistorySession {
        let id = uuid::Uuid::new_v4().to_string();
        for (index, effect) in effects.iter_mut().enumerate() {
            effect.operation_id = id.clone();
            effect.item_id = index.to_string();
        }
        let mut session = self
            .store
            .append_history(
                &OperationResult {
                    operation_id: id,
                    state,
                    effects,
                    warnings: Vec::new(),
                },
                source,
                "Transfer fixture",
            )
            .unwrap();
        self.database
            .execute(
                "UPDATE operation_sessions SET timestamp_ms=?1,
                 payload_json=json_set(payload_json,'$.timestamp_ms',?1) WHERE id=?2",
                params![timestamp_ms, session.id],
            )
            .unwrap();
        session.timestamp_ms = timestamp_ms;
        session
    }

    fn copy_to(&self, directory: &Path, timestamp_ms: i64) -> HistorySession {
        self.record(
            vec![effect(
                ActionKind::Copy,
                ItemOutcome::Copied,
                directory.join("output"),
            )],
            "manual",
            TaskState::Succeeded,
            timestamp_ms,
        )
    }
}

fn effect(action: ActionKind, outcome: ItemOutcome, output: PathBuf) -> OperationEffect {
    OperationEffect {
        operation_id: String::new(),
        item_id: String::new(),
        action,
        source: Some(PathBuf::from("/source/input")),
        requested_destination: Some(PathBuf::from("/requested/input")),
        actual_destination: Some(output),
        source_before: None,
        source_after: None,
        destination_before: None,
        destination_after: None,
        source_parent_identity: None,
        destination_parent_identity: None,
        outcome,
        source_retained: true,
        overwritten: false,
        error: None,
        undo: UndoEligibility::Unavailable("Fixture has no filesystem output".into()),
        undo_state: UndoState::Unavailable,
        outputs: Vec::new(),
        warnings: Vec::new(),
        undo_completed: Vec::new(),
        undo_pending: None,
    }
}

fn paths(destinations: &[RecentTransferDestination]) -> Vec<PathBuf> {
    destinations.iter().map(|item| item.path.clone()).collect()
}

#[test]
fn recorded_copy_deduplicates_outputs_and_preserves_actual_parent_identity() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("out");
    std::fs::create_dir(&output).unwrap();
    let sources = [root.path().join("a"), root.path().join("b")];
    for source in &sources {
        std::fs::write(source, b"payload").unwrap();
    }
    std::fs::write(output.join("a"), b"existing").unwrap();
    let store = Store::open_memory().unwrap();
    let plan = prepare_operation(
        FileOperation::Copy {
            sources: sources.to_vec(),
            target_dir: output.clone(),
        },
        ConflictStrategy::KeepBoth,
    )
    .unwrap()
    .confirm();
    let result = execute_recorded_operation(
        &store,
        &plan,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        "manual",
        "Copy selected files",
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded);
    let destinations = store.recent_transfer_destinations(8).unwrap();
    assert_eq!(paths(&destinations), vec![output.canonicalize().unwrap()]);
    assert_eq!(
        destinations[0].identity,
        result.effects[0].destination_parent_identity
    );
    assert!(destinations[0].identity.is_some());
    assert_eq!(
        destinations[0].timestamp_ms,
        store
            .history_session(&result.operation_id)
            .unwrap()
            .unwrap()
            .timestamp_ms
    );
}

#[test]
fn partial_history_uses_successful_copy_move_effects_only() {
    let fixture = Fixture::new();
    let cases = [
        (ActionKind::Copy, ItemOutcome::Copied, "/copied/a"),
        (ActionKind::Move, ItemOutcome::Moved, "/moved/a"),
        (
            ActionKind::Move,
            ItemOutcome::CopiedCrossDevice,
            "/cross-device/a",
        ),
        (ActionKind::Copy, ItemOutcome::Failed, "/failed/a"),
        (ActionKind::Move, ItemOutcome::Cancelled, "/cancelled/a"),
        (
            ActionKind::Copy,
            ItemOutcome::SkippedConflict,
            "/skipped-conflict/a",
        ),
        (
            ActionKind::Move,
            ItemOutcome::SkippedSameDirectory,
            "/same-directory/a",
        ),
        (ActionKind::CreateFile, ItemOutcome::Created, "/created/a"),
        (ActionKind::Rename, ItemOutcome::Renamed, "/renamed/a"),
        (ActionKind::Extract, ItemOutcome::Copied, "/extracted/a"),
        (ActionKind::Copy, ItemOutcome::Created, "/wrong-outcome/a"),
    ];
    let mut effects: Vec<_> = cases
        .into_iter()
        .map(|(action, outcome, path)| effect(action, outcome, path.into()))
        .collect();
    let mut missing_output = effect(ActionKind::Copy, ItemOutcome::Copied, "/unused/a".into());
    missing_output.actual_destination = None;
    effects.push(missing_output);
    fixture.record(effects, "manual", TaskState::Partial, 10);
    let destinations = fixture.store.recent_transfer_destinations(8).unwrap();
    assert_eq!(
        paths(&destinations),
        ["/copied", "/moved", "/cross-device"].map(PathBuf::from)
    );
    assert!(destinations.iter().all(|item| item.identity.is_none()));
}

#[test]
fn latest_success_wins_across_sessions_without_merging_same_named_directories() {
    let fixture = Fixture::new();
    let first = Path::new("/one/Archive");
    let second = Path::new("/two/Archive");
    fixture.copy_to(first, 10);
    fixture.copy_to(second, 20);
    let identity = ObjectIdentity::read(fixture._root.path()).unwrap();
    let mut newest = effect(ActionKind::Move, ItemOutcome::Moved, first.join("new"));
    newest.destination_parent_identity = Some(identity.clone());
    fixture.record(vec![newest], "manual", TaskState::Succeeded, 30);
    let destinations = fixture.store.recent_transfer_destinations(8).unwrap();
    assert_eq!(paths(&destinations), vec![first, second]);
    assert_eq!(destinations[0].timestamp_ms, 30);
    assert_eq!(destinations[0].identity, Some(identity));
    assert_eq!(destinations[1].timestamp_ms, 20);
    assert_eq!(
        paths(&fixture.store.recent_transfer_destinations(1).unwrap()),
        vec![first]
    );
}

#[test]
fn native_manual_filter_ignores_newer_ai_and_imported_transfers() {
    let fixture = Fixture::new();
    fixture.copy_to(Path::new("/manual"), 10);
    fixture.record(
        vec![effect(
            ActionKind::Copy,
            ItemOutcome::Copied,
            "/ai/a".into(),
        )],
        "ai",
        TaskState::Succeeded,
        30,
    );
    let imported = fixture.copy_to(Path::new("/imported"), 40);
    fixture
        .database
        .execute(
            "UPDATE operation_sessions SET origin='LegacyImport',can_undo=0,
             payload_json=json_set(payload_json,'$.origin','LegacyImport','$.can_undo',json('false'))
             WHERE id=?1",
            [imported.id],
        )
        .unwrap();
    assert_eq!(
        paths(&fixture.store.recent_transfer_destinations(8).unwrap()),
        vec![PathBuf::from("/manual")]
    );
}

#[test]
fn only_successfully_undone_effects_stop_contributing() {
    let fixture = Fixture::new();
    let states = [
        UndoState::NotRequested,
        UndoState::Running,
        UndoState::Failed,
        UndoState::Skipped,
        UndoState::Cancelled,
        UndoState::Unavailable,
        UndoState::Succeeded,
    ];
    let effects = states
        .into_iter()
        .enumerate()
        .map(|(index, state)| {
            let mut item = effect(
                ActionKind::Copy,
                ItemOutcome::Copied,
                PathBuf::from(format!("/target-{index}/a")),
            );
            item.undo_state = state;
            item
        })
        .collect();
    fixture.record(effects, "manual", TaskState::Succeeded, 10);
    assert_eq!(
        paths(&fixture.store.recent_transfer_destinations(8).unwrap()),
        (0..6)
            .map(|index| PathBuf::from(format!("/target-{index}")))
            .collect::<Vec<_>>()
    );
}

#[test]
fn real_undo_removes_the_last_successful_transfer_contribution() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    let output = root.path().join("out");
    std::fs::write(&source, b"payload").unwrap();
    std::fs::create_dir(&output).unwrap();
    let store = Store::open_memory().unwrap();
    let trash = TestTrash::new();
    let plan = prepare_operation(
        FileOperation::Copy {
            sources: vec![source],
            target_dir: output,
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_recorded_operation(
        &store,
        &plan,
        &TestAtomic,
        &trash,
        &Default::default(),
        "manual",
        "Copy for undo",
    )
    .unwrap();
    assert_eq!(store.recent_transfer_destinations(8).unwrap().len(), 1);
    let session = store
        .history_session(&result.operation_id)
        .unwrap()
        .unwrap();
    let undone = undo_session(
        &store,
        &session.id,
        session.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(undone.status, "undone");
    assert!(store.recent_transfer_destinations(8).unwrap().is_empty());
}

#[test]
fn deletion_falls_back_to_an_older_contribution_then_removes_the_destination() {
    let fixture = Fixture::new();
    let old = fixture.copy_to(Path::new("/target"), 10);
    let latest = fixture.copy_to(Path::new("/target"), 20);
    fixture.store.delete_history(&latest.id).unwrap();
    let destinations = fixture.store.recent_transfer_destinations(8).unwrap();
    assert_eq!(destinations.len(), 1);
    assert_eq!(destinations[0].timestamp_ms, 10);
    fixture.store.delete_history(&old.id).unwrap();
    assert!(
        fixture
            .store
            .recent_transfer_destinations(8)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn retention_removes_old_transfer_destinations_without_changing_schema() {
    let fixture = Fixture::new();
    fixture.copy_to(Path::new("/expired"), 1);
    fixture.copy_to(Path::new("/current"), aether_core::storage::now_ms());
    assert_eq!(fixture.store.purge_history(1, 1000).unwrap(), 1);
    assert_eq!(
        paths(&fixture.store.recent_transfer_destinations(8).unwrap()),
        vec![PathBuf::from("/current")]
    );
    let version: i64 = fixture
        .database
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(
        version,
        i64::from(aether_core::storage::DATABASE_SCHEMA_VERSION)
    );
}

#[test]
fn distinct_destinations_are_found_beyond_a_page_of_duplicate_sessions() {
    let fixture = Fixture::new();
    fixture.copy_to(Path::new("/older-distinct"), 1);
    for timestamp in 2..=142 {
        fixture.copy_to(Path::new("/recent-repeated"), timestamp);
    }
    assert_eq!(
        paths(&fixture.store.recent_transfer_destinations(2).unwrap()),
        ["/recent-repeated", "/older-distinct"].map(PathBuf::from)
    );
}

#[test]
fn non_utf8_directories_with_the_same_display_name_remain_distinct() {
    let fixture = Fixture::new();
    let first = Path::new("/offline").join(support::non_unicode_name("", 0xff));
    let second = Path::new("/offline").join(support::non_unicode_name("", 0xfe));
    assert_eq!(first.to_string_lossy(), second.to_string_lossy());
    fixture.copy_to(&first, 10);
    fixture.copy_to(&second, 20);
    fixture.copy_to(&first, 30);
    assert_eq!(
        paths(&fixture.store.recent_transfer_destinations(8).unwrap()),
        vec![first, second]
    );
}

#[test]
fn limit_zero_returns_nothing_and_large_limits_are_capped_at_32() {
    let fixture = Fixture::new();
    for index in 0..40 {
        fixture.copy_to(&PathBuf::from(format!("/target-{index}")), index + 1);
    }
    assert!(
        fixture
            .store
            .recent_transfer_destinations(0)
            .unwrap()
            .is_empty()
    );
    let destinations = fixture
        .store
        .recent_transfer_destinations(usize::MAX)
        .unwrap();
    assert_eq!(destinations.len(), 32);
    assert_eq!(destinations[0].path, Path::new("/target-39"));
    assert_eq!(destinations[31].path, Path::new("/target-8"));
}
