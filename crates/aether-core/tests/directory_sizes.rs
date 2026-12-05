use aether_core::{
    AppErrorKind, CancelToken, OperationContext,
    fs::{self, SizeBudget},
};
use std::time::Duration;

fn budget() -> SizeBudget {
    SizeBudget {
        duration: Duration::from_secs(10),
        ..Default::default()
    }
}

#[test]
fn pending_budget_limits_queued_subdirectories() {
    let root = tempfile::tempdir().unwrap();
    for name in ["a", "b"] {
        let dir = root.path().join(name);
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("data"), [1; 32]).unwrap();
    }
    let size = fs::directory_size(
        root.path(),
        Some(SizeBudget {
            pending: 1,
            ..budget()
        }),
        &Default::default(),
    )
    .unwrap();
    assert!(
        size.is_approximate,
        "a pending budget of one cannot scan both siblings"
    );
    assert_eq!(size.bytes, 32);
    assert_eq!(size.file_count, 1);
}

#[test]
fn quick_scan_is_a_lower_bound_and_exact_scan_includes_nested_hidden_files() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("nested")).unwrap();
    for (name, bytes) in [("one", 3), (".hidden", 7), ("nested/two", 11)] {
        std::fs::write(root.path().join(name), vec![1; bytes]).unwrap();
    }
    let quick = fs::directory_size(
        root.path(),
        Some(SizeBudget {
            files: 1,
            ..budget()
        }),
        &Default::default(),
    )
    .unwrap();
    let exact = fs::directory_size(root.path(), None, &Default::default()).unwrap();
    assert!(quick.is_approximate);
    assert!(quick.bytes <= exact.bytes);
    assert_eq!(quick.file_count, 1);
    assert!(!exact.is_approximate);
    assert_eq!(exact.bytes, 21);
    assert_eq!(exact.file_count, 3);
    assert_eq!(exact.skipped_count, 0);
}

#[test]
fn empty_folder_is_an_exact_zero_and_cancelled_scan_is_not_a_success() {
    let root = tempfile::tempdir().unwrap();
    let size = fs::directory_size(root.path(), Some(budget()), &Default::default()).unwrap();
    assert_eq!(size.bytes, 0);
    assert!(!size.is_approximate);
    let cancel = CancelToken::new();
    cancel.cancel();
    assert_eq!(
        fs::directory_size(root.path(), None, &OperationContext::new(cancel))
            .unwrap_err()
            .kind,
        AppErrorKind::Cancelled
    );
    assert_eq!(
        fs::directory_size(&root.path().join("missing"), None, &Default::default())
            .unwrap_err()
            .kind,
        AppErrorKind::NotFound
    );
}

#[test]
fn selection_totals_include_folders_and_do_not_double_count_nested_selections() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("folder");
    std::fs::create_dir_all(folder.join("nested")).unwrap();
    std::fs::write(folder.join("nested/data"), [1; 13]).unwrap();
    let file = root.path().join("file");
    std::fs::write(&file, [1; 7]).unwrap();
    let size = fs::selection_size(
        &[folder.clone(), file, folder.join("nested/data"), folder],
        &Default::default(),
    )
    .unwrap();
    assert_eq!(size.bytes, 20);
    assert_eq!(size.file_count, 2);
    assert_eq!(size.directory_count, 1);
    assert!(!size.is_approximate);
}

#[test]
fn missing_selection_is_partial_or_failed_instead_of_an_exact_zero() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("file");
    std::fs::write(&file, [1; 7]).unwrap();
    let missing = root.path().join("missing");
    let size = fs::selection_size(&[file, missing.clone()], &Default::default()).unwrap();
    assert_eq!(size.bytes, 7);
    assert!(size.is_approximate);
    assert_eq!(size.skipped_count, 1);
    assert_eq!(size.warnings.len(), 1);
    assert_eq!(
        fs::selection_size(&[missing], &Default::default())
            .unwrap_err()
            .kind,
        AppErrorKind::NotFound
    );
}

#[cfg(unix)]
#[test]
fn exact_statistics_never_follow_directory_links_or_count_their_allocations() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("data"), [1; 5]).unwrap();
    symlink(".", root.path().join("loop")).unwrap();
    let size = fs::directory_size(root.path(), None, &Default::default()).unwrap();
    assert_eq!(size.bytes, 5);
    assert_eq!(size.directory_count, 0);
    assert_eq!(size.file_count, 1);
    let link = fs::directory_size(&root.path().join("loop"), None, &Default::default()).unwrap();
    assert_eq!(link.bytes, 0);
    assert_eq!(link.allocated_bytes, 0);
}

#[cfg(unix)]
#[test]
fn unreadable_subfolder_marks_the_total_partial() {
    use std::os::unix::fs::PermissionsExt;
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let locked = root.path().join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::write(root.path().join("readable"), [1; 9]).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o0)).unwrap();
    let result = fs::directory_size(root.path(), None, &Default::default());
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
    let size = result.unwrap();
    assert_eq!(size.bytes, 9);
    assert!(size.is_approximate);
    assert_eq!(size.skipped_count, 1);
    assert_eq!(size.warnings[0].kind, AppErrorKind::PermissionDenied);
}

#[cfg(windows)]
#[test]
fn exact_allocation_matches_windows_physical_storage_query() {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetCompressedFileSizeW;
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("data");
    std::fs::write(&path, [1; 17001]).unwrap();
    let wide = path
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    let mut high = 0;
    let low = unsafe { GetCompressedFileSizeW(wide.as_ptr(), &mut high) };
    assert_ne!(low, u32::MAX);
    let physical = (u64::from(high) << 32) | u64::from(low);
    let size = fs::directory_size(root.path(), None, &Default::default()).unwrap();
    assert_eq!(size.allocated_bytes, physical);
    assert_eq!(
        aether_core::FileEntry::from_path(&path)
            .unwrap()
            .allocated_bytes,
        Some(physical)
    );
}
