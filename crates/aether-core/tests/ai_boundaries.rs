use aether_core::{
    AppErrorKind,
    ai::{ApprovedInputs, parse_plan},
};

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
