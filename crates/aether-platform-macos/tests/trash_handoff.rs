use aether_core::{
    AppError, AppErrorKind, ConflictStrategy, Location, ObjectIdentity, Result, Store, TaskState,
    history::undo_session,
    operations::{FileOperation, execute_operation, execute_recorded_operation, prepare_operation},
    platform::{TrashReceipt, TrashService},
};
use aether_platform_macos::{MacAtomicFs, MacTrash};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::OnceLock,
};
use uuid::Uuid;

struct FixtureTrash<F>(F);

impl<F: Fn(&Path) -> Result<TrashReceipt> + Send + Sync> TrashService for FixtureTrash<F> {
    fn trash(&self, path: &Path) -> Result<TrashReceipt> {
        (self.0)(path)
    }
}

fn shared_parent(root: &Path) -> PathBuf {
    let shared = root.canonicalize().unwrap().join("shared");
    fs::create_dir_all(shared.join("private")).unwrap();
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o770)).unwrap();
    shared
}

fn create_fixture(shared: &Path) -> FileOperation {
    FileOperation::CreateFile {
        parent: shared.join("private"),
        name: "fixture.txt".into(),
        contents: b"new".to_vec(),
    }
}

#[test]
fn undo_create_hands_off_only_the_recorded_file_outside_the_shared_parent() {
    let root = tempfile::tempdir().unwrap();
    let shared = shared_parent(root.path());
    let original = shared.join("private/fixture.txt");
    let collected = root.path().join("collected");
    let expected = OnceLock::<ObjectIdentity>::new();
    let trash = FixtureTrash(|path: &Path| -> Result<TrashReceipt> {
        assert!(!path.starts_with(&shared));
        assert!(
            expected
                .get()
                .unwrap()
                .same_object(&ObjectIdentity::read(path)?)
        );
        fs::rename(path, &collected).unwrap();
        Ok(TrashReceipt {
            original: path.to_owned(),
            restore_token: None,
        })
    });
    let store = Store::open_memory().unwrap();
    let plan = prepare_operation(create_fixture(&shared), ConflictStrategy::Abort)
        .unwrap()
        .confirm();
    let result = execute_recorded_operation(
        &store,
        &plan,
        &MacAtomicFs,
        &trash,
        &Default::default(),
        "manual",
        "Create fixture",
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    expected
        .set(ObjectIdentity::read(&original).unwrap())
        .unwrap();
    let record = store
        .history_session(&result.operation_id)
        .unwrap()
        .unwrap();
    let undone = undo_session(
        &store,
        &record.id,
        record.revision,
        &MacAtomicFs,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(undone.status, "undone", "{undone:?}");
    assert!(!original.try_exists().unwrap());
    assert_eq!(fs::read(collected).unwrap(), b"new");
}

#[test]
fn replace_reports_the_retained_backup_when_trash_rejects_cleanup() {
    let root = tempfile::tempdir().unwrap();
    let shared = shared_parent(root.path());
    let destination = shared.join("private/fixture.txt");
    fs::write(&destination, b"old").unwrap();
    let old = ObjectIdentity::read(&destination).unwrap();
    let rejected = OnceLock::new();
    let trash = FixtureTrash(|path: &Path| -> Result<TrashReceipt> {
        assert!(!path.starts_with(&shared));
        assert!(old.same_object(&ObjectIdentity::read(path)?));
        let stage = ObjectIdentity::read(path.parent().unwrap())?;
        rejected.set((path.to_owned(), stage)).unwrap();
        Err(AppError::new(
            AppErrorKind::TrashUnsupported,
            "Fixture rejection",
        ))
    });
    let plan = prepare_operation(create_fixture(&shared), ConflictStrategy::Replace)
        .unwrap()
        .confirm();
    let result = execute_operation(&plan, &MacAtomicFs, &trash, &Default::default());
    let (recovery, stage_id) = rejected.get().expect("Old item was not handed to Trash");
    let stage = recovery.parent().unwrap();
    // 仅收回本测试交付的旧文件，清理已核对身份的空暂存目录。
    assert!(stage_id.same_object(&ObjectIdentity::read(stage).unwrap()));
    let suffix = stage
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .strip_prefix(".aether-")
        .unwrap();
    Uuid::parse_str(suffix).unwrap();
    assert!(old.same_object(&ObjectIdentity::read(recovery).unwrap()));
    assert_eq!(fs::read(recovery).unwrap(), b"old");
    fs::remove_file(recovery).unwrap();
    fs::remove_dir(stage).unwrap();

    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert_eq!(fs::read(destination).unwrap(), b"new");
    let effect = &result.effects[0];
    assert!(effect.overwritten);
    assert!(
        effect.warnings.iter().any(|warning| {
            warning.code == "CleanupPending"
                && warning.location == Some(Location::Local(recovery.clone()))
        }),
        "{effect:?}"
    );
}

#[test]
fn shared_ancestor_requires_a_separate_trusted_stage_and_restores_on_failure() {
    let root = tempfile::tempdir().unwrap();
    let shared = shared_parent(root.path());
    let source = shared.join("private/fixture.txt");
    fs::write(&source, b"approved").unwrap();
    let expected = ObjectIdentity::read(&source).unwrap();
    let trash = FixtureTrash(|path: &Path| {
        assert!(!path.starts_with(&shared));
        assert!(expected.same_object(&ObjectIdentity::read(path)?));
        Err(AppError::new(
            AppErrorKind::TrashUnsupported,
            "Fixture rejection",
        ))
    });
    let plan = prepare_operation(
        FileOperation::Trash {
            sources: vec![source.clone()],
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &MacAtomicFs, &trash, &Default::default());
    assert_eq!(result.state, TaskState::Failed);
    let error = result.effects[0].error.as_ref().unwrap();
    assert_eq!(error.detail, "Fixture rejection");
    assert_eq!(error.location, Some(Location::Local(source.clone())));
    assert_eq!(fs::read(&source).unwrap(), b"approved");
    assert!(expected.same_object(&ObjectIdentity::read(&source).unwrap()));
}

#[test]
fn failed_restore_reports_the_recovery_item_without_overwriting_the_new_file() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("fixture.txt");
    fs::write(&source, b"approved").unwrap();
    let expected = ObjectIdentity::read(&source).unwrap();
    let trash = FixtureTrash(|_: &Path| {
        fs::write(&source, b"new occupant").unwrap();
        Err(AppError::new(
            AppErrorKind::TrashUnsupported,
            "Fixture rejection",
        ))
    });
    let plan = prepare_operation(
        FileOperation::Trash {
            sources: vec![source.clone()],
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &MacAtomicFs, &trash, &Default::default());
    assert_eq!(result.state, TaskState::Failed);
    assert_eq!(fs::read(&source).unwrap(), b"new occupant");
    assert!(!result.effects[0].source_retained);
    let error = result.effects[0].error.as_ref().unwrap();
    assert_eq!(error.code, "operation.recovery_retained");
    let Some(Location::Local(recovery)) = &error.location else {
        panic!("{error:?}")
    };
    assert_eq!(fs::read(recovery).unwrap(), b"approved");
    assert!(expected.same_object(&ObjectIdentity::read(recovery).unwrap()));
}

#[test]
fn failed_handoff_never_restores_or_advertises_a_different_item() {
    for replace in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("fixture.txt");
        let collected = root.path().join("collected");
        fs::write(&source, b"approved").unwrap();
        let other = OnceLock::new();
        let trash = FixtureTrash(|path: &Path| {
            fs::rename(path, &collected).unwrap();
            fs::write(path, b"unrelated").unwrap();
            other.set(path.to_owned()).unwrap();
            Err(AppError::new(AppErrorKind::TrashUnsupported, "Fixture rejection").at(path))
        });
        let (operation, strategy) = if replace {
            (
                FileOperation::CreateFile {
                    parent: root.path().to_owned(),
                    name: "fixture.txt".into(),
                    contents: b"new".to_vec(),
                },
                ConflictStrategy::Replace,
            )
        } else {
            (
                FileOperation::Trash {
                    sources: vec![source.clone()],
                },
                ConflictStrategy::Abort,
            )
        };
        let plan = prepare_operation(operation, strategy).unwrap().confirm();
        let result = execute_operation(&plan, &MacAtomicFs, &trash, &Default::default());
        let effect = &result.effects[0];
        if replace {
            assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
            assert_eq!(fs::read(&source).unwrap(), b"new");
            assert_eq!(effect.warnings[0].code, "CleanupPending");
            assert!(effect.warnings[0].location.is_none());
        } else {
            assert_eq!(result.state, TaskState::Failed, "{result:?}");
            assert!(!source.try_exists().unwrap());
            let error = effect.error.as_ref().unwrap();
            assert_eq!(error.code, "operation.recovery_unverified");
            assert!(error.location.is_none());
        }
        assert_eq!(fs::read(&collected).unwrap(), b"approved");
        assert_eq!(fs::read(other.get().unwrap()).unwrap(), b"unrelated");
    }
}

#[test]
fn native_handoff_refuses_an_untrusted_ancestor_and_leaves_the_item_in_place() {
    let root = tempfile::tempdir().unwrap();
    let source = shared_parent(root.path()).join("private/fixture.txt");
    fs::write(&source, b"approved").unwrap();
    let error = MacTrash.trash(&source).unwrap_err();
    assert_eq!(error.kind, AppErrorKind::TrashUnsupported);
    assert_eq!(fs::read(&source).unwrap(), b"approved");
}

#[test]
fn native_handoff_rejects_an_outdated_identity_before_calling_trash() {
    let root = tempfile::tempdir().unwrap();
    let source = root
        .path()
        .canonicalize()
        .unwrap()
        .join(format!("Aether-{}", Uuid::new_v4()));
    fs::write(&source, b"first").unwrap();
    let expected = ObjectIdentity::read(&source).unwrap();
    fs::write(&source, b"updated contents").unwrap();
    let error = MacTrash.trash_verified(&source, &expected).unwrap_err();
    assert_eq!(error.kind, AppErrorKind::SourceChanged);
    assert_eq!(fs::read(&source).unwrap(), b"updated contents");
}
