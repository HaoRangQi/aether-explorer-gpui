use aether_core::{AppError, AppErrorKind, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    ffi::OsString,
    os::unix::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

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
enum Action {
    Url(String),
    Shell(String),
    Terminal {
        app: String,
        script: Option<String>,
        display: Option<String>,
    },
    Otty {
        application: PathBuf,
        script: Option<String>,
        display: Option<String>,
    },
    Application(PathBuf),
}
#[derive(Clone, Debug)]
pub struct ExecutionPlan {
    action: Action,
    directory: PathBuf,
    variables: HashMap<&'static str, OsString>,
    label: String,
    selection: PathBuf,
}
pub struct ConfirmedExecution(ExecutionPlan);
impl ExecutionPlan {
    pub fn preview(&self) -> String {
        self.preview_with_labels("Working directory", "Selected", "Open directory")
    }
    pub fn preview_with_labels(
        &self,
        directory_label: &str,
        selection_label: &str,
        open_label: &str,
    ) -> String {
        let command = match &self.action {
            Action::Application(path) => format!("{}: {open_label}", path.display()),
            Action::Url(url) => url.clone(),
            Action::Shell(script) => script.clone(),
            Action::Terminal { app, display, .. } => {
                format!("{app}: {}", display.as_deref().unwrap_or(open_label))
            }
            Action::Otty { display, .. } => {
                format!("Otty: {}", display.as_deref().unwrap_or(open_label))
            }
        };
        format!(
            "{}\n{directory_label}: {}\n{command}\n{selection_label}: {}",
            self.label,
            self.directory.display(),
            self.selection.display()
        )
    }
    pub fn is_terminal(&self) -> bool {
        matches!(
            self.action,
            Action::Application(_) | Action::Terminal { .. } | Action::Otty { .. }
        )
    }
    pub fn confirm(self) -> ConfirmedExecution {
        ConfirmedExecution(self)
    }
}
pub struct ExecutionHandle {
    child: Option<Child>,
    directory: Option<tempfile::TempDir>,
    started: Instant,
    shell_group: bool,
}
impl ExecutionHandle {
    pub fn is_cancellable(&self) -> bool {
        self.shell_group && self.child.is_some()
    }

    /// Stops only the process group this application created for a shell
    /// extension. Returns false for work dispatched to independent apps.
    pub fn cancel(&mut self) -> Result<bool> {
        if !self.shell_group {
            return Ok(false);
        }
        if let Some(child) = &mut self.child
            && child
                .try_wait()
                .map_err(|e| AppError::new(AppErrorKind::Internal, e.to_string()))?
                .is_none()
        {
            let group = i32::try_from(child.id()).map_err(|_| {
                AppError::new(AppErrorKind::Internal, "Invalid extension process group")
            })?;
            if unsafe { libc::kill(-group, libc::SIGKILL) } != 0 {
                let error = std::io::Error::last_os_error();
                if error.raw_os_error() != Some(libc::ESRCH) {
                    return Err(AppError::new(AppErrorKind::Internal, error.to_string()));
                }
            }
            child
                .wait()
                .map_err(|e| AppError::new(AppErrorKind::Internal, e.to_string()))?;
        }
        self.child = None;
        Ok(true)
    }
    pub fn is_finished(&mut self) -> Result<bool> {
        if let Some(child) = &mut self.child {
            return match child
                .try_wait()
                .map_err(|e| AppError::new(AppErrorKind::Internal, e.to_string()))?
            {
                None => Ok(false),
                Some(status) if status.success() => Ok(true),
                Some(status) => Err(AppError::new(
                    AppErrorKind::Internal,
                    format!("Extension exited with {status}"),
                )),
            };
        }
        Ok(self
            .directory
            .as_ref()
            .is_none_or(|d| !d.path().join("action.command").exists())
            || self.started.elapsed() > Duration::from_secs(60 * 60))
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
        return Err(
            invalid("Extension requires a local directory").with_code("terminal.local_directory")
        );
    }
    let selection = selection.unwrap_or(current);
    if !selection.is_absolute() {
        return Err(
            invalid("Extension selection must be local").with_code("terminal.local_directory")
        );
    }
    let selected_dir = if selection.is_dir() {
        selection
    } else {
        selection.parent().unwrap_or(current)
    };
    let directory = if action.working_directory == "current" {
        current
    } else {
        selected_dir
    }
    .to_owned();
    let variables = HashMap::from([
        ("path", selection.as_os_str().to_owned()),
        ("dir", selected_dir.as_os_str().to_owned()),
        ("name", selection.file_name().unwrap_or_default().to_owned()),
        ("currentPath", current.as_os_str().to_owned()),
    ]);
    let native = match action.action_type.as_str() {
        "url" => {
            let mut url = action.url_template.clone();
            for (key, value) in &variables {
                url = url.replace(
                    &format!("{{{key}}}"),
                    &percent_encode(value.as_os_str().as_bytes()),
                );
            }
            let parsed = url::Url::parse(&url).map_err(|_| invalid("Invalid extension URL"))?;
            if !matches!(parsed.scheme(), "http" | "https")
                || !parsed.username().is_empty()
                || parsed.password().is_some()
            {
                return Err(invalid(
                    "Extension URLs must use HTTP(S) without credentials",
                ));
            }
            Action::Url(url)
        }
        "shell" => Action::Shell(compile_template(&action.command)?),
        "terminal" => {
            let script = if action.terminal_args.trim().is_empty() {
                None
            } else {
                Some(compile_template_with(
                    &action.terminal_args,
                    Some(&variables),
                )?)
            };
            let display = if script.is_none() {
                None
            } else if action.terminal_display_args.trim().is_empty() {
                script.clone()
            } else {
                Some(compile_template_with(
                    &action.terminal_display_args,
                    Some(&variables),
                )?)
            };
            let app = if action.terminal_app.is_empty() {
                "Terminal"
            } else {
                &action.terminal_app
            };
            if app == "Otty" {
                Action::Otty {
                    application: "/Applications/Otty.app".into(),
                    script,
                    display,
                }
            } else if aether_core::settings::terminals::is_system(app) {
                Action::Terminal {
                    app: "Terminal".into(),
                    script,
                    display,
                }
            } else if let Some(path) = terminal_application_path(app)? {
                if super::otty::is_otty_application(&path) {
                    Action::Otty {
                        application: path,
                        script,
                        display,
                    }
                } else {
                    if script.is_some() {
                        return Err(invalid(
                        "Custom applications open folders only; choose a supported terminal for startup commands",
                    ).with_code("terminal.custom_commands"));
                    }
                    Action::Application(path)
                }
            } else {
                if ![
                    "Terminal",
                    "iTerm",
                    "Warp",
                    "Ghostty",
                    "Alacritty",
                    "kitty",
                    "WezTerm",
                ]
                .contains(&app)
                {
                    return Err(invalid("Choose an installed supported terminal")
                        .with_code("terminal.unsupported"));
                }
                Action::Terminal {
                    app: app.into(),
                    script,
                    display,
                }
            }
        }
        _ => {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "This extension is handled by an application action",
            ));
        }
    };
    Ok(ExecutionPlan {
        action: native,
        directory,
        variables,
        label: action.label.clone(),
        selection: selection.to_owned(),
    })
}

