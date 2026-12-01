use aether_core::{operations::*, *};

#[test]
fn transfer_uses_the_frozen_selection_and_rejects_a_replaced_source() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source.txt");
    let target = root.path().join("target");
    std::fs::write(&source, b"selected").unwrap();
    std::fs::create_dir(&target).unwrap();
    let selected = vec![(source.clone(), ObjectIdentity::read(&source).unwrap())];
    assert!(prepare_transfer(&selected, target.clone(), false, ConflictStrategy::Abort).is_ok());
    std::fs::rename(&source, root.path().join("original.txt")).unwrap();
    std::fs::write(&source, b"replacement").unwrap();
    let error = prepare_transfer(&selected, target, false, ConflictStrategy::Abort).unwrap_err();
    assert_eq!(error.kind, AppErrorKind::SourceChanged);
}

#[test]
fn duplicate_names_inside_a_batch_require_a_conflict_choice_before_execution() {
    let root = tempfile::tempdir().unwrap();
    let mut selected = Vec::new();
    for folder in ["one", "two"] {
        let directory = root.path().join(folder);
        std::fs::create_dir(&directory).unwrap();
        let source = directory.join("same.pdf");
        std::fs::write(&source, folder).unwrap();
        selected.push((source.clone(), ObjectIdentity::read(&source).unwrap()));
    }
    let target = root.path().join("target");
    std::fs::create_dir(&target).unwrap();
    assert_eq!(
        prepare_transfer(&selected, target.clone(), false, ConflictStrategy::Abort)
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    assert!(prepare_transfer(&selected, target, false, ConflictStrategy::KeepBoth).is_ok());
}

#[test]
fn plan_can_be_bound_to_the_directory_the_user_chose() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let target = root.path().join("target");
    std::fs::write(&source, b"selected").unwrap();
    std::fs::create_dir(&target).unwrap();
    let expected = ObjectIdentity::read(&target).unwrap();
    std::fs::rename(&target, root.path().join("original-target")).unwrap();
    std::fs::create_dir(&target).unwrap();
    let sources = vec![(source.clone(), ObjectIdentity::read(&source).unwrap())];
    let plan = prepare_transfer(&sources, target.clone(), false, ConflictStrategy::Abort).unwrap();
    assert_eq!(
        plan.verify_target_directory(&target, &expected)
            .unwrap_err()
            .kind,
        AppErrorKind::SourceChanged
    );
}
