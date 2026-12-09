#![cfg(windows)]
use aether_core::Settings;
use aether_platform_windows::terminal::{self, ExtensionAction};
use serde_json::json;
#[test]
fn startup_scripts_keep_schema_order_and_review_barrier() {
    let root = tempfile::tempdir().unwrap();
    let mut settings = Settings::default();
    settings
        .set("terminalCommandsEnabled", json!(true))
        .unwrap();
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
                {"script":"Write-Output disabled", "enabled":false},
                {"script":"Write-Output unreviewed", "enabled":false, "pendingReview":true}
            ]),
        )
        .unwrap();
    // 直接注入损坏／旧设置，执行入口自身仍须守住 review barrier。
    settings.values.get_mut("terminalScripts").unwrap()[2]["enabled"] = json!(true);
    let commands = terminal::startup_commands(&settings, root.path()).unwrap();
    assert!(commands.find("first").unwrap() < commands.find("second").unwrap());
    assert!(commands.find("second").unwrap() < commands.find("third").unwrap());
    assert!(!commands.contains("disabled"));
    assert!(!commands.contains("unreviewed"));
    settings.values.get_mut("terminalScripts").unwrap()[2]["enabled"] = json!(false);
    settings
        .set("terminalCommandsEnabled", json!(false))
        .unwrap();
    assert!(
        terminal::startup_commands(&settings, root.path())
            .unwrap()
            .is_empty()
    );
}
fn action(command: &str) -> ExtensionAction {
    ExtensionAction {
        id: "test".into(),
        label: "Test".into(),
        enabled: true,
        action_type: "shell".into(),
        terminal_app: String::new(),
        terminal_args: String::new(),
        terminal_display_args: String::new(),
        command: command.into(),
        url_template: String::new(),
        working_directory: "current".into(),
        confirm_execution: true,
        pending_review: false,
    }
}
#[test]
fn paths_never_become_powershell_source_and_quoted_placeholders_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("a'; Write-Output injected; '{name}.txt");
    let plan =
        terminal::prepare_extension(&action("Write-Output {path}"), Some(&path), root.path())
            .unwrap();
    assert!(!plan.preview().lines().nth(2).unwrap().contains("injected"));
    for command in ["Write-Output '{path}'", "Write-Output \"{path}\""] {
        assert!(terminal::prepare_extension(&action(command), Some(&path), root.path()).is_err());
    }
    let mut unreviewed = action("Write-Output ready");
    unreviewed.pending_review = true;
    assert!(terminal::prepare_extension(&unreviewed, None, root.path()).is_err());
}
