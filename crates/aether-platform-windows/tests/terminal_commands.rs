// 直接测试 Windows 专属的纯逻辑，macOS 主机也能验证命令准备合同。
#[path = "../src/terminal/commands.rs"]
mod commands;

use aether_core::Settings;
use serde_json::json;

#[test]
fn startup_preserves_schema_order_and_blocks_pending_review() {
    let root = tempfile::tempdir().unwrap();
    let mut settings = Settings::default();
    settings
        .set("customTerminalCommand", json!("Write-Output first"))
        .unwrap();
    settings
        .set("terminalArgs", json!("Write-Output second"))
        .unwrap();
    settings
        .set(
            "terminalScripts",
            json!([
                {"script":"Write-Output third", "enabled":true},
                {"script":"disabled", "enabled":false},
                {"script":"unreviewed", "enabled":false, "pendingReview":true}
            ]),
        )
        .unwrap();
    settings.values.get_mut("terminalScripts").unwrap()[2]["enabled"] = json!(true);
    assert_eq!(
        commands::startup_commands(&settings, root.path()).unwrap(),
        "Write-Output first;\nWrite-Output second;\nWrite-Output third"
    );
    settings.values.get_mut("terminalScripts").unwrap()[2]["enabled"] = json!(false);
    settings
        .set("terminalCommandsEnabled", json!(false))
        .unwrap();
    assert_eq!(
        commands::startup_commands(&settings, root.path()).unwrap(),
        ""
    );
}

#[test]
fn windows_startup_display_matches_its_powershell_execution() {
    let root = tempfile::tempdir().unwrap();
    let mut settings = Settings::default();
    settings
        .set(
            "terminalScripts",
            json!([{"script":"Write-Output ready", "enabled":true}]),
        )
        .unwrap();

    let commands = commands::startup_commands_with_display(&settings, root.path()).unwrap();
    assert_eq!(commands.display, commands.execution);
    assert_eq!(commands.execution, "Write-Output ready");
}

#[test]
fn blank_script_rows_never_execute_a_stale_file_path() {
    let root = tempfile::tempdir().unwrap();
    let mut settings = Settings::default();
    settings
        .set(
            "terminalScripts",
            json!([
                {"script":" ", "scriptPath":root.path().join("stale.ps1"), "enabled":true}
            ]),
        )
        .unwrap();
    assert_eq!(
        commands::startup_commands(&settings, root.path()).unwrap(),
        ""
    );
}

#[test]
fn multiline_powershell_keeps_here_string_terminator_on_its_own_line() {
    let root = tempfile::tempdir().unwrap();
    let mut settings = Settings::default();
    settings
        .set(
            "terminalScripts",
            json!([
                {"script":"$message = @'\nhello\n'@", "enabled":true},
                {"script":"Write-Output $message", "enabled":true}
            ]),
        )
        .unwrap();
    assert_eq!(
        commands::startup_commands(&settings, root.path()).unwrap(),
        "$message = @'\nhello\n'@\nWrite-Output $message"
    );
}

#[test]
fn selected_script_is_invoked_as_a_single_quoted_literal() {
    let path = std::path::Path::new("C:/Scripts/文件 'a'; $(exit).ps1");
    assert_eq!(
        commands::script_file_command(path, None),
        "& 'C:/Scripts/文件 ''a''; $(exit).ps1'"
    );
}

#[cfg(windows)]
#[test]
fn selected_script_preserves_unpaired_utf16_path_units() {
    use std::os::windows::ffi::OsStringExt;
    let path = std::path::PathBuf::from(std::ffi::OsString::from_wide(&[
        'C' as u16, ':' as u16, 0xD800, '.' as u16, 'p' as u16, 's' as u16, '1' as u16,
    ]));

    let command = commands::script_file_command(&path, None);
    assert!(command.contains("0xD800"));
    assert!(!command.contains('\u{FFFD}'));
}

#[test]
fn placeholders_expand_to_environment_values_without_path_source() {
    assert_eq!(
        commands::compile_command("Write-Output {path} {dir} {name} {currentPath}").unwrap(),
        "Write-Output \"${env:AETHER_PATH}\" \"${env:AETHER_DIR}\" \"${env:AETHER_NAME}\" \"${env:AETHER_CURRENT}\""
    );
    assert_eq!(
        commands::compile_command("Get-Item {unknown}").unwrap(),
        "Get-Item {unknown}"
    );
}

#[test]
fn quoted_placeholders_require_explicit_correction() {
    for template in [
        "Write-Output '{path}'",
        "Write-Output \"{path}\"",
        "Write-Output 'a''{dir}'",
    ] {
        assert_eq!(
            commands::compile_command(template).unwrap_err().code,
            "terminal.placeholder_quotes"
        );
    }
}
