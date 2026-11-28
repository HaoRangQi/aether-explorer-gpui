mod support;
use aether_core::{history::undo_session, operations::*, platform::AtomicFs, *};
use std::{
    ffi::OsStr,
    fs::File,
    path::{Path, PathBuf},
    sync::Mutex,
};
use support::*;

struct SwapBeforeRename {
    source: PathBuf,
    saved: PathBuf,
    armed: Mutex<bool>,
}
impl AtomicFs for SwapBeforeRename {
    type Dir = File;
    fn clone_dir_file(&self, p: &File) -> Result<File> {
        TestAtomic.clone_dir_file(p)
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
fn move_rejects_leaf_swapped_at_rename_and_restores_without_overwrite() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let saved = root.path().join("approved");
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    std::fs::write(&source, b"approved").unwrap();
    let plan = prepare_operation(
        FileOperation::Move {
            sources: vec![source.clone()],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let atomic = SwapBeforeRename {
        source: source.clone(),
        saved: saved.clone(),
        armed: Mutex::new(true),
    };
    let result = execute_operation(&plan, &atomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    assert_eq!(
        result.effects[0].error.as_ref().unwrap().kind,
        AppErrorKind::SourceChanged
    );
    assert_eq!(std::fs::read(&source).unwrap(), b"unconfirmed");
    assert_eq!(std::fs::read(&saved).unwrap(), b"approved");
    assert!(!out.join("source").exists());
}

#[test]
fn undo_move_rejects_leaf_swapped_at_rename() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    std::fs::write(&source, b"approved").unwrap();
    let plan = prepare_operation(
        FileOperation::Move {
            sources: vec![source.clone()],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let trash = TestTrash::new();
    let result = execute_operation(&plan, &TestAtomic, &trash, &Default::default());
    let store = Store::open_memory().unwrap();
    let session = store.append_history(&result, "manual", "move").unwrap();
    let atomic = SwapBeforeRename {
        source: out.join("source"),
        saved: out.join("approved"),
        armed: Mutex::new(true),
    };
    let undone = undo_session(
        &store,
        &session.id,
        session.revision,
        &atomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(undone.status, "undo_failed", "{undone:?}");
    assert!(!source.exists());
    assert_eq!(std::fs::read(out.join("source")).unwrap(), b"unconfirmed");
    assert_eq!(std::fs::read(out.join("approved")).unwrap(), b"approved");
}

#[test]
fn confirmed_destination_parent_cannot_be_replaced_by_a_symlink() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("approved");
    let outside = root.path().join("outside");
    std::fs::create_dir(&target).unwrap();
    std::fs::create_dir(&outside).unwrap();
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: target.clone(),
            name: "new".into(),
            contents: b"approved".to_vec(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    std::fs::rename(&target, root.path().join("saved")).unwrap();
    std::os::unix::fs::symlink(&outside, &target).unwrap();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    assert!(!outside.join("new").exists());
}

#[test]
fn compress_rejects_sources_replaced_after_confirmation() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    let output = root.path().join("out.zip");
    std::fs::write(&source, b"approved").unwrap();
    let plan = prepare_operation(
        FileOperation::Compress {
            sources: vec![source.clone()],
            output: output.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    std::fs::rename(&source, root.path().join("saved")).unwrap();
    std::fs::write(&source, b"unconfirmed").unwrap();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    assert!(!output.exists());
}

#[test]
fn zip_directory_swap_after_header_never_reads_private_descendants() {
    use std::io::{Cursor, Read, Seek, SeekFrom, Write};
    struct SwapWriter {
        bytes: Cursor<Vec<u8>>,
        source: PathBuf,
        saved: PathBuf,
        private: PathBuf,
        armed: bool,
    }
    impl Write for SwapWriter {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if self.armed {
                self.armed = false;
                std::fs::rename(&self.source, &self.saved)?;
                std::os::unix::fs::symlink(&self.private, &self.source)?;
            }
            self.bytes.write(bytes)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl Seek for SwapWriter {
        fn seek(&mut self, p: SeekFrom) -> std::io::Result<u64> {
            self.bytes.seek(p)
        }
    }
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    let private = root.path().join("private");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&private).unwrap();
    std::fs::write(source.join("approved.txt"), b"approved").unwrap();
    std::fs::write(private.join("secret.txt"), b"private payload").unwrap();
    let mut writer = SwapWriter {
        bytes: Cursor::new(Vec::new()),
        source: source.clone(),
        saved: root.path().join("saved"),
        private,
        armed: true,
    };
    let result = archive::write_zip(&mut writer, &[source], &[], &Default::default());
    if result.is_ok() {
        let mut zip = zip::ZipArchive::new(Cursor::new(writer.bytes.into_inner())).unwrap();
        for index in 0..zip.len() {
            let mut entry = zip.by_index(index).unwrap();
            let mut contents = Vec::new();
            entry.read_to_end(&mut contents).unwrap();
            assert_ne!(
                contents, b"private payload",
                "unconfirmed directory was read"
            );
        }
    }
}

#[test]
fn trash_captures_and_checks_the_actual_renamed_object() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let saved = root.path().join("approved");
    std::fs::write(&source, b"approved").unwrap();
    let plan = prepare_operation(
        FileOperation::Trash {
            sources: vec![source.clone()],
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let atomic = SwapBeforeRename {
        source: source.clone(),
        saved: saved.clone(),
        armed: Mutex::new(true),
    };
    let trash = TestTrash::new();
    let result = execute_operation(&plan, &atomic, &trash, &Default::default());
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    assert_eq!(std::fs::read(source).unwrap(), b"unconfirmed");
    assert_eq!(std::fs::read(saved).unwrap(), b"approved");
    assert_eq!(std::fs::read_dir(trash.path()).unwrap().count(), 0);
}

struct SwapCopyDirectory {
    source: PathBuf,
    saved: PathBuf,
    private: PathBuf,
    armed: Mutex<bool>,
    opened_private_child: Mutex<bool>,
}
impl AtomicFs for SwapCopyDirectory {
    type Dir = File;
    fn clone_dir_file(&self, p: &File) -> Result<File> {
        TestAtomic.clone_dir_file(p)
    }
    fn open_root(&self, p: &Path) -> Result<File> {
        TestAtomic.open_root(p)
    }
    fn open_child_no_follow(&self, p: &File, n: &OsStr) -> Result<File> {
        TestAtomic.open_child_no_follow(p, n)
    }
    fn create_new_file(&self, p: &File, n: &OsStr) -> Result<File> {
        if n == "secret" {
            *self.opened_private_child.lock().unwrap() = true;
        }
        TestAtomic.create_new_file(p, n)
    }
    fn create_new_dir(&self, p: &File, n: &OsStr) -> Result<File> {
        let result = TestAtomic.create_new_dir(p, n)?;
        let mut armed = self.armed.lock().unwrap();
        if *armed {
            *armed = false;
            std::fs::rename(&self.source, &self.saved).unwrap();
            std::os::unix::fs::symlink(&self.private, &self.source).unwrap();
        }
        Ok(result)
    }
    fn directory_path(&self, p: &File) -> Result<PathBuf> {
        TestAtomic.directory_path(p)
    }
    fn copy_directory_metadata(&self, p: &File, t: &File) -> Result<()> {
        TestAtomic.copy_directory_metadata(p, t)
    }
    fn rename_no_replace(&self, p: &File, n: &OsStr, t: &File, d: &OsStr) -> Result<()> {
        TestAtomic.rename_no_replace(p, n, t, d)
    }
}

#[test]
fn recursive_copy_never_opens_children_through_a_replaced_directory_path() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    let private = root.path().join("private");
    let out = root.path().join("out");
    for directory in [&source, &private, &out] {
        std::fs::create_dir(directory).unwrap();
    }
    std::fs::write(source.join("approved"), b"approved").unwrap();
    std::fs::write(private.join("secret"), b"private payload").unwrap();
    let plan = prepare_operation(
        FileOperation::Copy {
            sources: vec![source.clone()],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let atomic = SwapCopyDirectory {
        source,
        private,
        saved: root.path().join("saved"),
        armed: Mutex::new(true),
        opened_private_child: Mutex::new(false),
    };
    let result = execute_operation(&plan, &atomic, &TestTrash::new(), &Default::default());
    assert!(
        !*atomic.opened_private_child.lock().unwrap(),
        "Copied a child reached through the replacement: {result:?}"
    );
    assert!(!out.join("input/secret").exists());
}

#[test]
fn undo_refuses_foreign_descendants_without_changing_the_output() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    let out = root.path().join("out");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&out).unwrap();
    std::fs::write(source.join("ours"), b"approved").unwrap();
    let plan = prepare_operation(
        FileOperation::Copy {
            sources: vec![source],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let trash = TestTrash::new();
    let result = execute_operation(&plan, &TestAtomic, &trash, &Default::default());
    let store = Store::open_memory().unwrap();
    let session = store.append_history(&result, "manual", "copy").unwrap();
    std::fs::write(out.join("input/foreign"), b"foreign").unwrap();
    let undone = undo_session(
        &store,
        &session.id,
        session.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(undone.status, "undo_failed");
    assert_eq!(std::fs::read(out.join("input/ours")).unwrap(), b"approved");
    assert_eq!(
        std::fs::read(out.join("input/foreign")).unwrap(),
        b"foreign"
    );
    assert_eq!(std::fs::read_dir(trash.path()).unwrap().count(), 0);
}

struct ReplaceStagedFile {
    injected: Mutex<bool>,
    retained: Mutex<Option<PathBuf>>,
}
impl AtomicFs for ReplaceStagedFile {
    type Dir = File;
    fn clone_dir_file(&self, p: &File) -> Result<File> {
        TestAtomic.clone_dir_file(p)
    }
    fn open_root(&self, p: &Path) -> Result<File> {
        TestAtomic.open_root(p)
    }
    fn open_child_no_follow(&self, p: &File, n: &OsStr) -> Result<File> {
        TestAtomic.open_child_no_follow(p, n)
    }
    fn create_new_file(&self, p: &File, n: &OsStr) -> Result<File> {
        let file = TestAtomic.create_new_file(p, n)?;
        if !*self.injected.lock().unwrap() {
            *self.injected.lock().unwrap() = true;
            let path = TestAtomic.directory_path(p)?.join(n);
            let saved = path.with_extension("owned");
            std::fs::rename(&path, &saved).unwrap();
            std::fs::write(&path, b"foreign staged replacement").unwrap();
            *self.retained.lock().unwrap() = Some(path);
        }
        Ok(file)
    }
    fn create_new_dir(&self, p: &File, n: &OsStr) -> Result<File> {
        TestAtomic.create_new_dir(p, n)
    }
    fn directory_path(&self, p: &File) -> Result<PathBuf> {
        TestAtomic.directory_path(p)
    }
    fn rename_no_replace(&self, p: &File, n: &OsStr, t: &File, d: &OsStr) -> Result<()> {
        TestAtomic.rename_no_replace(p, n, t, d)
    }
}
#[test]
fn staged_file_replacement_is_neither_published_nor_deleted_by_cleanup() {
    let root = tempfile::tempdir().unwrap();
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "destination".into(),
            contents: b"approved".to_vec(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let atomic = ReplaceStagedFile {
        injected: Mutex::new(false),
        retained: Mutex::new(None),
    };
    let result = execute_operation(&plan, &atomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    assert!(!root.path().join("destination").exists());
    assert_eq!(
        std::fs::read(atomic.retained.lock().unwrap().as_ref().unwrap()).unwrap(),
        b"foreign staged replacement"
    );
    assert!(
        result.effects[0]
            .warnings
            .iter()
            .any(|warning| warning.code == "CleanupPending")
    );
}

#[test]
fn undo_cannot_restore_into_a_replaced_original_parent() {
    let root = tempfile::tempdir().unwrap();
    let from = root.path().join("from");
    let out = root.path().join("out");
    let foreign = root.path().join("foreign");
    for path in [&from, &out, &foreign] {
        std::fs::create_dir(path).unwrap();
    }
    std::fs::write(from.join("item"), b"owned").unwrap();
    let plan = prepare_operation(
        FileOperation::Move {
            sources: vec![from.join("item")],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let trash = TestTrash::new();
    let result = execute_operation(&plan, &TestAtomic, &trash, &Default::default());
    let store = Store::open_memory().unwrap();
    let history = store.append_history(&result, "manual", "move").unwrap();
    std::fs::rename(&from, root.path().join("old-from")).unwrap();
    std::os::unix::fs::symlink(&foreign, &from).unwrap();
    let undone = undo_session(
        &store,
        &history.id,
        history.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(undone.status, "undo_failed");
    assert!(out.join("item").exists());
    assert!(!foreign.join("item").exists());
}

#[test]
fn old_native_history_without_parent_identity_is_readable_but_cannot_undo() {
    let root = tempfile::tempdir().unwrap();
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: root.path().into(),
            name: "owned".into(),
            contents: b"owned".to_vec(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    let mut serialized = serde_json::to_value(&result).unwrap();
    for effect in serialized["effects"].as_array_mut().unwrap() {
        effect
            .as_object_mut()
            .unwrap()
            .remove("source_parent_identity");
        effect
            .as_object_mut()
            .unwrap()
            .remove("destination_parent_identity");
    }
    let restored: OperationResult = serde_json::from_value(serialized).unwrap();
    let store = Store::open_memory().unwrap();
    let history = store
        .append_history(&restored, "manual", "old native history")
        .unwrap();
    let undone = undo_session(
        &store,
        &history.id,
        history.revision,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
    )
    .unwrap();
    assert_eq!(undone.status, "undo_failed");
    assert!(root.path().join("owned").exists());
    assert!(
        undone.effects[0]
            .warnings
            .iter()
            .any(|error| error.kind == AppErrorKind::Unsupported)
    );
}

struct RecoveryCollision {
    source: PathBuf,
    saved: PathBuf,
    armed: Mutex<bool>,
    staged: Mutex<Option<PathBuf>>,
}
impl AtomicFs for RecoveryCollision {
    type Dir = File;
    fn clone_dir_file(&self, p: &File) -> Result<File> {
        TestAtomic.clone_dir_file(p)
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
        let should_swap = *self.armed.lock().unwrap() && n == self.source.file_name().unwrap();
        if should_swap {
            *self.armed.lock().unwrap() = false;
            std::fs::rename(&self.source, &self.saved).unwrap();
            std::fs::write(&self.source, b"unconfirmed").unwrap();
        }
        let result = TestAtomic.rename_no_replace(p, n, t, d);
        if should_swap && result.is_ok() {
            *self.staged.lock().unwrap() = Some(TestAtomic.directory_path(t)?.join(d));
            std::fs::write(&self.source, b"new occupant").unwrap();
        }
        result
    }
}
#[test]
fn recovery_collision_preserves_both_the_foreign_occupant_and_staged_object() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    std::fs::write(&source, b"approved").unwrap();
    let plan = prepare_operation(
        FileOperation::Move {
            sources: vec![source.clone()],
            target_dir: out.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let atomic = RecoveryCollision {
        source: source.clone(),
        saved: root.path().join("approved"),
        armed: Mutex::new(true),
        staged: Mutex::new(None),
    };
    let result = execute_operation(&plan, &atomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    assert_eq!(std::fs::read(source).unwrap(), b"new occupant");
    assert_eq!(std::fs::read(&atomic.saved).unwrap(), b"approved");
    let staged = atomic.staged.lock().unwrap().clone().unwrap();
    assert_eq!(std::fs::read(&staged).unwrap(), b"unconfirmed");
    assert!(!out.join("source").exists());
    assert!(
        result.effects[0]
            .error
            .as_ref()
            .unwrap()
            .detail
            .contains("retained at")
    );
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        std::fs::metadata(staged.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
}

#[test]
fn rename_rejects_leaf_swapped_at_capture() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    std::fs::write(&source, b"approved").unwrap();
    let plan = prepare_operation(
        FileOperation::Rename {
            source: source.clone(),
            new_name: "renamed".into(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let atomic = SwapBeforeRename {
        source: source.clone(),
        saved: root.path().join("approved"),
        armed: Mutex::new(true),
    };
    let result = execute_operation(&plan, &atomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed);
    assert_eq!(std::fs::read(source).unwrap(), b"unconfirmed");
    assert!(!root.path().join("renamed").exists());
}