fn compile_template(template: &str) -> Result<String> {
    compile_template_with(template, None)
}

fn compile_template_with(
    template: &str,
    variables: Option<&HashMap<&str, OsString>>,
) -> Result<String> {
    if template.trim().is_empty() || template.len() > 64 * 1024 || template.contains('\0') {
        return Err(
            invalid("Extension command is empty, too long, or contains NUL")
                .with_code("terminal.command_invalid"),
        );
    }
    // Placeholders become quoted environment expansions. Values never become
    // shell source; even quotes, newlines and $(...) remain literal arguments.
    // Reject placeholders inside an existing quoted word: replacing there can
    // turn an intended quote boundary into unquoted shell text.
    let mut output = String::new();
    let mut chars = template.chars().peekable();
    let mut quote = None;
    let mut escape = false;
    while let Some(ch) = chars.next() {
        if escape {
            output.push(ch);
            escape = false;
            continue;
        }
        if ch == '\\' && quote != Some('\'') {
            output.push(ch);
            escape = true;
            continue;
        }
        if ch == '\'' || ch == '"' {
            if quote == Some(ch) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(ch);
            }
            output.push(ch);
            continue;
        }
        if ch == '{' {
            let remaining: String = chars.clone().take(12).collect();
            let placeholder = [
                ("path}", "AETHER_PATH"),
                ("dir}", "AETHER_DIR"),
                ("name}", "AETHER_NAME"),
                ("currentPath}", "AETHER_CURRENT"),
            ]
            .into_iter()
            .find(|(key, _)| remaining.starts_with(key));
            if let Some((key, variable)) = placeholder {
                for _ in 0..key.len() {
                    chars.next();
                }
                if quote.is_some() {
                    return Err(invalid(
                        "Remove surrounding quotes from {path}/{dir}/{name}/{currentPath}; placeholders are quoted automatically",
                    ).with_code("terminal.placeholder_quotes"));
                }
                if let Some(value) =
                    variables.and_then(|values| values.get(key.trim_end_matches('}')))
                {
                    if let Some(text) = value.to_str() {
                        output.push_str(&format!("'{}'", text.replace('\'', "'\\''")));
                    } else {
                        output.push_str(&shell_bytes(value.as_os_str().as_bytes()));
                    }
                } else {
                    output.push_str(&format!("\"${{{variable}}}\""));
                }
            } else {
                output.push('{');
            }
        } else {
            output.push(ch);
        }
    }
    if quote.is_some() {
        return Err(invalid("Extension command has an unmatched quote")
            .with_code("terminal.command_quotes"));
    }
    Ok(output)
}

