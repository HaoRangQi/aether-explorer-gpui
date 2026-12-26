mod support;

use aether_core::{
    AppErrorKind, Store,
    ai::{ApprovedInputs, execute_recorded_plan, parse_plan},
};
use std::fs;
use support::{TestAtomic, TestTrash};

const GROUP_FILES: &str = r#"{"schemaVersion":1,"summary":"Group selected files","operations":[
    {"type":"create_directory","id":"group","parent":"dir:0","name":"Reports"},
    {"type":"move","id":"file","source":"input:0","destination":"result:group"}
]}"#;

#[cfg(unix)]
#[test]
fn approved_directory_link_and_created_folder_keep_their_recorded_destinations() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("report.txt");
    let directory = root.path().join("archive");
    let link = root.path().join("shortcut");
    fs::write(&source, b"report").unwrap();
    fs::create_dir(&directory).unwrap();
    support::symlink(&directory, &link).unwrap();
    let inputs = ApprovedInputs::capture(std::slice::from_ref(&source), &[link]).unwrap();
    let plan = parse_plan(GROUP_FILES, &inputs).unwrap().confirm();
    let store = Store::open_memory().unwrap();
    let results = execute_recorded_plan(
        &store,
        &plan,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
    )
    .unwrap();
    assert_eq!(results.len(), 2, "{results:?}");
    let targets = [
        directory.join("Reports"),
        directory.join("Reports/report.txt"),
    ];
    for (result, target) in results.iter().zip(&targets) {
        assert_eq!(
            result.state,
            aether_core::TaskState::Succeeded,
            "{result:?}"
        );
        let record = store
            .history_session(&result.operation_id)
            .unwrap()
            .unwrap();
        assert_eq!(record.source, "ai");
        assert_eq!(record.status, "success");
        let actual = record.effects[0].actual_destination.as_ref().unwrap();
        assert_eq!(
            actual.canonicalize().unwrap(),
            target.canonicalize().unwrap()
        );
    }
    assert_eq!(fs::read(&targets[1]).unwrap(), b"report");
    assert!(!source.exists());
}

#[test]
fn changed_approved_directory_stops_the_whole_plan_before_the_first_write() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("report.txt");
    let directory = root.path().join("archive");
    let previous = root.path().join("previous");
    fs::write(&source, b"report").unwrap();
    fs::create_dir(&directory).unwrap();
    let inputs = ApprovedInputs::capture(
        std::slice::from_ref(&source),
        std::slice::from_ref(&directory),
    )
    .unwrap();
    let plan = parse_plan(GROUP_FILES, &inputs).unwrap().confirm();
    fs::rename(&directory, &previous).unwrap();
    fs::create_dir(&directory).unwrap();
    let store = Store::open_memory().unwrap();
    let error = execute_recorded_plan(
        &store,
        &plan,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
    )
    .unwrap_err();
    assert_eq!(error.kind, AppErrorKind::SourceChanged);
    assert_eq!(fs::read(&source).unwrap(), b"report");
    assert_eq!(fs::read_dir(directory).unwrap().count(), 0);
    assert_eq!(fs::read_dir(previous).unwrap().count(), 0);
    assert_eq!(store.history_page(&Default::default()).unwrap().total, 0);
}

#[test]
fn model_cannot_name_an_unselected_source_or_escape_destination() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("picked.txt");
    std::fs::write(&source, b"picked").unwrap();
    let inputs = ApprovedInputs::capture(&[source], &[temp.path().to_owned()]).unwrap();
    let unselected = r#"{"schemaVersion":1,"summary":"rename","operations":[{"type":"rename","id":"a","source":"/etc/passwd","new_name":"renamed"}]}"#;
    assert_eq!(
        parse_plan(unselected, &inputs).unwrap_err().kind,
        AppErrorKind::InvalidPath
    );
    let escape = r#"{"schemaVersion":1,"summary":"rename","operations":[{"type":"rename","id":"a","source":"input:0","new_name":"../escape"}]}"#;
    assert!(parse_plan(escape, &inputs).is_err());
}

#[test]
fn strict_parser_rejects_markdown_unknown_fields_and_forward_results() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("picked.txt");
    std::fs::write(&source, b"picked").unwrap();
    let inputs = ApprovedInputs::capture(&[source], &[temp.path().to_owned()]).unwrap();
    for json in [
        r#"```json\n{"schemaVersion":1,"summary":"","operations":[]}\n```"#,
        r#"{"schemaVersion":1,"summary":"","operations":[],"execute":true}"#,
        r#"{"schemaVersion":1,"summary":"","operations":[{"type":"move","id":"a","source":"result:b","destination":"dir:0"}]}"#,
    ] {
        assert!(parse_plan(json, &inputs).is_err());
    }
}

#[test]
fn valid_plan_previews_full_paths_and_detects_source_replacement() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("picked.txt");
    std::fs::write(&source, b"picked").unwrap();
    let inputs =
        ApprovedInputs::capture(std::slice::from_ref(&source), &[temp.path().to_owned()]).unwrap();
    let plan=parse_plan(r#"{"schemaVersion":1,"summary":"Rename one file","operations":[{"type":"rename","id":"a","source":"input:0","new_name":"done.txt"}]}"#,&inputs).unwrap();
    assert!(plan.preview()[0].contains(source.to_str().unwrap()));
    assert!(plan.preview()[0].contains("done.txt"));
    std::fs::remove_file(&source).unwrap();
    std::fs::write(&source, b"replacement").unwrap();
    assert_eq!(
        inputs.validate_current().unwrap_err().kind,
        AppErrorKind::SourceChanged
    );
}
