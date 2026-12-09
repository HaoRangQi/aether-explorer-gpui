use aether_core::Settings;
use aether_platform_macos::terminal::{script_file_command, startup_commands};
use serde_json::json;
use std::{
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Output},
};

fn selected_commands(path: &Path, directory: &Path) -> String {
    let mut settings = Settings::default();
    settings
        .set(
            "terminalScripts",
            json!([{"script":script_file_command(path, None), "scriptPath":Settings::local_path_value(path).unwrap(), "enabled":true}]),
        )
        .unwrap();
    startup_commands(&settings, directory).unwrap()
}

fn run(commands: &str, directory: &Path) -> Output {
    Command::new("/bin/zsh")
        .args(["-fc", commands])
        .current_dir(directory)
        .output()
        .unwrap()
}

#[test]
fn selected_non_executable_script_runs_with_its_shebang_and_literal_path() {
    let root = tempfile::tempdir().unwrap();
    let script = root.path().join("文件 空格'引号; $(touch injected).sh");
    std::fs::write(
        &script,
        "#!/bin/zsh -f\nprint -r -- \"${ZSH_VERSION:+zsh-ready}\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o600)).unwrap();

    let commands = selected_commands(&script, root.path());
    let output = run(&commands, root.path());
    assert!(
        output.status.success(),
        "{commands}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"zsh-ready\n");
    assert!(!root.path().join("injected").exists());
    assert_eq!(
        std::fs::metadata(&script).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn selected_text_without_shebang_uses_zsh_without_guessing_by_extension() {
    let root = tempfile::tempdir().unwrap();
    for name in [
        "script",
        "script.sh",
        "script.py",
        "script.js",
        "script.txt",
    ] {
        let script = root.path().join(name);
        std::fs::write(&script, "print -r -- \"${ZSH_VERSION:+zsh-default}\"\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o600)).unwrap();
        let commands = selected_commands(&script, root.path());
        let output = run(&commands, root.path());
        assert!(output.status.success(), "{commands}: {:?}", output.stderr);
        assert_eq!(output.stdout, b"zsh-default\n", "{name}");
    }
}

#[test]
fn non_executable_shebang_arguments_match_native_execution() {
    let root = tempfile::tempdir().unwrap();
    let script = root.path().join("script");
    for shebang in [
        "#!/bin/zsh -f -e",
        "#!/usr/bin/env bash",
        "#!/usr/bin/env -S bash -eu",
        "#! /bin/sh\t-e",
    ] {
        std::fs::write(
            &script,
            format!("{shebang}\nprintf 'before\\n'\nfalse\nprintf 'after\\n'\n"),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
        let direct = script_file_command(&script, Some(root.path()));
        assert_eq!(selected_commands(&script, root.path()), direct);
        let native = run(&direct, root.path());

        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o600)).unwrap();
        let commands = selected_commands(&script, root.path());
        let interpreted = run(&commands, root.path());
        assert_eq!(
            interpreted.status.code(),
            native.status.code(),
            "{shebang}: {:?}",
            interpreted.stderr
        );
        assert_eq!(interpreted.stdout, native.stdout, "{shebang}");
        assert_eq!(interpreted.stderr, native.stderr, "{shebang}");
    }
}

#[test]
fn non_executable_shebang_accepts_crlf_line_endings() {
    let root = tempfile::tempdir().unwrap();
    let script = root.path().join("script");
    std::fs::write(
        &script,
        "#!/bin/sh -e\r\nprintf 'before\\n'\nfalse\nprintf 'after\\n'\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o600)).unwrap();
    let output = run(&selected_commands(&script, root.path()), root.path());
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"before\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn shebang_metacharacters_remain_literal_arguments() {
    let root = tempfile::tempdir().unwrap();
    let script = root.path().join("script");
    std::fs::write(
        &script,
        "#!/usr/bin/printf <%s>\\n 中文'引号 ;$(touch injected)\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    let native = run(&selected_commands(&script, root.path()), root.path());
    assert!(native.status.success());

    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o600)).unwrap();
    let interpreted = run(&selected_commands(&script, root.path()), root.path());
    assert!(interpreted.status.success(), "{:?}", interpreted.stderr);
    assert_eq!(interpreted.stdout, native.stdout);
    assert!(!root.path().join("injected").exists());
}

#[test]
fn native_binaries_and_missing_files_keep_direct_execution_errors() {
    let root = tempfile::tempdir().unwrap();
    let binary = root.path().join("native-program");
    std::fs::copy("/bin/echo", &binary).unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(
        selected_commands(&binary, root.path()),
        script_file_command(&binary, Some(root.path()))
    );
    let output = run(&selected_commands(&binary, root.path()), root.path());
    assert_eq!(output.status.code(), Some(126));
    assert!(output.stdout.is_empty());

    std::fs::remove_file(&binary).unwrap();
    assert_eq!(selected_commands(&binary, root.path()), "./native-program");
}

#[test]
fn file_rows_preserve_manual_commands_order_and_shell_after_script_failure() {
    let root = tempfile::tempdir().unwrap();
    let script = root.path().join("failure.sh");
    std::fs::write(&script, "#!/bin/sh\nprintf 'file\\n'\nexit 7\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o600)).unwrap();
    let mut settings = Settings::default();
    settings
        .set("customTerminalCommand", json!("value=before"))
        .unwrap();
    settings
        .set(
            "terminalScripts",
            json!([
                {"script":"printf '%s\\n' \"$value\"", "enabled":true},
                {"script":script_file_command(&script, None), "scriptPath":script, "enabled":true},
                {"script":"printf '%s\\n' \"$value-after\"", "enabled":true}
            ]),
        )
        .unwrap();
    let commands = startup_commands(&settings, root.path()).unwrap();
    let output = run(&commands, root.path());
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(output.stdout, b"before\nfile\nbefore-after\n");
}
