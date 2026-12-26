mod support;
use aether_core::{
    OperationContext, Store, TaskState,
    ai::{ApprovedInputs, Numbering, SortPreview, execute_recorded_plan, parse_plan},
};
use std::fs;
use support::{TestAtomic, TestTrash};

#[test]
fn numbered_preview_preserves_extensions_stable_numbers_and_manual_provenance() {
    let root = tempfile::tempdir().unwrap();
    let paths = ["a.JPG", "b.txt", "c"].map(|p| root.path().join(p));
    for p in &paths {
        fs::write(p, b"original").unwrap();
    }
    let rule = Numbering {
        prefix: "旅行_".into(),
        digits: 3,
    };
    let mut plan = rule.preview(&paths, "rename".into()).unwrap();
    assert_eq!(plan.numbering(), Some(&rule));
    assert!(plan.is_local() && plan.preview()[0].contains("旅行_001.JPG"));
    assert!(plan.edited(2, "../escape".into()).is_err());
    assert!(plan.edited(2, "旅行_001.JPG".into()).is_err());
    plan.select_all(false);
    plan.select_step(0, true);
    plan.select_step(2, true);
    let plan = plan.edited(0, "封面.JPG".into()).unwrap();
    assert!(paths.iter().all(|p| p.exists()));
    assert_eq!(plan.rows().len(), 3);
    assert_eq!(plan.included_operations().count(), 2);
    let store = Store::open_memory().unwrap();
    let progress = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = progress.clone();
    let context = OperationContext {
        progress: Some(std::sync::Arc::new(move |p| {
            captured
                .lock()
                .unwrap()
                .push((p.items_completed, p.items_total))
        })),
        ..Default::default()
    };
    let results = execute_recorded_plan(
        &store,
        &plan.confirm(),
        &TestAtomic,
        &TestTrash::new(),
        &context,
    )
    .unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(
        *progress.lock().unwrap(),
        [(0, Some(2)), (1, Some(2)), (2, Some(2))]
    );
    for r in results {
        assert_eq!(r.state, TaskState::Succeeded, "{r:?}");
        assert_eq!(
            store
                .history_session(&r.operation_id)
                .unwrap()
                .unwrap()
                .source,
            "manual"
        );
    }
    assert!(
        paths[1].exists()
            && root.path().join("封面.JPG").exists()
            && root.path().join("旅行_003").exists()
    );
}

#[test]
fn model_rule_is_bounded_locally_and_refuses_collisions_or_replaced_sources() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("old.txt");
    fs::write(&source, b"a").unwrap();
    let inputs = ApprovedInputs::capture(std::slice::from_ref(&source), &[]).unwrap();
    let proposal =
        r#"{"schemaVersion":1,"summary":"Number","numberedRename":{"prefix":"Trip-","digits":2}}"#;
    let plan = parse_plan(proposal, &inputs).unwrap();
    assert!(!plan.is_local() && plan.preview()[0].contains("Trip-01.txt"));
    assert!(parse_plan(&proposal.replace(":2}", ":9}"), &inputs).is_err());
    assert!(parse_plan(&proposal.replace("Trip-", "../"), &inputs).is_err());
    assert!(
        parse_plan(
            &proposal.replace("\"summary\"", "\"operations\":[],\"summary\""),
            &inputs
        )
        .is_err()
    );
    fs::write(root.path().join("Trip-01.txt"), b"existing").unwrap();
    assert!(parse_plan(proposal, &inputs).is_err());
    fs::rename(&source, root.path().join("away")).unwrap();
    fs::write(&source, b"replacement").unwrap();
    assert!(plan.edited(0, "new.txt".into()).is_err());
}

