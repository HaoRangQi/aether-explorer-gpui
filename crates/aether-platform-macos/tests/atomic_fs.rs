use aether_core::platform::AtomicFs;
use aether_platform_macos::MacAtomicFs;
use std::{ffi::OsStr, io::Write, os::unix::fs::symlink};

#[test]
fn exclusive_commit_never_replaces_existing_file() {
    let temp = tempfile::tempdir().unwrap();
    let fs = MacAtomicFs;
    let root = fs.open_root(temp.path()).unwrap();
    fs.create_new_file(&root, OsStr::new("staged"))
        .unwrap()
        .write_all(b"new")
        .unwrap();
    std::fs::write(temp.path().join("victim"), b"original").unwrap();
    assert!(
        fs.rename_no_replace(&root, OsStr::new("staged"), &root, OsStr::new("victim"))
            .is_err()
    );
    assert_eq!(
        std::fs::read(temp.path().join("victim")).unwrap(),
        b"original"
    );
    fs.rename_no_replace(&root, OsStr::new("staged"), &root, OsStr::new("result"))
        .unwrap();
    assert_eq!(std::fs::read(temp.path().join("result")).unwrap(), b"new");
}

#[test]
fn user_selected_symlink_root_is_allowed_but_archive_child_is_not() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("destination")).unwrap();
    std::fs::create_dir(temp.path().join("outside")).unwrap();
    symlink("destination", temp.path().join("chosen")).unwrap();
    symlink("../outside", temp.path().join("destination/link")).unwrap();
    let fs = MacAtomicFs;
    let root = fs.open_root(&temp.path().join("chosen")).unwrap();
    assert!(fs.open_child_no_follow(&root, OsStr::new("link")).is_err());
    assert!(
        fs.create_new_file(&root, OsStr::new("../outside/leak"))
            .is_err()
    );
    assert!(fs.create_new_file(&root, OsStr::new(".")).is_err());
    fs.create_new_file(&root, OsStr::new("中文 name")).unwrap();
    assert!(temp.path().join("destination/中文 name").exists());
    assert_eq!(
        std::fs::read_dir(temp.path().join("outside"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn metadata_copy_preserves_mode_without_setuid_or_setgid() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("source");
    std::fs::write(&source, b"source").unwrap();
    std::fs::set_permissions(&source, std::fs::Permissions::from_mode(0o6754)).unwrap();
    let fs = MacAtomicFs;
    let root = fs.open_root(temp.path()).unwrap();
    let dest = fs.create_new_file(&root, OsStr::new("dest")).unwrap();
    fs.copy_file_metadata(&std::fs::File::open(&source).unwrap(), &dest)
        .unwrap();
    assert_eq!(
        dest.metadata().unwrap().permissions().mode() & 0o7777,
        0o754
    );
}

#[test]
fn opened_directory_stays_anchored_when_its_old_path_is_replaced() {
    let temp = tempfile::tempdir().unwrap();
    let original = temp.path().join("original");
    let moved = temp.path().join("moved");
    let outside = temp.path().join("outside");
    std::fs::create_dir(&original).unwrap();
    std::fs::create_dir(&outside).unwrap();
    let fs = MacAtomicFs;
    let directory = fs.open_root(&original).unwrap();
    std::fs::rename(&original, &moved).unwrap();
    symlink(&outside, &original).unwrap();
    fs.create_new_file(&directory, OsStr::new("anchored"))
        .unwrap();
    assert_eq!(
        fs.directory_path(&directory).unwrap(),
        moved.canonicalize().unwrap()
    );
    assert_eq!(
        fs.identity_at(&directory, OsStr::new("anchored")).unwrap(),
        aether_core::ObjectIdentity::read(&moved.join("anchored")).unwrap()
    );
    assert!(!outside.join("anchored").exists());
}
