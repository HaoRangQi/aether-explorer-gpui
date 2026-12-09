use aether_core::Result;
use std::{
    collections::HashMap,
    ffi::OsString,
    io::Write,
    os::unix::{ffi::OsStrExt, fs::OpenOptionsExt},
    path::Path,
};

fn write(directory: &Path, name: &str, contents: &str, mode: u32) -> Result<()> {
    let path = directory.join(name);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(&path)
        .map_err(|error| super::super::io_error(error, &path))?;
    file.write_all(contents.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|error| super::super::io_error(error, &path))
}

// 临时 ZDOTDIR 只接管这次启动，随后恢复用户目录；不修改用户的任何启动文件。
const RESTORE: &str = r#"if [[ -n $_aether_zdotdir_set ]]; then
    builtin export ZDOTDIR="$_aether_zdotdir"
else
    builtin unset ZDOTDIR
fi
"#;
const CAPTURE: &str = r#"builtin typeset -g _aether_zdotdir_set="${ZDOTDIR+x}" _aether_zdotdir="${ZDOTDIR-}"
builtin typeset -g _aether_global_rcs="$options[globalrcs]"
builtin unsetopt globalrcs
builtin export ZDOTDIR="$AETHER_STARTUP_DIR"
"#;
const GLOBAL_RCS: &str = r#"if [[ $_aether_global_rcs == on ]]; then builtin setopt globalrcs; fi
"#;

pub(super) fn prepare(
    directory: &Path,
    variables: &HashMap<&str, OsString>,
    script: &str,
    display: &str,
) -> Result<tempfile::TempDir> {
    let resource = tempfile::Builder::new()
        .prefix("aether-terminal-")
        .tempdir()
        .map_err(|error| super::super::io_error(error, directory))?;
    let root = resource.path();
    let root_word = super::extension::shell_bytes(root.as_os_str().as_bytes());
    let script_word = super::extension::shell_bytes(script.as_bytes());
    let display_word = super::extension::shell_bytes(display.as_bytes());
    let mut launcher = format!(
        "#!/bin/zsh -f\ncd -- {} || exit\n",
        super::extension::shell_bytes(directory.as_os_str().as_bytes())
    );
    for (key, value) in variables {
        launcher.push_str(&format!(
            "export {}={}\n",
            super::extension::env_name(key),
            super::extension::shell_bytes(value.as_os_str().as_bytes())
        ));
    }
    launcher.push_str(&format!(r#"export AETHER_ORIGINAL_ZDOTDIR_SET="${{ZDOTDIR+x}}" AETHER_ORIGINAL_ZDOTDIR="${{ZDOTDIR-}}"
export AETHER_STARTUP_DIR={root_word}
export ZDOTDIR="$AETHER_STARTUP_DIR"
# 新窗口只显示用户命令，不把临时引导文件当作用户命令。
printf '\033[2J\033[H'
exec /bin/zsh -il
"#));
    write(root, "action.command", &launcher, 0o700)?;
    write(
        root,
        ".zshenv",
        &format!(
            r#"if [[ -n $AETHER_ORIGINAL_ZDOTDIR_SET ]]; then
    builtin export ZDOTDIR="$AETHER_ORIGINAL_ZDOTDIR"
else
    builtin unset ZDOTDIR
fi
builtin unset AETHER_ORIGINAL_ZDOTDIR_SET AETHER_ORIGINAL_ZDOTDIR
if [[ -r "${{ZDOTDIR-$HOME}}/.zshenv" ]]; then builtin source -- "${{ZDOTDIR-$HOME}}/.zshenv"; fi
{CAPTURE}"#
        ),
        0o600,
    )?;
    write(
        root,
        ".zprofile",
        &format!(
            "{RESTORE}{GLOBAL_RCS}if [[ -o globalrcs && -r /etc/zprofile ]]; then builtin source /etc/zprofile; fi\nif [[ -r \"${{ZDOTDIR-$HOME}}/.zprofile\" ]]; then builtin source -- \"${{ZDOTDIR-$HOME}}/.zprofile\"; fi\n{CAPTURE}"
        ),
        0o600,
    )?;
    write(
        root,
        ".zshrc",
        &format!(
            r#"{RESTORE}{GLOBAL_RCS}
# 系统配置也需要真实 ZDOTDIR，才能正确保存 Terminal 会话和历史。
if [[ -o globalrcs && -r /etc/zshrc ]]; then builtin source /etc/zshrc; fi
if [[ -r "${{ZDOTDIR-$HOME}}/.zshrc" ]]; then builtin source -- "${{ZDOTDIR-$HOME}}/.zshrc"; fi
_aether_startup() {{
    precmd_functions=("${{(@)precmd_functions:#_aether_startup}}")
    builtin unfunction _aether_startup
    builtin source -- {root_word}/startup.zsh
}}
builtin typeset -ag precmd_functions
precmd_functions+=(_aether_startup)
"#
        ),
        0o600,
    )?;
    write(
        root,
        "startup.zsh",
        &format!(
            r#"builtin unset AETHER_STARTUP_DIR _aether_zdotdir_set _aether_zdotdir _aether_global_rcs
/bin/rm -- {root_word}/action.command {root_word}/.zshenv {root_word}/.zprofile {root_word}/.zshrc {root_word}/startup.zsh
/bin/rmdir -- {root_word}
builtin print -Pn -- "$PROMPT"
builtin print -r -- {display_word}
builtin print -sr -- {display_word}
eval -- {script_word}
"#
        ),
        0o600,
    )?;
    Ok(resource)
}
