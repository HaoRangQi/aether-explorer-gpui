use aether_core::{Result, Settings};
use std::{
    ffi::{OsStr, OsString},
    io::Read,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::Path,
};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StartupCommands {
    pub execution: String,
    pub display: String,
}

pub fn script_file_command(path: &Path, directory: Option<&Path>) -> String {
    let relative = directory
        .and_then(|directory| path.strip_prefix(directory).ok())
        .map(|path| Path::new(".").join(path));
    let visible = relative.as_deref().unwrap_or(path);
    shell_word(visible.as_os_str())
}

fn shell_word(word: &OsStr) -> String {
    if let Some(value) = word.to_str() {
        if value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/._-".contains(&byte))
        {
            value.to_owned()
        } else {
            format!("'{}'", value.replace('\'', "'\\''"))
        }
    } else {
        super::extension::shell_bytes(word.as_bytes())
    }
}

fn script_interpreter(path: &Path) -> Option<Vec<OsString>> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o111 != 0 {
        return None;
    }
    let mut prefix = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(8 * 1024)
        .read_to_end(&mut prefix)
        .ok()?;
    if prefix
        .iter()
        .any(|byte| byte.is_ascii_control() && !b"\t\n\x0b\x0c\r".contains(byte))
    {
        return None;
    }
    let Some(header) = prefix.strip_prefix(b"#!") else {
        return Some(vec!["/bin/zsh".into()]);
    };
    // macOS 的 shebang 仅按空白切分；逐个转义，不能把头行当作 shell 源码。
    let arguments = header
        .split(|byte| *byte == b'\n')
        .next()?
        .split(u8::is_ascii_whitespace)
        .filter(|word| !word.is_empty())
        .map(|word| OsStr::from_bytes(word).to_owned())
        .collect::<Vec<_>>();
    (!arguments.is_empty()).then_some(arguments)
}

fn startup_script_file_command(path: &Path, directory: &Path) -> String {
    let command = script_file_command(path, Some(directory));
    let Some(arguments) = script_interpreter(path) else {
        return command;
    };
    let interpreter = arguments
        .iter()
        .map(|word| shell_word(word))
        .collect::<Vec<_>>()
        .join(" ");
    format!("{interpreter} {command}")
}

pub fn startup_commands(settings: &Settings, directory: &Path) -> Result<String> {
    Ok(startup_commands_with_display(settings, directory)?.execution)
}

pub fn startup_commands_with_display(
    settings: &Settings,
    directory: &Path,
) -> Result<StartupCommands> {
    if !settings.bool("terminalCommandsEnabled") {
        return Ok(StartupCommands::default());
    }
    let mut lines = ["customTerminalCommand", "terminalArgs"]
        .into_iter()
        .map(|key| settings.string(key))
        .filter(|line| !line.trim().is_empty())
        .map(|line| (line.to_owned(), line.to_owned()))
        .collect::<Vec<_>>();
    if let Some(rows) = settings.values["terminalScripts"].as_array() {
        for row in rows
            .iter()
            .filter(|row| row["enabled"] == true && row["pendingReview"] != true)
        {
            let command = row["script"].as_str().unwrap_or_default();
            if command.trim().is_empty() {
                continue;
            }
            if let Some(path) = aether_core::settings::terminals::script_path(row) {
                lines.push((
                    startup_script_file_command(&path, directory),
                    script_file_command(&path, Some(directory)),
                ));
            } else {
                lines.push((command.to_owned(), command.to_owned()));
            }
        }
    }
    // 简单行用分号连接到同一次启动；多行 shell 片段保留换行，避免破坏 heredoc。
    fn combine(lines: impl Iterator<Item = String>) -> String {
        let lines = lines.collect::<Vec<_>>();
        let mut commands = String::new();
        for (index, line) in lines.iter().enumerate() {
            if index > 0 {
                let previous = lines[index - 1].trim_end();
                if previous.contains('\n') || previous.ends_with([';', '&']) {
                    commands.push('\n');
                } else {
                    commands.push_str(";\n");
                }
            }
            commands.push_str(line);
        }
        commands
    }
    let execution = combine(lines.iter().map(|(execution, _)| execution.clone()));
    let display = combine(lines.into_iter().map(|(_, display)| display));
    Ok(StartupCommands { execution, display })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn configured_rows_keep_order_scope_and_executable_script_identity() {
        let root = tempfile::tempdir().unwrap();
        let script = root.path().join("startup.sh");
        std::fs::write(&script, "#!/bin/zsh\nprintf ready\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut settings = Settings::default();
        settings.set("customTerminalCommand", json!("pwd")).unwrap();
        settings.set("terminalArgs", json!("ls -la")).unwrap();
        settings
            .set(
                "terminalScripts",
                json!([
                    {"script":"selected file", "scriptPath":script, "enabled":true},
                    {"script":"disabled", "enabled":false},
                    {"script":"pending", "enabled":false, "pendingReview":true},
                    {"script":" ", "enabled":true}
                ]),
            )
            .unwrap();
        assert_eq!(
            startup_commands(&settings, root.path()).unwrap(),
            "pwd;\nls -la;\n./startup.sh"
        );
        assert!(
            startup_commands(&settings, Path::new("/"))
                .unwrap()
                .contains(script.to_str().unwrap())
        );
        std::fs::remove_file(&script).unwrap();
        assert!(
            startup_commands(&settings, root.path())
                .unwrap()
                .ends_with("./startup.sh")
        );
        settings
            .set("terminalCommandsEnabled", false.into())
            .unwrap();
        assert_eq!(startup_commands(&settings, root.path()).unwrap(), "");
    }

    #[test]
    fn selected_files_have_no_extension_or_execution_permission_filter() {
        let root = tempfile::tempdir().unwrap();
        for name in ["script", "script.sh", "script.py", "script.txt", "文件 'a'"] {
            let path = root.path().join(name);
            std::fs::write(&path, "echo ready\n").unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
            let command = script_file_command(&path, Some(root.path()));
            assert!(
                command.starts_with("./") || command.starts_with("'./"),
                "file must be passed directly to the terminal: {command}"
            );
        }
    }

    #[test]
    fn rows_execute_in_one_shell_with_comments_failure_and_multiline_fragments() {
        let mut settings = Settings::default();
        settings
            .set(
                "terminalScripts",
                json!([
                    {"script":"value=first", "enabled":true},
                    {"script":"printf '%s\\n' \"$value\" # keep comment", "enabled":true},
                    {"script":"false", "enabled":true},
                    {"script":"printf 'second\\n';", "enabled":true},
                    {"script":"cat <<'END'\nthird\nEND", "enabled":true},
                    {"script":"printf 'fourth\\n'", "enabled":true}
                ]),
            )
            .unwrap();
        let commands = startup_commands(&settings, Path::new("/")).unwrap();
        assert!(commands.contains("value=first;\n"));
        let result = std::process::Command::new("/bin/zsh")
            .args(["-fc", &commands])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(result.stdout, b"first\nsecond\nthird\nfourth\n");
    }
}