#[test]
fn classification_groups_and_reuses_folders_without_overwrites() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let files = [
        ("a.jpg", "Images"),
        ("b.jpg", "Images"),
        ("c.md", "Notes"),
        ("d.md", "Notes"),
    ]
    .map(|(name, kind)| {
        let path = root.join(name);
        fs::write(&path, name).unwrap();
        (path, kind.into())
    });
    fs::create_dir(root.join("Notes")).unwrap();
    fs::write(root.join("Notes/c.md"), b"original").unwrap();
    let SortPreview { mut plan, skipped } =
        SortPreview::by_kind(root, &files, "Sort".into()).unwrap();
    assert_eq!(skipped, [root.join("c.md")]);
    assert_eq!(plan.rows().len(), 4);
    assert!(plan.regrouped(0, 3).is_err());
    assert!(plan.regrouped(1, 2).is_err());
    let changed = plan.regrouped(2, 3).unwrap();
    assert!(changed.preview()[3].contains("Notes/b.jpg"));
    let merged = changed.regrouped(1, 3).unwrap();
    assert_eq!(merged.preview().len(), 3);
    assert!(merged.preview().iter().all(|v| v.contains("Notes/")));
    plan.select_step(0, false);
    assert_eq!(plan.regrouped(3, 1).unwrap().preview().len(), 2);
    assert_eq!(plan.included_operations().count(), 1);
    plan.select_step(2, true);
    assert_eq!(plan.included_operations().count(), 3);
    plan.select_step(2, false);
    assert_eq!(plan.included_operations().count(), 1);
    plan.select_step(1, true);
    let plan = plan.edited(0, "Photos".into()).unwrap();
    assert!(plan.preview()[1].contains("Photos/a.jpg"));
    assert!(!root.join("Photos").exists());
    let results = execute_recorded_plan(
        &Store::open_memory().unwrap(),
        &plan.confirm(),
        &TestAtomic,
        &TestTrash::new(),
        &OperationContext::default(),
    )
    .unwrap();
    assert!(
        results.iter().all(|r| r.state == TaskState::Succeeded),
        "{results:?}"
    );
    assert!(root.join("Photos/a.jpg").exists() && root.join("b.jpg").exists());
    assert!(root.join("Notes/d.md").exists() && root.join("c.md").exists());
    assert_eq!(fs::read(root.join("Notes/c.md")).unwrap(), b"original");
}

#[test]
fn classification_counts_new_folders_against_the_step_limit() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let files = (0..500)
        .map(|i| {
            let path = root.join(format!("{i}.jpg"));
            fs::write(&path, []).unwrap();
            (path, "Images".to_owned())
        })
        .collect::<Vec<_>>();
    let error = SortPreview::by_kind(root, &files, "Sort".into()).unwrap_err();
    assert_eq!(error.code, "organize.too_many_steps");
    assert!(!root.join("Images").exists());
    let preview = SortPreview::by_kind(root, &files[..499], "Sort".into()).unwrap();
    assert_eq!(preview.plan.rows().len(), 500);
}

#[test]
fn selection_follows_nested_results_and_risks() {
    let root = tempfile::tempdir().unwrap();
    let f = root.path().join("f");
    fs::write(&f, []).unwrap();
    let inputs = ApprovedInputs::capture(&[f], &[root.path().to_owned()]).unwrap();
    let mut plan=parse_plan(r#"{"schemaVersion":1,"summary":"Review","operations":[
        {"type":"create_directory","id":"a","parent":"dir:0","name":"folder"},
        {"type":"rename","id":"b","source":"input:0","new_name":"new"},
        {"type":"move","id":"c","destination":"result:a","source":"result:b"},
        {"type":"compress","id":"d","sources":["result:c"],"destination":"dir:0","name":"share.zip"},
        {"type":"trash","id":"e","source":"result:d"}]}"#,&inputs).unwrap();
    plan.select_step(1, false);
    assert_eq!(plan.preview().len(), 1);
    assert!(plan.risks().is_empty());
    plan.select_step(4, true);
    assert_eq!(plan.preview().len(), 5);
    assert_eq!(plan.risks().len(), 1);
    assert!(plan.edited(2, "invalid".into()).is_err());
}

#[cfg(unix)]
#[test]
fn classification_rejects_escaping_labels_and_symlink_targets() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), root.join("Photos")).unwrap();
    let p = root.join("a.jpg");
    fs::write(&p, []).unwrap();
    for label in ["../outside", "Photos"] {
        assert!(SortPreview::by_kind(root, &[(p.clone(), label.into())], "sort".into()).is_err());
    }
}
