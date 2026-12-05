#![cfg(windows)]

use aether_core::platform::TransferIntent;
use aether_platform_windows::clipboard::FileClipboard;

#[test]
fn named_clipboard_round_trips_without_using_the_system_clipboard() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("source.txt");
    std::fs::write(&source, b"clipboard fixture").unwrap();
    let mut clipboard = FileClipboard::named("isolated-fixture");

    let snapshot = clipboard
        .write_files(std::slice::from_ref(&source), TransferIntent::Cut)
        .unwrap();
    assert_eq!(
        clipboard.read_files().unwrap().unwrap().paths.as_slice(),
        std::slice::from_ref(&source)
    );
    clipboard.validate_snapshot(&snapshot).unwrap();
    clipboard.consume_moved(&snapshot, &[source]).unwrap();
    assert!(clipboard.read_files().unwrap().is_none());

    clipboard.write_text("private text").unwrap();
    assert_eq!(
        clipboard.read_text().unwrap().as_deref(),
        Some("private text")
    );
    assert!(clipboard.validate_snapshot(&snapshot).is_err());
}

#[test]
fn named_clipboard_consumes_only_the_moved_source() {
    let temp = tempfile::tempdir().unwrap();
    let first = temp.path().join("first.txt");
    let second = temp.path().join("second.txt");
    std::fs::write(&first, b"first").unwrap();
    std::fs::write(&second, b"second").unwrap();
    let mut clipboard = FileClipboard::named("isolated-partial-fixture");

    let snapshot = clipboard
        .write_files(&[first.clone(), second.clone()], TransferIntent::Cut)
        .unwrap();
    clipboard.consume_moved(&snapshot, &[first]).unwrap();

    let remaining = clipboard.read_files().unwrap().unwrap();
    assert_eq!(remaining.paths, vec![second]);
    assert_eq!(remaining.intent, TransferIntent::Cut);
    clipboard.validate_snapshot(&remaining).unwrap();
}
