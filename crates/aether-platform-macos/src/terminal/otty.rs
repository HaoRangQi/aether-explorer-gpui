use aether_core::{AppError, AppErrorKind, Result};
use objc2_foundation::NSBundle;
use std::{
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

pub fn is_otty_application(application: &Path) -> bool {
    super::super::workspace::file_url(application)
        .ok()
        .and_then(|url| NSBundle::bundleWithURL(&url))
        .and_then(|bundle| bundle.bundleIdentifier())
        .is_some_and(|id| id.to_string() == "io.appmakes.otty")
}

pub(super) fn open(application: &Path, directory: &Path, script: Option<&str>) -> Result<()> {
    let cli = application.join("Contents/MacOS/otty-cli");
    if !cli.is_file() {
        return Err(
            AppError::new(AppErrorKind::Unsupported, "Otty CLI is unavailable")
                .with_code("terminal.otty_cli_missing")
                .at(application),
        );
    }
    let deadline = Instant::now() + Duration::from_secs(8);
    let mut launched = false;
    loop {
        // 新建正常 shell，并由 Otty 输入命令；不能使用会随命令退出的 -e/open --command。
        let mut command = Command::new(&cli);
        command
            .args(["window", "new", "--cwd"])
            .arg(directory)
            .args(["--json", "--timeout", "15000"]);
        if let Some(script) = script {
            command.arg("--command").arg(script);
        }
        let output = command
            .output()
            .map_err(|error| super::super::io_error(error, &cli))?;
        if output.status.success() {
            return Ok(());
        }
        if output.status.code() != Some(3) || Instant::now() >= deadline {
            return Err(AppError::new(
                AppErrorKind::Internal,
                String::from_utf8_lossy(&output.stderr),
            )
            .with_code("terminal.launch_failed")
            .at(application));
        }
        if !launched {
            let mut launch = Command::new("/usr/bin/open");
            launch.args(["-g", "-a"]).arg(application);
            super::super::workspace::run(launch)?;
            launched = true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::{ffi::OsStrExt, fs::PermissionsExt};

    #[test]
    fn startup_rows_are_one_new_window_command_with_time_for_shell_initialization() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("Selected Otty.app");
        let cli = app.join("Contents/MacOS/otty-cli");
        std::fs::create_dir_all(cli.parent().unwrap()).unwrap();
        let output = root.path().join("arguments");
        std::fs::write(
            &cli,
            format!(
                "#!/bin/sh\nprintf '%s\\0' \"$@\" > {}\n",
                super::super::extension::shell_bytes(output.as_os_str().as_bytes())
            ),
        )
        .unwrap();
        std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o700)).unwrap();
        let commands = "first;\n./selected-script;\nlast";
        open(&app, root.path(), Some(commands)).unwrap();
        let bytes = std::fs::read(output).unwrap();
        let args = bytes
            .split(|byte| *byte == 0)
            .filter(|value| !value.is_empty())
            .map(|value| std::str::from_utf8(value).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            args,
            [
                "window",
                "new",
                "--cwd",
                root.path().to_str().unwrap(),
                "--json",
                "--timeout",
                "15000",
                "--command",
                commands
            ]
        );
    }
}
