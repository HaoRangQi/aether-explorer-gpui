#![cfg(windows)]
use aether_core::{ObjectIdentity, platform::AtomicFs};
use aether_platform_windows::NativeAtomicFs;
use std::{ffi::OsStr, io::Write};

#[test]
fn rename_never_replaces_and_keeps_the_source_on_conflict() {
    let temp = tempfile::tempdir().unwrap();
    let fs = NativeAtomicFs;
    let root = fs.open_root(temp.path()).unwrap();
    fs.create_new_file(&root, OsStr::new("source"))
        .unwrap()
        .write_all(b"source")
        .unwrap();
    fs.create_new_file(&root, OsStr::new("target"))
        .unwrap()
        .write_all(b"target")
        .unwrap();
    assert!(
        fs.rename_no_replace(&root, OsStr::new("source"), &root, OsStr::new("target"))
            .is_err()
    );
    assert_eq!(
        std::fs::read(temp.path().join("source")).unwrap(),
        b"source"
    );
    assert_eq!(
        std::fs::read(temp.path().join("target")).unwrap(),
        b"target"
    );
}

#[test]
fn rename_preserves_identity_and_create_is_exclusive() {
    let temp = tempfile::tempdir().unwrap();
    let fs = NativeAtomicFs;
    let root = fs.open_root(temp.path()).unwrap();
    drop(fs.create_new_file(&root, OsStr::new("source")).unwrap());
    assert!(fs.create_new_file(&root, OsStr::new("source")).is_err());
    let before = ObjectIdentity::read(&temp.path().join("source")).unwrap();
    fs.rename_no_replace(&root, OsStr::new("source"), &root, OsStr::new("moved"))
        .unwrap();
    let after = ObjectIdentity::read(&temp.path().join("moved")).unwrap();
    assert!(before.same_object(&after));
    assert!(!temp.path().join("source").exists());
}

#[test]
fn directory_handles_survive_parent_rename() {
    let temp = tempfile::tempdir().unwrap();
    let fs = NativeAtomicFs;
    std::fs::create_dir(temp.path().join("parent")).unwrap();
    let parent = fs.open_root(&temp.path().join("parent")).unwrap();
    std::fs::rename(temp.path().join("parent"), temp.path().join("renamed")).unwrap();
    fs.create_new_file(&parent, OsStr::new("child")).unwrap();
    assert!(temp.path().join("renamed/child").is_file());
    for name in ["../escape", "child:stream", "CON", "a."] {
        assert!(fs.create_new_file(&parent, OsStr::new(name)).is_err());
    }
}

#[test]
fn child_directory_handles_allow_rename_and_empty_directory_cleanup() {
    let temp = tempfile::tempdir().unwrap();
    let fs = NativeAtomicFs;
    let root = fs.open_root(temp.path()).unwrap();
    let created = fs.create_new_dir(&root, OsStr::new("created")).unwrap();
    let child = fs
        .open_child_no_follow(&root, OsStr::new("created"))
        .unwrap();
    std::fs::rename(temp.path().join("created"), temp.path().join("renamed")).unwrap();
    fs.create_new_file(&child, OsStr::new("item")).unwrap();
    assert!(temp.path().join("renamed/item").is_file());
    std::fs::remove_file(temp.path().join("renamed/item")).unwrap();
    // 删除标记可以先于已有目录句柄释放；句柄关闭后必须完成清理。
    std::fs::remove_dir(temp.path().join("renamed")).unwrap();
    drop(child);
    drop(created);
    assert!(!temp.path().join("renamed").exists());
}

#[test]
fn directory_path_guard_blocks_relocation_only_during_path_operations() {
    let temp = tempfile::tempdir().unwrap();
    let fs = NativeAtomicFs;
    let original = temp.path().join("original");
    let renamed = temp.path().join("renamed");
    std::fs::create_dir(&original).unwrap();
    let root = fs.open_root(&original).unwrap();
    let guard = fs.directory_path_guard(&root).unwrap();
    assert!(std::fs::rename(&original, &renamed).is_err());
    drop(guard);
    std::fs::rename(&original, &renamed).unwrap();
    let guard = fs.directory_path_guard(&root).unwrap();
    std::fs::create_dir(&original).unwrap();
    fs.create_new_file(&root, OsStr::new("held-object"))
        .unwrap();
    assert!(renamed.join("held-object").exists());
    assert!(!original.join("held-object").exists());
    drop(guard);
}

#[test]
fn junction_cannot_be_opened_as_a_child_directory() {
    let temp = tempfile::tempdir().unwrap();
    let fs = NativeAtomicFs;
    let root = fs.open_root(temp.path()).unwrap();
    std::fs::create_dir(temp.path().join("outside")).unwrap();
    // junction 不需要 Developer Mode 或符号链接特权。
    let link = temp.path().join("junction");
    let result = std::process::Command::new("cmd.exe")
        .args(["/D", "/C", "mklink", "/J"])
        .arg(&link)
        .arg(temp.path().join("outside"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        fs.open_child_no_follow(&root, OsStr::new("junction"))
            .is_err()
    );
}
