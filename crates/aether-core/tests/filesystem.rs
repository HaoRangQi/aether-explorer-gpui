use aether_core::{CancelToken, DirectoryEvent, RequestKey, fs};
use std::{
    ffi::OsString,
    os::unix::{ffi::OsStringExt, fs::symlink},
};

#[test]
fn directory_keeps_raw_names_and_does_not_scan_hidden_items() {
    let root = tempfile::tempdir().unwrap();
    let mut raw = OsString::from_vec(b"raw\xff".to_vec());
    match std::fs::write(root.path().join(&raw), b"ok") {
        Ok(()) => {}
        // APFS rejects illegal UTF-8; byte preservation is covered independently in contracts.rs.
        Err(error) if error.raw_os_error() == Some(libc::EILSEQ) => {
            raw = "文档".into();
            std::fs::write(root.path().join(&raw), b"ok").unwrap();
        }
        Err(error) => panic!("{error}"),
    }
    std::fs::write(root.path().join(".hidden"), b"secret").unwrap();
    std::fs::create_dir(root.path().join("folder")).unwrap();
    symlink("folder", root.path().join("link")).unwrap();
    let entries = fs::list_directory(root.path(), false, &CancelToken::new()).unwrap();
    assert_eq!(entries.len(), 3);
    let entry = entries.iter().find(|e| e.name == raw).unwrap();
    assert_eq!(std::fs::read(&entry.path).unwrap(), b"ok");
    assert!(
        entries
            .iter()
            .find(|e| e.name == "link")
            .unwrap()
            .is_symlink
    );
    assert_eq!(
        entries
            .iter()
            .find(|e| e.name == "folder")
            .unwrap()
            .size_bytes,
        None
    );
}

#[test]
fn cancelled_batch_does_not_emit_finished() {
    let root = tempfile::tempdir().unwrap();
    for n in 0..300 {
        std::fs::write(root.path().join(n.to_string()), b"").unwrap();
    }
    let token = CancelToken::new();
    let mut batches = 0;
    let mut finished = false;
    let result = fs::scan_local_directory(
        root.path(),
        true,
        RequestKey {
            tab_id: 1,
            pane_id: 1,
            generation: 1,
        },
        &token,
        |event| {
            match event {
                DirectoryEvent::Batch { entries, .. } => {
                    assert_eq!(entries.len(), 256);
                    batches += 1;
                    token.cancel();
                }
                DirectoryEvent::Finished { .. } => finished = true,
                _ => {}
            };
            true
        },
    );
    assert!(result.is_err());
    assert_eq!(batches, 1);
    assert!(!finished);
}

#[test]
fn text_preview_blocks_sensitive_symlink_and_preserves_utf8_prefix() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".env"), b"test-only-secret").unwrap();
    symlink(".env", root.path().join("friendly.txt")).unwrap();
    assert!(fs::read_text_preview(&root.path().join("friendly.txt"), &CancelToken::new()).is_err());
    std::fs::write(root.path().join("text"), format!("{}汉", "a".repeat(8191))).unwrap();
    let preview = fs::read_text_preview(&root.path().join("text"), &CancelToken::new()).unwrap();
    assert_eq!(preview.text.len(), 8191);
    assert!(preview.truncated);
}

#[test]
fn size_does_not_follow_symlink_loops_and_hash_is_explicit() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("abc"), b"abc").unwrap();
    symlink(".", root.path().join("loop")).unwrap();
    let size = fs::directory_size(root.path(), None, &Default::default()).unwrap();
    assert_eq!(size.bytes, 3);
    assert_eq!(size.file_count, 1);
    assert!(!size.is_approximate);
    assert_eq!(
        fs::calculate_sha256(&root.path().join("abc"), &Default::default()).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
