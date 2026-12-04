mod support;
use aether_core::{operations::*, platform::AtomicFs, *};
use std::{
    ffi::OsStr,
    fs::File,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use support::*;

fn prepare(paths: &[PathBuf]) -> OperationPlan {
    prepare_permanent_delete(
        &paths
            .iter()
            .map(|path| (path.clone(), ObjectIdentity::read(path).unwrap()))
            .collect::<Vec<_>>(),
        &CancelToken::new(),
    )
    .unwrap()
}

#[test]
fn deletes_only_confirmed_inventory_and_never_follows_symlinks() {
    let root = tempfile::tempdir().unwrap();
    let selected = root.path().join("selected");
    let outside = root.path().join("outside");
    std::fs::create_dir(&selected).unwrap();
    std::fs::create_dir(selected.join("nested")).unwrap();
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(selected.join("nested/file"), b"payload").unwrap();
    std::fs::write(outside.join("keep"), b"keep").unwrap();
    symlink(&outside, selected.join("link")).unwrap();
    symlink(root.path().join("missing"), selected.join("dangling")).unwrap();
    let plan = prepare(std::slice::from_ref(&selected));
    assert_eq!(
        plan.deletion_summary(),
        Some(DeletionSummary { items: 5, bytes: 7 })
    );
    let store = Store::open_memory().unwrap();
    let result = execute_recorded_operation(
        &store,
        &plan.confirm(),
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        "manual",
        "Delete permanently",
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert_eq!(result.effects[0].outcome, ItemOutcome::Deleted);
    assert!(matches!(
        result.effects[0].undo,
        UndoEligibility::Unavailable(_)
    ));
    assert!(!selected.exists());
    assert_eq!(std::fs::read(outside.join("keep")).unwrap(), b"keep");
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    let history = store
        .history_session(&result.operation_id)
        .unwrap()
        .unwrap();
    assert_eq!(history.category, "delete");
    assert_eq!(history.status, "success");
    assert!(!history.can_undo);
    assert_eq!(history.effects[0].outcome, ItemOutcome::Deleted);
    assert!(store.active_operations().unwrap().is_empty());
}

#[test]
fn a_changed_descendant_rejects_the_whole_batch_before_any_delete() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("first");
    let second = root.path().join("second");
    std::fs::write(&first, b"keep").unwrap();
    std::fs::create_dir(&second).unwrap();
    std::fs::write(second.join("file"), b"old").unwrap();
    let plan = prepare(&[first.clone(), second.clone()]).confirm();
    std::fs::write(second.join("file"), b"changed payload").unwrap();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed);
    assert!(first.exists());
    assert_eq!(
        std::fs::read(second.join("file")).unwrap(),
        b"changed payload"
    );
}

#[test]
fn a_new_child_is_not_included_after_confirmation() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("old"), b"keep").unwrap();
    let plan = prepare(std::slice::from_ref(&folder)).confirm();
    std::fs::write(folder.join("new"), b"keep").unwrap();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed);
    assert_eq!(std::fs::read_dir(folder).unwrap().count(), 2);
}

#[test]
fn cancel_before_execution_changes_nothing_and_cancel_mid_tree_reports_partial() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    for name in ["a", "b"] {
        std::fs::write(folder.join(name), b"payload").unwrap();
    }
    let plan = prepare(std::slice::from_ref(&folder)).confirm();
    let cancel = CancelToken::new();
    cancel.cancel();
    let result = execute_operation(
        &plan,
        &TestAtomic,
        &TestTrash::new(),
        &OperationContext::new(cancel),
    );
    assert_eq!(result.state, TaskState::Cancelled);
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
    let cancel = CancelToken::new();
    let sink_cancel = cancel.clone();
    let context = OperationContext {
        cancel,
        progress: Some(Arc::new(move |progress| {
            if progress.phase == "Deleting" {
                sink_cancel.cancel();
            }
        })),
    };
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &context);
    assert_eq!(result.state, TaskState::Partial, "{result:?}");
    assert_eq!(
        result.effects[0].error.as_ref().unwrap().code,
        "PartiallyDeleted"
    );
    assert!(result.effects[0].source_retained);
    assert!(!folder.join("a").exists());
    assert_eq!(std::fs::read(folder.join("b")).unwrap(), b"payload");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
}

