use aether_core::{AppError, AppErrorKind, Result};
use std::{
    path::{Path, PathBuf},
    process::Command,
};
mod extension;
mod interactive;
mod otty;
mod startup;
pub use extension::*;
pub use otty::is_otty_application;
pub use startup::{
    StartupCommands, script_file_command, startup_commands, startup_commands_with_display,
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

/// Opens a terminal in a captured local directory; no path is shell source.
pub fn open(directory: &Path, terminal: Terminal) -> Result<()> {
    if !directory.is_absolute() || !directory.is_dir() {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "Terminal requires a local directory",
        ));
    }
    let mut command = match terminal {
        Terminal::System | Terminal::Iterm | Terminal::Warp => {
            let app = match terminal {
                Terminal::Iterm => "iTerm",
                Terminal::Warp => "Warp",
                _ => "Terminal",
            };
            let mut c = Command::new("/usr/bin/open");
            c.args(["-a", app, "--"]).arg(directory);
            c
        }
        Terminal::Ghostty => {
            let mut c = Command::new("/Applications/Ghostty.app/Contents/MacOS/ghostty");
            c.arg("--working-directory").arg(directory);
            c
        }
        Terminal::Alacritty => {
            let mut c = Command::new("/Applications/Alacritty.app/Contents/MacOS/alacritty");
            c.arg("--working-directory").arg(directory);
            c
        }
        Terminal::Kitty => {
            let mut c = Command::new("/Applications/kitty.app/Contents/MacOS/kitty");
            c.arg("--directory").arg(directory);
            c
        }
        Terminal::WezTerm => {
            let mut c = Command::new("/Applications/WezTerm.app/Contents/MacOS/wezterm");
            c.args(["start", "--cwd"]).arg(directory);
            c
        }
        Terminal::Custom {
            executable,
            arguments,
        } => {
            if !executable.is_absolute() {
                return Err(AppError::new(
                    AppErrorKind::InvalidPath,
                    "Custom terminal executable must be absolute",
                ));
            }
            let mut c = Command::new(executable);
            c.args(arguments);
            c
        }
        Terminal::Otty(app) => return otty::open(&app, directory, None),
    };
    command.current_dir(directory);
    // Terminal applications are long-lived; successful spawn is dispatch, not
    // proof the application has completed anything inside the terminal.
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| super::io_error(e, directory))?;
    Ok(())
}

pub fn installed() -> Vec<(String, Terminal)> {
    let mut result = vec![("Terminal".into(), Terminal::System)];
    for (name, app, terminal) in [
        ("iTerm", "iTerm.app", Terminal::Iterm),
        ("Warp", "Warp.app", Terminal::Warp),
        ("Ghostty", "Ghostty.app", Terminal::Ghostty),
        ("Alacritty", "Alacritty.app", Terminal::Alacritty),
        ("kitty", "kitty.app", Terminal::Kitty),
        ("WezTerm", "WezTerm.app", Terminal::WezTerm),
        (
            "Otty",
            "Otty.app",
            Terminal::Otty("/Applications/Otty.app".into()),
        ),
    ] {
        if Path::new("/Applications").join(app).exists() {
            result.push((name.into(), terminal));
        }
    }
    result
}

pub fn application_path(value: &str) -> Option<PathBuf> {
    if let Some(path) = aether_core::settings::terminals::application_path(value) {
        return path.is_dir().then_some(path);
    }
    let bundle_id = match value {
        "Terminal" => "com.apple.Terminal",
        "iTerm" => "com.googlecode.iterm2",
        "Warp" => "dev.warp.Warp-Stable",
        "Ghostty" => "com.mitchellh.ghostty",
        "Alacritty" => "org.alacritty",
        "kitty" => "net.kovidgoyal.kitty",
        "WezTerm" => "com.github.wez.wezterm",
        "Otty" => {
            return Path::new("/Applications/Otty.app")
                .is_dir()
                .then(|| "/Applications/Otty.app".into());
        }
        _ => return None,
    };
    super::main_thread().ok()?;
    let url = objc2_app_kit::NSWorkspace::sharedWorkspace()
        .URLForApplicationWithBundleIdentifier(&objc2_foundation::NSString::from_str(bundle_id))?;
    super::workspace::url_path(&url).ok()
}
