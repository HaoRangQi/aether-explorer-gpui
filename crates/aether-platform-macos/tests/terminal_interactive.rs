//! 通过生产派发接口创建独立终端；仅在显式桌面验收时运行。
use aether_core::Settings;
use aether_platform_macos::terminal::{
    ExtensionAction, execute_confirmed, prepare_extension, startup_commands,
};
use serde_json::json;
use std::{
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    time::{Duration, Instant},
};

#[test]
#[ignore = "opens a new terminal window; requires AETHER_TERMINAL_APP and AETHER_TERMINAL_EVIDENCE"]
fn configured_terminal_runs_visible_script_and_keeps_shell_alive() {
    let app = std::env::var("AETHER_TERMINAL_APP").unwrap();
    let root = PathBuf::from(std::env::var_os("AETHER_TERMINAL_EVIDENCE").unwrap());
    std::fs::create_dir(&root).unwrap();
    let script = root.join("startup-demo.sh");
    std::fs::write(
        &script,
        "#!/bin/zsh\nprintf 'AETHER_SCRIPT_READY\\n'\nprintf ready > script-result.txt\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut settings = Settings::default();
    settings.set("terminalApp", json!(app)).unwrap();
    settings
        .set(
            "customTerminalCommand",
            json!("PROMPT='aether-ready> '\nls -la"),
        )
        .unwrap();
    settings
        .set(
            "terminalScripts",
            json!([
                {"script":"selected file", "scriptPath":script, "enabled":true},
                {"script":"printf '%s\\n' \"$$\" > shell.pid\nfalse", "enabled":true}
            ]),
        )
        .unwrap();
    let commands = startup_commands(&settings, &root).unwrap();
    assert!(commands.contains("\n./startup-demo.sh;\n"));
    let action = ExtensionAction {
        id: "terminal-desktop-acceptance".into(),
        label: "Terminal acceptance".into(),
        enabled: true,
        action_type: "terminal".into(),
        terminal_app: app.clone(),
        terminal_args: commands.clone(),
        terminal_display_args: commands.clone(),
        command: String::new(),
        url_template: String::new(),
        working_directory: "current".into(),
        confirm_execution: false,
        pending_review: false,
    };
    let mut handle =
        execute_confirmed(prepare_extension(&action, None, &root).unwrap().confirm()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    while !root.join("shell.pid").exists() || !handle.is_finished().unwrap() {
        assert!(
            Instant::now() < deadline,
            "terminal did not run startup commands"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        std::fs::read_to_string(root.join("script-result.txt")).unwrap(),
        "ready"
    );
    let pid = std::fs::read_to_string(root.join("shell.pid"))
        .unwrap()
        .trim()
        .parse::<i32>()
        .unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        unsafe { libc::kill(pid, 0) },
        0,
        "interactive shell exited after false"
    );
    let report = json!({"passed":true,"application":app,"directory":root,"commands":commands,
        "scriptOutput":"ready","shellPid":pid,"shellAliveAfterFailure":true,
        "launchHandleFinished":true,"visualCheck":"capture the newly created window separately"});
    std::fs::write(
        root.join("report.json"),
        serde_json::to_string_pretty(&report).unwrap(),
    )
    .unwrap();
    println!("{}", report);
}