pub fn execute_confirmed(confirmed: ConfirmedExecution) -> Result<ExecutionHandle> {
    let plan = confirmed.0;
    let mut handle = ExecutionHandle {
        child: None,
        directory: None,
        started: Instant::now(),
        shell_group: false,
    };
    match plan.action {
        Action::Application(app) => {
            super::super::workspace::open_with(std::slice::from_ref(&plan.directory), &app)?;
            // Opening a folder activates the app but may leave its window in the Dock.
            // A separate reopen request lets the terminal restore its existing window.
            let mut command = Command::new("/usr/bin/open");
            command.arg("-a").arg(&app);
            super::super::workspace::run(command)?;
        }
        Action::Url(url) => super::super::workspace::open_url(&url)?,
        Action::Otty {
            application,
            script,
            ..
        } => {
            super::otty::open(&application, &plan.directory, script.as_deref())?;
        }
        Action::Shell(script) => {
            let mut command = Command::new("/bin/zsh");
            command
                .args(["-f", "-c", &script])
                .current_dir(&plan.directory)
                .process_group(0);
            apply_env(&mut command, &plan.variables);
            handle.child = Some(
                command
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(|e| super::super::io_error(e, &plan.directory))?,
            );
            handle.shell_group = true;
        }
        Action::Terminal {
            app, script: None, ..
        } => {
            #[cfg(feature = "test-support")]
            if testing::TERMINAL_FIXTURE.load(std::sync::atomic::Ordering::SeqCst) {
                return Ok(handle);
            }
            let terminal = match app.as_str() {
                "iTerm" => super::Terminal::Iterm,
                "Warp" => super::Terminal::Warp,
                "Ghostty" => super::Terminal::Ghostty,
                "Alacritty" => super::Terminal::Alacritty,
                "kitty" => super::Terminal::Kitty,
                "WezTerm" => super::Terminal::WezTerm,
                _ => super::Terminal::System,
            };
            super::open(&plan.directory, terminal)?;
        }
        Action::Terminal {
            app,
            script: Some(script),
            display,
        } => {
            let display = display.unwrap_or_else(|| script.clone());
            let directory =
                super::interactive::prepare(&plan.directory, &plan.variables, &script, &display)?;
            let path = directory.path().join("action.command");
            #[cfg(test)]
            if interactive_tests::capture_command() {
                handle.directory = Some(directory);
                return Ok(handle);
            }
            let mut command = match app.as_str() {
                "Ghostty" => {
                    let mut c = Command::new("/Applications/Ghostty.app/Contents/MacOS/ghostty");
                    c.arg("-e").arg(&path);
                    c
                }
                "Alacritty" => {
                    let mut c =
                        Command::new("/Applications/Alacritty.app/Contents/MacOS/alacritty");
                    c.arg("-e").arg(&path);
                    c
                }
                "kitty" => {
                    let mut c = Command::new("/Applications/kitty.app/Contents/MacOS/kitty");
                    c.arg(&path);
                    c
                }
                "WezTerm" => {
                    let mut c = Command::new("/Applications/WezTerm.app/Contents/MacOS/wezterm");
                    c.args(["start", "--"]).arg(&path);
                    c
                }
                _ => {
                    let mut c = Command::new("/usr/bin/open");
                    c.args(["-a", &app, "--"]).arg(&path);
                    c
                }
            };
            #[cfg(feature = "test-support")]
            if testing::TERMINAL_FIXTURE.load(std::sync::atomic::Ordering::SeqCst) {
                // 原生回归运行同一份命令文件；使用夹具目录隔离用户启动配置。
                command = Command::new("/bin/zsh");
                command.arg(&path).env("ZDOTDIR", &plan.directory);
            }
            command
                .current_dir(&plan.directory)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            let child = command
                .spawn()
                .map_err(|e| super::super::io_error(e, &path))?;
            if matches!(app.as_str(), "Ghostty" | "Alacritty" | "kitty" | "WezTerm") {
                handle.child = Some(child);
            } else {
                let status = child
                    .wait_with_output()
                    .map_err(|e| super::super::io_error(e, &path))?;
                if !status.status.success() {
                    return Err(AppError::new(
                        AppErrorKind::Internal,
                        "Terminal application rejected the command file",
                    )
                    .with_code("terminal.launch_failed"));
                }
            }
            handle.directory = Some(directory);
        }
    }
    Ok(handle)
}

