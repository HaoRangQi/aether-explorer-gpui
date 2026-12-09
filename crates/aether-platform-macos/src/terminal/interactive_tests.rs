use super::*;
use aether_core::Settings;
use std::{
    cell::Cell,
    fs::File,
    io::{Read, Write},
    os::{fd::FromRawFd, unix::ffi::OsStrExt},
};

thread_local! {
    static CAPTURE: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn capture_command() -> bool {
    CAPTURE.with(Cell::get)
}

fn action(app: &str, command: &str) -> ExtensionAction {
    ExtensionAction {
        id: "interactive-fixture".into(),
        label: "Terminal fixture".into(),
        enabled: true,
        action_type: "terminal".into(),
        terminal_app: app.into(),
        terminal_args: command.into(),
        terminal_display_args: command.into(),
        command: String::new(),
        url_template: String::new(),
        working_directory: "current".into(),
        confirm_execution: false,
        pending_review: false,
    }
}

#[test]
fn selected_otty_application_accepts_startup_commands() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("User's Otty.app");
    std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    std::fs::write(app.join("Contents/Info.plist"), r#"<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>io.appmakes.otty</string><key>CFBundleExecutable</key><string>Otty</string></dict></plist>"#).unwrap();
    std::fs::write(app.join("Contents/MacOS/otty-cli"), "#!/bin/sh\nexit 0\n").unwrap();
    for selected in [
        app.to_str().unwrap().to_owned(),
        url::Url::from_file_path(&app).unwrap().to_string(),
    ] {
        let result = prepare_extension(&action(&selected, "ls -la"), None, root.path());
        assert!(
            result.is_ok(),
            "selected Otty rejected startup commands: {result:?}"
        );
    }
}

#[test]
fn selected_otty_displays_path_but_dispatches_interpreter_command() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let script = root.path().join("文件 'a.sh");
    std::fs::write(&script, "#!/bin/zsh -f\nprint -r -- executed:$0\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o600)).unwrap();
    let mut settings = Settings::default();
    settings
        .set(
            "terminalScripts",
            serde_json::json!([{
                "script": super::super::script_file_command(&script, None),
                "scriptPath": Settings::local_path_value(&script).unwrap(),
                "enabled": true
            }]),
        )
        .unwrap();
    let startup = super::super::startup_commands_with_display(&settings, root.path()).unwrap();
    assert_eq!(
        startup.display,
        super::super::script_file_command(&script, Some(root.path()))
    );
    assert!(startup.execution.starts_with("/bin/zsh -f "));

    let app = root.path().join("Selected Otty.app");
    std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    std::fs::write(
        app.join("Contents/Info.plist"),
        r#"<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>io.appmakes.otty</string><key>CFBundleExecutable</key><string>Otty</string></dict></plist>"#,
    )
    .unwrap();
    let arguments = root.path().join("arguments");
    let cli = app.join("Contents/MacOS/otty-cli");
    std::fs::write(
        &cli,
        format!(
            "#!/bin/sh\nprintf '%s\\0' \"$@\" > {}\n",
            super::super::extension::shell_bytes(arguments.as_os_str().as_bytes())
        ),
    )
    .unwrap();
    std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o700)).unwrap();

    let mut action = action(app.to_str().unwrap(), &startup.execution);
    action.terminal_display_args = startup.display.clone();
    let plan = prepare_extension(&action, None, root.path()).unwrap();
    assert!(
        plan.preview()
            .contains(&format!("Otty: {}", startup.display))
    );
    assert!(!plan.preview().contains(&startup.execution));
    execute_confirmed(plan.confirm()).unwrap();

    let argument_bytes = std::fs::read(arguments).unwrap();
    let args = argument_bytes
        .split(|byte| *byte == 0)
        .filter(|value| !value.is_empty())
        .map(|value| std::str::from_utf8(value).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(args.last(), Some(&startup.execution.as_str()));
    assert_eq!(
        std::fs::metadata(&script).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

struct Pty {
    child: Child,
    master: File,
    output: String,
}

impl Pty {
    fn launch(script: &Path, home: &Path) -> Self {
        let mut master = -1;
        let mut slave = -1;
        assert_eq!(
            unsafe {
                libc::openpty(
                    &mut master,
                    &mut slave,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            },
            0
        );
        let master = unsafe { File::from_raw_fd(master) };
        let slave = unsafe { File::from_raw_fd(slave) };
        let mut command = Command::new("/bin/zsh");
        command
            .arg(script)
            .env("HOME", home)
            .env_remove("ZDOTDIR")
            .env("TERM", "xterm-256color")
            .env("TERM_PROGRAM", "Apple_Terminal")
            .env("TERM_SESSION_ID", "aether-test-session")
            .stdin(slave.try_clone().unwrap())
            .stdout(slave.try_clone().unwrap())
            .stderr(slave);
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() == -1 || libc::ioctl(0, libc::TIOCSCTTY.into(), 0) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = command.spawn().unwrap();
        use std::os::fd::AsRawFd;
        unsafe {
            libc::fcntl(master.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK);
        }
        Self {
            child,
            master,
            output: String::new(),
        }
    }

    fn wait_for(&mut self, predicate: impl Fn(&str) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let mut bytes = [0; 8192];
            if let Ok(length) = self.master.read(&mut bytes) {
                self.output
                    .push_str(&String::from_utf8_lossy(&bytes[..length]));
            }
            if predicate(&self.output) {
                return;
            }
            assert!(
                self.child.try_wait().unwrap().is_none(),
                "terminal exited before accepting another command: {}",
                self.output
            );
            assert!(
                Instant::now() < deadline,
                "terminal output timed out: {}",
                self.output
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            unsafe {
                libc::kill(-(self.child.id() as i32), libc::SIGKILL);
            }
            let _ = self.child.wait();
        }
    }
}

#[test]
fn interactive_terminal_shows_and_remembers_path_but_executes_interpreter() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    std::fs::create_dir(&home).unwrap();
    std::fs::write(home.join(".zshrc"), "PROMPT='aether-ready> '\n").unwrap();
    let script = root.path().join("文件 'a.sh");
    std::fs::write(&script, "#!/bin/zsh -f\nprint -r -- executed:$0\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o600)).unwrap();
    let mut settings = Settings::default();
    settings
        .set(
            "terminalScripts",
            serde_json::json!([{
                "script": super::super::script_file_command(&script, None),
                "scriptPath": Settings::local_path_value(&script).unwrap(),
                "enabled": true
            }]),
        )
        .unwrap();
    let startup = super::super::startup_commands_with_display(&settings, root.path()).unwrap();
    assert_eq!(
        startup.display,
        super::super::script_file_command(&script, Some(root.path()))
    );
    assert!(startup.execution.starts_with("/bin/zsh -f "));

    let mut configured = action("Terminal", &startup.execution);
    configured.terminal_display_args = startup.display.clone();
    CAPTURE.with(|value| value.set(true));
    let result = execute_confirmed(
        prepare_extension(&configured, None, root.path())
            .unwrap()
            .confirm(),
    );
    CAPTURE.with(|value| value.set(false));
    let handle = result.unwrap();
    let command_file = handle
        .directory
        .as_ref()
        .unwrap()
        .path()
        .join("startup.zsh");
    let startup_source = std::fs::read_to_string(&command_file).unwrap();
    assert!(startup_source.contains(&format!(
        "builtin print -r -- {}",
        super::super::extension::shell_bytes(startup.display.as_bytes())
    )));
    assert!(startup_source.contains(&format!(
        "eval -- {}",
        super::super::extension::shell_bytes(startup.execution.as_bytes())
    )));

    let mut session = Pty::launch(
        &handle
            .directory
            .as_ref()
            .unwrap()
            .path()
            .join("action.command"),
        &home,
    );
    session.wait_for(|output| {
        output.contains(&startup.display)
            && output.contains(&format!(
                "executed:./{}",
                script.file_name().unwrap().to_string_lossy()
            ))
            && output.matches("aether-ready> ").count() >= 2
    });
    assert!(
        !session.output.contains(&startup.execution),
        "the interpreter invocation was shown instead of the selected path"
    );
    assert_eq!(
        std::fs::metadata(&script).unwrap().permissions().mode() & 0o777,
        0o600
    );
    session.master.write_all(b"exit\n").unwrap();
}

#[test]
fn startup_displays_commands_and_keeps_the_same_interactive_shell_after_failure() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    std::fs::create_dir(&home).unwrap();
    std::fs::write(
        home.join(".zshrc"),
        "PROMPT='aether-ready> '\nalias aether_alias='printf alias-loaded'\n",
    )
    .unwrap();
    CAPTURE.with(|value| value.set(true));
    let mut handle = execute_confirmed(
        prepare_extension(
            &action(
                "Terminal",
                "AETHER_FIXTURE=ready\naether_alias\nprintf '\\nstartup-ran\\n'\nfalse",
            ),
            None,
            root.path(),
        )
        .unwrap()
        .confirm(),
    )
    .unwrap();
    CAPTURE.with(|value| value.set(false));
    let script = handle
        .directory
        .as_ref()
        .unwrap()
        .path()
        .join("action.command");
    let mut session = Pty::launch(&script, &home);
    session.wait_for(|output| {
        output.contains("alias-loaded") && output.matches("aether-ready> ").count() >= 2
    });
    assert!(
        session.output.contains("AETHER_FIXTURE=ready"),
        "startup command is hidden"
    );
    assert!(session.child.try_wait().unwrap().is_none());
    assert!(
        !session.output.contains("Directory not empty"),
        "startup leaked a temporary shell session: {}",
        session.output
    );
    session
        .master
        .write_all(b"printf 'continued:%s\\n' \"$AETHER_FIXTURE\"\npwd\nprintf 'history:%s\\n' \"$SHELL_SESSION_DIR\"\n")
        .unwrap();
    session.wait_for(|output| {
        output.contains("continued:ready")
            && output.contains(root.path().to_str().unwrap())
            && output.contains(&format!("history:{}", home.join(".zsh_sessions").display()))
    });
    assert!(
        handle.is_finished().unwrap(),
        "launch handle kept ownership of the user's interactive session"
    );
    assert!(!script.exists(), "startup file was not cleaned");
    session.master.write_all(b"exit\n").unwrap();
}