struct SwapAtCapture {
    source: PathBuf,
    saved: PathBuf,
    armed: Mutex<bool>,
}
impl AtomicFs for SwapAtCapture {
    type Dir = File;
    fn clone_dir_file(&self, d: &File) -> Result<File> {
        TestAtomic.clone_dir_file(d)
    }
    fn open_root(&self, p: &Path) -> Result<File> {
        TestAtomic.open_root(p)
    }
    fn open_child_no_follow(&self, p: &File, n: &OsStr) -> Result<File> {
        TestAtomic.open_child_no_follow(p, n)
    }
    fn create_new_file(&self, p: &File, n: &OsStr) -> Result<File> {
        TestAtomic.create_new_file(p, n)
    }
    fn create_new_dir(&self, p: &File, n: &OsStr) -> Result<File> {
        TestAtomic.create_new_dir(p, n)
    }
    fn directory_path(&self, p: &File) -> Result<PathBuf> {
        TestAtomic.directory_path(p)
    }
    fn rename_no_replace(&self, p: &File, n: &OsStr, t: &File, d: &OsStr) -> Result<()> {
        let mut armed = self.armed.lock().unwrap();
        if *armed && n == self.source.file_name().unwrap() {
            *armed = false;
            std::fs::rename(&self.source, &self.saved).unwrap();
            std::fs::write(&self.source, b"unconfirmed").unwrap();
        }
        TestAtomic.rename_no_replace(p, n, t, d)
    }
}

#[test]
fn leaf_swapped_at_capture_is_restored_without_deleting_replacement() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let saved = root.path().join("saved");
    std::fs::write(&source, b"approved").unwrap();
    let plan = prepare(std::slice::from_ref(&source)).confirm();
    let atomic = SwapAtCapture {
        source: source.clone(),
        saved: saved.clone(),
        armed: Mutex::new(true),
    };
    let result = execute_operation(&plan, &atomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed);
    assert_eq!(std::fs::read(source).unwrap(), b"unconfirmed");
    assert_eq!(std::fs::read(saved).unwrap(), b"approved");
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 2);
}

#[test]
fn stale_selection_roots_overlaps_and_unsnapshotted_delete_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("folder");
    let child = folder.join("child");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(&child, b"old").unwrap();
    let snapshots = vec![
        (folder.clone(), ObjectIdentity::read(&folder).unwrap()),
        (child.clone(), ObjectIdentity::read(&child).unwrap()),
    ];
    assert!(prepare_permanent_delete(&snapshots, &CancelToken::new()).is_err());
    let snapshot = snapshots[1].clone();
    std::fs::write(&child, b"new content").unwrap();
    assert!(prepare_permanent_delete(&[snapshot], &CancelToken::new()).is_err());
    let filesystem_root = root.path().ancestors().last().unwrap();
    assert!(
        prepare_permanent_delete(
            &[(
                filesystem_root.to_path_buf(),
                ObjectIdentity::read(filesystem_root).unwrap()
            )],
            &CancelToken::new()
        )
        .is_err()
    );
    assert!(
        prepare_operation(
            FileOperation::Delete {
                sources: vec![child]
            },
            ConflictStrategy::Abort
        )
        .is_err()
    );
}

#[test]
fn permanently_delete_is_disabled_by_default_and_legacy_settings_migrate_safely() {
    let store = Store::open_memory().unwrap();
    let mut settings = Settings::default();
    assert!(!settings.bool("enablePermanentDelete"));
    settings.values.remove("enablePermanentDelete");
    store.save_settings(&settings, settings.revision).unwrap();
    let mut settings = store.load_settings().unwrap();
    assert!(!settings.bool("enablePermanentDelete"));
    settings.set("enablePermanentDelete", true.into()).unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    assert!(store.load_settings().unwrap().bool("enablePermanentDelete"));
}