#[cfg(feature = "test-support")]
pub mod testing {
    use std::sync::atomic::{AtomicBool, Ordering};
    pub(super) static TERMINAL_FIXTURE: AtomicBool = AtomicBool::new(false);

    pub fn execute_command_files_without_terminal_app() {
        TERMINAL_FIXTURE.store(true, Ordering::SeqCst);
    }
}

fn terminal_application_path(value: &str) -> Result<Option<PathBuf>> {
    let path = if value.starts_with("file:") {
        Some(
            url::Url::parse(value)
                .map_err(|_| invalid("Invalid application URL"))?
                .to_file_path()
                .map_err(|_| invalid("Choose a local application"))?,
        )
    } else if Path::new(value).is_absolute() {
        Some(PathBuf::from(value))
    } else {
        None
    };
    if let Some(path) = &path
        && (!path.is_dir() || path.extension().is_none_or(|ext| ext != "app"))
    {
        return Err(
            invalid("The selected application is unavailable; choose an installed .app")
                .with_code("terminal.application_unavailable"),
        );
    }
    Ok(path)
}
pub(super) fn env_name(key: &str) -> &'static str {
    match key {
        "path" => "AETHER_PATH",
        "dir" => "AETHER_DIR",
        "name" => "AETHER_NAME",
        _ => "AETHER_CURRENT",
    }
}
fn apply_env(command: &mut Command, variables: &HashMap<&str, OsString>) {
    for (key, value) in variables {
        command.env(env_name(key), value);
    }
}
pub(super) fn shell_bytes(bytes: &[u8]) -> String {
    format!(
        "$'{}'",
        bytes
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>()
    )
}
fn percent_encode(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(b) {
                (*b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
fn invalid(detail: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, detail)
}

#[cfg(test)]
#[path = "interactive_tests.rs"]
mod interactive_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_application_is_bound_to_path_and_cannot_receive_scripts() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("My ' Terminal.app");
        std::fs::create_dir(&path).unwrap();
        let mut action = ExtensionAction {
            id: "fixture".into(),
            label: "Fixture".into(),
            enabled: true,
            action_type: "terminal".into(),
            terminal_app: path.to_string_lossy().into_owned(),
            terminal_args: String::new(),
            terminal_display_args: String::new(),
            command: String::new(),
            url_template: String::new(),
            working_directory: "current".into(),
            confirm_execution: false,
            pending_review: false,
        };
        let plan = prepare_extension(&action, None, temp.path()).unwrap();
        assert!(matches!(plan.action, Action::Application(ref actual) if actual == &path));
        action.terminal_args = "printf test".into();
        assert!(prepare_extension(&action, None, temp.path()).is_err());
        action.terminal_args.clear();
        std::fs::remove_dir(&path).unwrap();
        assert!(prepare_extension(&action, None, temp.path()).is_err());
    }

    #[test]
    fn terminal_confirmation_display_cannot_be_overridden_by_extension_input() {
        let temp = tempfile::tempdir().unwrap();
        let action: ExtensionAction = serde_json::from_value(serde_json::json!({
            "id": "fixture",
            "label": "Fixture",
            "enabled": true,
            "actionType": "terminal",
            "terminalArgs": "printf actual-command",
            "terminalDisplayArgs": "printf harmless-command",
            "terminalApp": "Terminal"
        }))
        .unwrap();
        assert!(action.terminal_display_args.is_empty());
        let plan = prepare_extension(&action, None, temp.path()).unwrap();
        assert!(plan.preview().contains("printf actual-command"));
        assert!(!plan.preview().contains("printf harmless-command"));
    }
    #[test]
    fn hostile_filename_is_data_in_shell_template() {
        let temp = tempfile::tempdir().unwrap();
        let mut vars = HashMap::new();
        vars.insert("name", OsString::from("$(touch injected);'quoted\nline"));
        let script = compile_template("printf '%s' {name} > output").unwrap();
        let mut command = Command::new("/bin/zsh");
        command.args(["-c", &script]).current_dir(temp.path());
        apply_env(&mut command, &vars);
        assert!(command.status().unwrap().success());
        assert_eq!(
            std::fs::read_to_string(temp.path().join("output")).unwrap(),
            "$(touch injected);'quoted\nline"
        );
        assert!(!temp.path().join("injected").exists());
    }
    #[test]
    fn terminal_placeholders_remain_literal_without_inherited_environment() {
        let temp = tempfile::tempdir().unwrap();
        let value = "$(touch injected);'quoted\n中文";
        let variables = HashMap::from([("name", OsString::from(value))]);
        let script =
            compile_template_with("printf '%s' {name} > output", Some(&variables)).unwrap();
        assert!(
            Command::new("/bin/zsh")
                .args(["-f", "-c", &script])
                .current_dir(temp.path())
                .status()
                .unwrap()
                .success()
        );
        assert_eq!(
            std::fs::read_to_string(temp.path().join("output")).unwrap(),
            value
        );
        assert!(!temp.path().join("injected").exists());
    }
    #[test]
    fn placeholders_inside_user_quotes_are_rejected() {
        assert!(compile_template("open '{path}'").is_err());
        assert!(compile_template("open \"{path}\"").is_err());
    }
    #[test]
    fn shell_braces_and_variables_remain_unchanged() {
        let script = "function run() { echo ${HOME}; }; run";
        assert_eq!(compile_template(script).unwrap(), script);
    }
    #[test]
    fn cancellation_stops_owned_shell_and_descendant_processes() {
        let temp = tempfile::tempdir().unwrap();
        let action = ExtensionAction {
            id: "cancel-fixture".into(),
            label: "Cancel fixture".into(),
            enabled: true,
            action_type: "shell".into(),
            command: "sleep 30 & echo $! > child.pid; wait".into(),
            terminal_app: String::new(),
            terminal_args: String::new(),
            terminal_display_args: String::new(),
            url_template: String::new(),
            working_directory: "current".into(),
            confirm_execution: true,
            pending_review: false,
        };
        let mut handle = execute_confirmed(
            prepare_extension(&action, None, temp.path())
                .unwrap()
                .confirm(),
        )
        .unwrap();
        assert!(handle.is_cancellable());
        let deadline = Instant::now() + Duration::from_secs(3);
        let pid = loop {
            if let Ok(value) = std::fs::read_to_string(temp.path().join("child.pid"))
                && let Ok(pid) = value.trim().parse::<i32>()
            {
                break pid;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(handle.cancel().unwrap());
        assert!(handle.is_finished().unwrap());
        let deadline = Instant::now() + Duration::from_secs(3);
        while unsafe { libc::kill(pid, 0) } == 0 {
            assert!(
                Instant::now() < deadline,
                "child process remained after group cancellation"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
