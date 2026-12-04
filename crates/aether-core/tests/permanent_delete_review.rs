mod support;

use aether_core::{operations::*, platform::AtomicFs, *};
#[cfg(unix)]
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::{
    ffi::OsStr,
    fs::File,
    path::{Path, PathBuf},
    sync::Mutex,
};
use support::*;

fn confirmed(path: &Path) -> ConfirmedPlan {
    prepare_permanent_delete(
        &[(path.to_path_buf(), ObjectIdentity::read(path).unwrap())],
        &CancelToken::new(),
    )
    .unwrap()
    .confirm()
}

#[test]
fn confirmed_hard_links_inside_one_directory_delete_without_false_source_change() {
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("selected");
    std::fs::create_dir(&directory).unwrap();
    std::fs::write(directory.join("a"), b"approved").unwrap();
    std::fs::hard_link(directory.join("a"), directory.join("b")).unwrap();
    let plan = confirmed(&directory);
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert!(!directory.exists());
}

#[test]
fn confirmed_hard_links_in_separate_selected_roots_share_only_known_identity_updates() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("first");
    let second = root.path().join("second");
    std::fs::write(&first, b"approved").unwrap();
    std::fs::hard_link(&first, &second).unwrap();
    let sources = [&first, &second].map(|path| (path.clone(), ObjectIdentity::read(path).unwrap()));
    let plan = prepare_permanent_delete(&sources, &CancelToken::new())
        .unwrap()
        .confirm();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert!(!first.exists() && !second.exists());
}

#[test]
#[cfg(unix)]
fn an_external_ctime_change_after_our_unlink_still_rejects_the_remaining_alias() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("selected");
    std::fs::create_dir(&directory).unwrap();
    std::fs::write(directory.join("a"), b"approved").unwrap();
    std::fs::hard_link(directory.join("a"), directory.join("b")).unwrap();
    let remaining = File::open(directory.join("b")).unwrap();
    let plan = confirmed(&directory);
    let changed = Arc::new(AtomicBool::new(false));
    let sink_changed = changed.clone();
    let context = OperationContext {
        cancel: CancelToken::new(),
        progress: Some(Arc::new(move |progress| {
            if progress.phase == "Deleting" && !sink_changed.swap(true, Ordering::AcqRel) {
                // 内容、大小、mtime 不变，仅改变 inode 的 ctime。
                remaining
                    .set_permissions(std::fs::Permissions::from_mode(0o600))
                    .unwrap();
            }
        })),
    };
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &context);
    assert!(changed.load(Ordering::Acquire));
    assert_eq!(result.state, TaskState::Partial, "{result:?}");
    assert_eq!(
        result.effects[0].error.as_ref().unwrap().kind,
        AppErrorKind::SourceChanged
    );
    assert!(!directory.join("a").exists());
    assert_eq!(std::fs::read(directory.join("b")).unwrap(), b"approved");
}

#[test]
#[cfg(unix)]
fn unreadable_files_and_hard_linked_symlinks_do_not_require_reading_or_following_targets() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("selected");
    let outside = root.path().join("outside");
    std::fs::create_dir(&directory).unwrap();
    std::fs::write(&outside, b"keep").unwrap();
    std::fs::write(directory.join("unreadable"), b"approved").unwrap();
    std::fs::set_permissions(
        directory.join("unreadable"),
        std::fs::Permissions::from_mode(0o000),
    )
    .unwrap();
    std::fs::create_dir(directory.join("z-nested")).unwrap();
    std::fs::hard_link(
        directory.join("unreadable"),
        directory.join("z-nested/unreadable-alias"),
    )
    .unwrap();
    std::os::unix::fs::symlink(&outside, directory.join("a-link")).unwrap();
    std::fs::hard_link(directory.join("a-link"), directory.join("b-link")).unwrap();
    let plan = confirmed(&directory);
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert!(!directory.exists());
    assert_eq!(std::fs::read(outside).unwrap(), b"keep");
}

struct OccupyAndCancelChild {
    cancel: CancelToken,
    armed: Mutex<bool>,
}

impl AtomicFs for OccupyAndCancelChild {
    type Dir = File;

    fn clone_dir_file(&self, directory: &File) -> Result<File> {
        TestAtomic.clone_dir_file(directory)
    }

    fn open_root(&self, path: &Path) -> Result<File> {
        TestAtomic.open_root(path)
    }

    fn open_child_no_follow(&self, parent: &File, name: &OsStr) -> Result<File> {
        TestAtomic.open_child_no_follow(parent, name)
    }

    fn create_new_file(&self, parent: &File, name: &OsStr) -> Result<File> {
        TestAtomic.create_new_file(parent, name)
    }

    fn create_new_dir(&self, parent: &File, name: &OsStr) -> Result<File> {
        TestAtomic.create_new_dir(parent, name)
    }

    fn directory_path(&self, directory: &File) -> Result<PathBuf> {
        TestAtomic.directory_path(directory)
    }

    fn rename_no_replace(
        &self,
        source: &File,
        name: &OsStr,
        target: &File,
        destination: &OsStr,
    ) -> Result<()> {
        TestAtomic.rename_no_replace(source, name, target, destination)?;
        let mut armed = self.armed.lock().unwrap();
        if *armed && name == "child" {
            *armed = false;
            // 模拟外部写入占据恢复路径；取消仍必须保留并准确报告原对象的位置。
            std::fs::write(
                TestAtomic.directory_path(source)?.join(name),
                b"new occupant",
            )
            .unwrap();
            self.cancel.cancel();
        }
        Ok(())
    }
}

#[test]
fn nested_recovery_collision_reports_an_existing_path_after_parent_is_restored() {
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("selected");
    std::fs::create_dir(&directory).unwrap();
    std::fs::write(directory.join("child"), b"approved").unwrap();
    let plan = confirmed(&directory);
    let cancel = CancelToken::new();
    let atomic = OccupyAndCancelChild {
        cancel: cancel.clone(),
        armed: Mutex::new(true),
    };
    let result = execute_operation(
        &plan,
        &atomic,
        &TestTrash::new(),
        &OperationContext::new(cancel),
    );
    assert_eq!(
        std::fs::read(directory.join("child")).unwrap(),
        b"new occupant"
    );
    let retained = std::fs::read_dir(&directory)
        .unwrap()
        .map(|entry| entry.unwrap().path().join("item"))
        .find(|path| path.is_file())
        .expect("the approved child must be retained in a private stage");
    assert_eq!(std::fs::read(&retained).unwrap(), b"approved");
    let error = result.effects[0]
        .error
        .as_ref()
        .expect("cancel has an error");
    assert!(
        error.detail.contains(retained.to_str().unwrap()),
        "recovery location must follow the restored parent; actual={retained:?}, error={error:?}"
    );
}
