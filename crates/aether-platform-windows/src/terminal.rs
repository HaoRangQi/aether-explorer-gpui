mod commands;
use aether_core::{AppError, AppErrorKind, Result};
pub use commands::StartupCommands;
use commands::compile_command;
pub use commands::{script_file_command, startup_commands, startup_commands_with_display};
use serde::{Deserialize, Serialize};
use std::{
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command},
};
#[derive(Clone, Debug, Default)]
pub enum Terminal {
    #[default]
    System,
    Iterm,
    Warp,
    Ghostty,
    Alacritty,
    Kitty,
    WezTerm,
    Otty(PathBuf),
    Custom {
        executable: PathBuf,
        arguments: Vec<String>,
    },
}
fn invalid(message: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, message)
}
fn powershell() -> Result<PathBuf> {
    Ok(
        super::paths::known_folder(&windows::Win32::UI::Shell::FOLDERID_System)?
            .join("WindowsPowerShell/v1.0/powershell.exe"),
    )
}
pub fn is_otty_application(path: &Path) -> bool {
    path.file_stem()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("otty"))
}
pub fn installed() -> Vec<(String, Terminal)> {
    vec![("Terminal".into(), Terminal::System)]
}
pub fn application_path(value: &str) -> Option<PathBuf> {
    let path = if value == "Terminal" {
        powershell().ok()?
    } else {
        aether_core::settings::terminals::application_path(value)?
    };
    path.is_file().then_some(path)
}
pub fn open(directory: &Path, terminal: Terminal) -> Result<()> {
    if !directory.is_absolute() || !directory.is_dir() {
        return Err(invalid("Terminal requires a local directory"));
    }
    let (executable, args) = match terminal {
        Terminal::System => (powershell()?, vec!["-NoProfile".into(), "-NoExit".into()]),
        Terminal::Custom {
            executable,
            arguments,
        } => (executable, arguments),
        Terminal::Otty(path) => (path, vec![]),
        _ => {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "Select an installed Windows terminal executable",
            ));
        }
    };
    Command::new(&executable)
        .args(args)
        .current_dir(directory)
        .creation_flags(0x00000010)
        .spawn()
        .map_err(|e| crate::io_error(e, &executable))?;
    Ok(())
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionAction {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    #[serde(default)]
    pub action_type: String,
    #[serde(default)]
    pub terminal_app: String,
    #[serde(default)]
    pub terminal_args: String,
    #[serde(skip)]
    pub terminal_display_args: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub url_template: String,
    #[serde(default)]
    pub working_directory: String,
    #[serde(default)]
    pub confirm_execution: bool,
    #[serde(default)]
    pub pending_review: bool,
}
#[derive(Clone, Debug)]
pub struct ExecutionPlan {
    action: ExtensionAction,
    directory: PathBuf,
    selection: PathBuf,
    command: String,
    display: String,
    current: PathBuf,
}
pub struct ConfirmedExecution(ExecutionPlan);
impl ExecutionPlan {
    pub fn preview(&self) -> String {
        self.preview_with_labels("Working directory", "Selected", "Open directory")
    }
    pub fn preview_with_labels(&self, directory: &str, selection: &str, _open: &str) -> String {
        format!(
            "{}\n{directory}: {}\n{}\n{selection}: {}",
            self.action.label,
            self.directory.display(),
            self.display,
            self.selection.display()
        )
    }
    pub fn is_terminal(&self) -> bool {
        matches!(self.action.action_type.as_str(), "terminal" | "application")
    }
    pub fn confirm(self) -> ConfirmedExecution {
        ConfirmedExecution(self)
    }
}
pub fn prepare_extension(
    action: &ExtensionAction,
    selection: Option<&Path>,
    current: &Path,
) -> Result<ExecutionPlan> {
    if !action.enabled || action.pending_review {
        return Err(AppError::new(
            AppErrorKind::Unsupported,
            "Review and enable this extension before running it",
        )
        .with_code("extension.review_required"));
    }
    if !current.is_absolute() || !current.is_dir() {
        return Err(invalid("Extension requires a local directory"));
    }
    let selection = selection.unwrap_or(current);
    if !selection.is_absolute() {
        return Err(invalid("Selection must be local"));
    }
    let directory = if action.working_directory == "selection" {
        if selection.is_dir() {
            selection
        } else {
            selection.parent().unwrap_or(current)
        }
    } else {
        current
    };
    let mut command = if action.action_type == "terminal" {
        action.terminal_args.clone()
    } else if action.action_type == "url" {
        action.url_template.clone()
    } else {
        action.command.clone()
    };
    let display =
        if action.action_type == "terminal" && !action.terminal_display_args.trim().is_empty() {
            compile_command(&action.terminal_display_args)?
        } else {
            command.clone()
        };
    if action.action_type == "url" {
        for (key, value) in [
            ("{path}", selection.as_os_str()),
            ("{dir}", directory.as_os_str()),
            ("{name}", selection.file_name().unwrap_or_default()),
            ("{currentPath}", current.as_os_str()),
        ] {
            let value = value
                .to_str()
                .ok_or_else(|| invalid("URL variables require valid Unicode"))?;
            let encoded: String = url::form_urlencoded::byte_serialize(value.as_bytes()).collect();
            command = command.replace(key, &encoded);
        }
        let parsed = url::Url::parse(&command).map_err(|_| invalid("Invalid extension URL"))?;
        if !matches!(parsed.scheme(), "http" | "https")
            || !parsed.username().is_empty()
            || parsed.password().is_some()
        {
            return Err(invalid(
                "Extension URLs must use HTTP(S) without credentials",
            ));
        }
    } else {
        command = compile_command(&command)?;
    }
    if !matches!(
        action.action_type.as_str(),
        "terminal" | "shell" | "url" | "application"
    ) {
        return Err(invalid("Unknown extension type"));
    }
    Ok(ExecutionPlan {
        action: action.clone(),
        directory: directory.into(),
        selection: selection.into(),
        command,
        display,
        current: current.into(),
    })
}
pub struct ExecutionHandle {
    child: Option<Child>,
    cancellable: bool,
}
impl ExecutionHandle {
    pub fn is_cancellable(&self) -> bool {
        self.cancellable && self.child.is_some()
    }
    pub fn cancel(&mut self) -> Result<bool> {
        if !self.is_cancellable() {
            return Ok(false);
        }
        if let Some(mut child) = self.child.take() {
            child
                .kill()
                .map_err(|e| crate::io_error(e, Path::new("extension")))?;
            child
                .wait()
                .map_err(|e| crate::io_error(e, Path::new("extension")))?;
        }
        Ok(true)
    }
    pub fn is_finished(&mut self) -> Result<bool> {
        let Some(child) = &mut self.child else {
            return Ok(true);
        };
        match child
            .try_wait()
            .map_err(|e| crate::io_error(e, Path::new("extension")))?
        {
            Some(status) => {
                self.child = None;
                if status.success() {
                    Ok(true)
                } else {
                    Err(AppError::internal(format!(
                        "Extension exited with {status}"
                    )))
                }
            }
            None => Ok(false),
        }
    }
}
pub fn execute_confirmed(confirmed: ConfirmedExecution) -> Result<ExecutionHandle> {
    let plan = confirmed.0;
    let terminal = plan.action.action_type == "terminal";
    if plan.action.action_type == "url" {
        super::workspace::open_url(&plan.command)?;
        return Ok(ExecutionHandle {
            child: None,
            cancellable: false,
        });
    }
    let executable = if plan.action.action_type == "application"
        || terminal && !matches!(plan.action.terminal_app.as_str(), "" | "Terminal")
    {
        aether_core::settings::terminals::application_path(&plan.action.terminal_app)
            .filter(|path| path.is_file())
            .ok_or_else(|| {
                invalid("Choose an installed Windows terminal executable")
                    .with_code("terminal.unsupported")
            })?
    } else {
        powershell()?
    };
    let mut command = Command::new(&executable);
    command.current_dir(&plan.directory);
    let shell = executable.file_stem().is_some_and(|stem| {
        let stem = stem.to_string_lossy();
        stem.eq_ignore_ascii_case("powershell") || stem.eq_ignore_ascii_case("pwsh")
    });
    command
        .env("AETHER_PATH", &plan.selection)
        .env(
            "AETHER_DIR",
            if plan.selection.is_dir() {
                plan.selection.as_path()
            } else {
                plan.selection.parent().unwrap_or(&plan.directory)
            },
        )
        .env(
            "AETHER_NAME",
            plan.selection.file_name().unwrap_or_default(),
        )
        .env("AETHER_CURRENT", &plan.current);
    if plan.action.action_type == "application" || !shell {
        if !plan.command.is_empty() {
            return Err(invalid(
                "Custom applications open folders only; select PowerShell for startup commands",
            )
            .with_code("terminal.custom_commands"));
        }
        command.arg(&plan.directory);
    } else {
        command.arg("-NoProfile");
        if terminal {
            command.arg("-NoExit");
            command.creation_flags(0x00000010);
        } else {
            command.creation_flags(0x08000000);
        }
        if !plan.command.is_empty() {
            command.args(["-Command", &plan.command]);
        }
    }
    let child = command
        .spawn()
        .map_err(|e| crate::io_error(e, &executable))?;
    Ok(ExecutionHandle {
        child: if terminal { None } else { Some(child) },
        cancellable: !terminal,
    })
}
