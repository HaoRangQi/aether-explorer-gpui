//! Windows PowerShell 命令准备，与原生进程派发分离。
use aether_core::{AppError, AppErrorKind, Result, Settings};
use std::path::Path;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StartupCommands {
    pub execution: String,
    pub display: String,
}

pub fn script_file_command(path: &Path, _directory: Option<&Path>) -> String {
    #[cfg(windows)]
    {
        if let Some(path) = path.to_str() {
            return format!("& '{}'", path.replace('\'', "''"));
        }

        use std::os::windows::ffi::OsStrExt;
        let units = path
            .as_os_str()
            .encode_wide()
            .map(|unit| format!("0x{unit:04X}"))
            .collect::<Vec<_>>()
            .join(",");
        format!("& (-join [char[]]@({units}))")
    }
    #[cfg(not(windows))]
    format!("& '{}'", path.to_string_lossy().replace('\'', "''"))
}

pub fn startup_commands(settings: &Settings, directory: &Path) -> Result<String> {
    if !settings.bool("terminalCommandsEnabled") {
        return Ok(String::new());
    }
    let mut commands: Vec<String> = ["customTerminalCommand", "terminalArgs"]
        .into_iter()
        .map(|key| settings.string(key))
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .collect();
    if let Some(rows) = settings.values["terminalScripts"].as_array() {
        for row in rows {
            if row.get("enabled").and_then(serde_json::Value::as_bool) != Some(true)
                || row["pendingReview"] == true
            {
                continue;
            }
            let command = row["script"].as_str().unwrap_or_default();
            if command.trim().is_empty() {
                continue;
            }
            if let Some(path) = aether_core::settings::terminals::script_path(row) {
                commands.push(script_file_command(&path, Some(directory)));
            } else {
                commands.push(command.to_owned());
            }
        }
    }
    let mut prepared = String::new();
    for (index, command) in commands.iter().enumerate() {
        if index > 0 {
            // PowerShell here-string 的结束标记必须独占一行。
            if commands[index - 1].contains('\n') {
                prepared.push('\n');
            } else {
                prepared.push_str(";\n");
            }
        }
        prepared.push_str(command);
    }
    Ok(prepared)
}

pub fn startup_commands_with_display(
    settings: &Settings,
    directory: &Path,
) -> Result<StartupCommands> {
    let execution = startup_commands(settings, directory)?;
    Ok(StartupCommands {
        display: execution.clone(),
        execution,
    })
}

pub(crate) fn compile_command(template: &str) -> Result<String> {
    let mut output = String::new();
    let mut quote = None;
    let mut chars = template.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{60}' && quote != Some('\'') {
            output.push(ch);
            if let Some(next) = chars.next() {
                output.push(next);
            }
            continue;
        }
        if ch == '\'' || ch == '"' {
            if quote == Some(ch) {
                if ch == '\'' && chars.peek() == Some(&ch) {
                    output.push(ch);
                    output.push(chars.next().unwrap());
                    continue;
                }
                quote = None;
            } else if quote.is_none() {
                quote = Some(ch);
            }
        }
        if ch == '{' {
            let remaining: String = chars.clone().take(12).collect();
            if let Some((key, variable)) = [
                ("path}", "AETHER_PATH"),
                ("dir}", "AETHER_DIR"),
                ("name}", "AETHER_NAME"),
                ("currentPath}", "AETHER_CURRENT"),
            ]
            .into_iter()
            .find(|(key, _)| remaining.starts_with(key))
            {
                if quote.is_some() {
                    return Err(AppError::new(AppErrorKind::InvalidPath,
                        "Remove surrounding quotes from path placeholders; placeholders are quoted automatically")
                        .with_code("terminal.placeholder_quotes"));
                }
                for _ in 0..key.len() {
                    chars.next();
                }
                // 值只经过环境块传递，PowerShell 不会把文件名再次解析为源码。
                output.push_str(&format!("\"${{env:{variable}}}\""));
                continue;
            }
        }
        output.push(ch);
    }
    Ok(output)
}
