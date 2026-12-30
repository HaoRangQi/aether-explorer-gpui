use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn cli(root: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_aether"));
    command
        .current_dir(root)
        .env("HOME", root)
        .env("XDG_CONFIG_HOME", root);
    command
}

#[test]
fn files_without_any_desktop_configuration() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path();
    for name in ["报告 A.TXT", "notes", ".hidden.txt", "escape\u{1b}[31m"] {
        fs::write(path.join(name), b"data").unwrap();
    }
    let run = |args: &[&str]| {
        let out = cli(path).args(args).output().unwrap();
        assert!(out.status.success(), "{:?}", out.stderr);
        String::from_utf8(out.stdout).unwrap()
    };
    assert_eq!(run(&["ls", "--query", ".txt"]), "报告 A.TXT\n");
    assert_eq!(
        run(&["ls", "--hidden", "--query", "HIDDEN"]),
        ".hidden.txt\n"
    );
    assert!(!run(&["ls"]).contains('\u{1b}'));
    assert!(run(&["info", "报告 A.TXT"]).contains("4 bytes"));
    assert!(
        !cli(path)
            .args(["ls", "missing"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(fs::read_dir(path).unwrap().count(), 4);
}

#[test]
fn failed_navigation_keeps_forward_history() {
    let root = tempfile::tempdir().unwrap();
    let child = root.path().join("带 空格");
    fs::create_dir(&child).unwrap();
    fs::write(child.join("entry"), b"").unwrap();
    let mut process = cli(root.path())
        .arg("browse")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all("cd 带 空格\nback\ncd missing\nforward\npwd\nls\nquit\n".as_bytes())
        .unwrap();
    let out = process.wait_with_output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stderr).unwrap().contains("NotFound"));
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .ends_with("带 空格\nentry\n")
    );
}
