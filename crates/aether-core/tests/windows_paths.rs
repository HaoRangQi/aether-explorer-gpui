#![cfg(windows)]
use aether_core::{AppErrorKind, Location, PathRecord, validate_child_name};
use std::{
    ffi::{OsStr, OsString},
    os::windows::ffi::OsStringExt,
    path::PathBuf,
};

#[test]
fn windows_paths_roundtrip_utf16_without_replacement() {
    let raw = OsString::from_wide(&[67, 58, 92, 0x4e2d, 0xd800, 46, 116, 120, 116]);
    let path = PathBuf::from(raw);
    let record = PathRecord::from_path(&path);
    assert_eq!(record.platform, "windows");
    assert_eq!(record.to_path().unwrap(), path);
    let location = Location::Local(path);
    let json = serde_json::to_string(&location).unwrap();
    assert_eq!(serde_json::from_str::<Location>(&json).unwrap(), location);
}

#[test]
fn windows_names_reject_devices_streams_and_path_traversal() {
    for name in [
        "..", "a/b", r"a\b", "a:b", "NUL", "con.txt", "LPT1", "COM9.log", "name.", "name ", "a?",
        "a*", "a|", "a<", "a>", "a\"",
    ] {
        assert_eq!(
            validate_child_name(OsStr::new(name)).unwrap_err().kind,
            AppErrorKind::InvalidPath,
            "{name}"
        );
    }
    for name in ["中文.txt", "report.txt", "COM10", "console", "a b"] {
        validate_child_name(OsStr::new(name)).unwrap();
    }
}
#[test]
fn windows_terminal_preferences_accept_executables() {
    let mut settings = aether_core::Settings::default();
    settings
        .remember_terminal(r"C:\Tools\pwsh.exe", &[])
        .unwrap();
    settings
        .remember_terminal(r"C:\Tools\terminal.com", &[])
        .unwrap();
    assert!(
        settings
            .remember_terminal(r"C:\Tools\mac.app", &[])
            .is_err()
    );
}
#[test]
fn default_windows_shortcuts_use_control_and_keep_user_choices() {
    use aether_core::settings::shortcuts::SHORTCUTS;
    let mut settings = aether_core::Settings::default();
    settings.validate().unwrap();
    let copy = SHORTCUTS
        .iter()
        .find(|command| command.id == "copy")
        .unwrap();
    assert_eq!(copy.keys(&settings), vec!["ctrl-c"]);
    settings
        .set(
            "shortcutOverrides",
            serde_json::json!({"copy":["ctrl-shift-c"]}),
        )
        .unwrap();
    assert_eq!(copy.keys(&settings), vec!["ctrl-shift-c"]);
}
