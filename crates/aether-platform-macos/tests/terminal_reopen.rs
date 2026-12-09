//! Opt-in desktop regression, independent of Accessibility and Automation grants.
use aether_platform_macos::terminal::{ExtensionAction, execute_confirmed, prepare_extension};
use serde_json::Value;
use std::{
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

struct FixtureProcess(i32);
impl Drop for FixtureProcess {
    fn drop(&mut self) {
        unsafe {
            libc::kill(self.0, libc::SIGTERM);
        }
    }
}

fn events(journal: &Path) -> Vec<Value> {
    std::fs::read_to_string(journal)
        .unwrap()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

fn wait_for(journal: &Path, predicate: impl Fn(&[Value]) -> bool) -> Vec<Value> {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        let events = events(journal);
        if predicate(&events) {
            return events;
        }
        assert!(Instant::now() < deadline, "terminal events: {events:#?}");
        std::thread::sleep(Duration::from_millis(30));
    }
}

#[test]
#[ignore = "launches an isolated native fixture; run in a macOS desktop session"]
fn custom_terminal_reopens_minimized_window_and_receives_directory() {
    let temp = tempfile::tempdir().unwrap();
    let app = temp.path().join("Aether's 终端 Fixture.app");
    let contents = app.join("Contents");
    std::fs::create_dir_all(contents.join("MacOS")).unwrap();
    std::fs::write(
        contents.join("Info.plist"),
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>fixture</string>
<key>CFBundleIdentifier</key><string>com.aether.terminal-fixture.{}</string>
<key>CFBundlePackageType</key><string>APPL</string>
</dict></plist>"#,
            std::process::id()
        ),
    )
    .unwrap();
    assert!(
        Command::new("/usr/bin/clang")
            .args(["-fobjc-arc", "-framework", "AppKit"])
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/terminal-reopen.m"))
            .arg("-o")
            .arg(contents.join("MacOS/fixture"))
            .status()
            .unwrap()
            .success()
    );
    let journal = temp.path().join("events.jsonl");
    std::fs::write(&journal, "").unwrap();
    assert!(
        Command::new("/usr/bin/open")
            .args(["-g", "-a"])
            .arg(&app)
            .arg("--args")
            .arg(&journal)
            .status()
            .unwrap()
            .success()
    );
    let ready = wait_for(&journal, |events| {
        events.iter().any(|e| e["event"] == "ready")
    });
    let ready = ready.iter().find(|e| e["event"] == "ready").unwrap();
    let _process = FixtureProcess(ready["pid"].as_i64().unwrap() as i32);
    assert_eq!(ready["minimized"], true);

    let action = ExtensionAction {
        id: "terminal-fixture".into(),
        label: "Terminal fixture".into(),
        enabled: true,
        action_type: "terminal".into(),
        terminal_app: app.to_str().unwrap().into(),
        terminal_args: String::new(),
        terminal_display_args: String::new(),
        command: String::new(),
        url_template: String::new(),
        working_directory: "selection".into(),
        confirm_execution: false,
        pending_review: false,
    };
    for index in 1..=2 {
        let directory = temp.path().join(format!("目录 '{index}' $(literal)"));
        std::fs::create_dir(&directory).unwrap();
        let directory = directory.canonicalize().unwrap();
        execute_confirmed(
            prepare_extension(&action, Some(&directory), temp.path())
                .unwrap()
                .confirm(),
        )
        .unwrap();
        let observed = wait_for(&journal, |events| {
            events.iter().filter(|e| e["event"] == "reopen").count() == index
        });
        let reopened = observed
            .iter()
            .rev()
            .find(|e| e["event"] == "reopen")
            .unwrap();
        assert_eq!(reopened["minimized"], false);
        assert_eq!(reopened["visible"], true);
        assert_eq!(reopened["active"], true);
        assert!(
            observed
                .iter()
                .any(|e| e["event"] == "directory" && e["path"] == directory.to_str().unwrap())
        );
        wait_for(&journal, |events| {
            events
                .iter()
                .filter(|e| e["event"] == "minimized-again")
                .count()
                == index
        });
    }
}
