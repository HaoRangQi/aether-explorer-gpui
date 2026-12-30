mod support;
use aether_core::{folder_tools::*, history::undo_session, operations::*, *};
use std::{collections::BTreeSet, fs, path::PathBuf};
use support::{TestAtomic, TestTrash};

fn folders() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("source");
    let b = tmp.path().join("target");
    for p in [&a, &b] {
        fs::create_dir_all(p.join("nested")).unwrap();
    }
    (tmp, a, b)
}
fn selected(report: &Report, kind: Difference) -> BTreeSet<usize> {
    report
        .rows()
        .iter()
        .enumerate()
        .filter_map(|(i, r)| (r.kind == kind).then_some(i))
        .collect()
}

#[test]
fn incremental_plan_only_adds_reviewed_items_and_can_be_undone_across_folders() {
    let (tmp, a, b) = folders();
    let cancel = CancelToken::new();
    for p in [&a, &b] {
        fs::write(p.join("same"), b"equal").unwrap();
    }
    fs::write(a.join("changed"), b"new").unwrap();
    fs::write(b.join("changed"), b"old").unwrap();
    fs::write(b.join("untouched"), b"target").unwrap();
    fs::write(a.join("file"), b"file").unwrap();
    fs::write(a.join("nested/other"), b"nested").unwrap();
    fs::create_dir(a.join("新目录")).unwrap();
    fs::write(a.join("新目录/x"), b"tree").unwrap();
    let report = compare(&a, &b, false, &cancel).unwrap();
    assert_eq!(report.identical, 1);
    assert_eq!(selected(&report, Difference::Missing).len(), 3);
    assert_eq!(selected(&report, Difference::Changed).len(), 1);
    assert!(
        report
            .prepare(&selected(&report, Difference::TargetOnly), &cancel)
            .is_err()
    );
    let plan = report
        .prepare(&selected(&report, Difference::Missing), &cancel)
        .unwrap();
    assert_eq!(plan.conflict_strategy(), ConflictStrategy::Abort);
    assert!(!b.join("file").exists());
    let store = Store::open(&tmp.path().join("db")).unwrap();
    let trash = TestTrash::new();
    let result = execute_recorded_operation(
        &store,
        &plan.confirm(),
        &TestAtomic,
        &trash,
        &Default::default(),
        "manual",
        "Sync",
    )
    .unwrap();
    assert_eq!(result.state, TaskState::Succeeded);
    assert_eq!(fs::read(b.join("新目录/x")).unwrap(), b"tree");
    assert_eq!(fs::read(b.join("nested/other")).unwrap(), b"nested");
    assert_eq!(fs::read(b.join("changed")).unwrap(), b"old");
    assert_eq!(fs::read(b.join("untouched")).unwrap(), b"target");
    let id = &result.operation_id;
    let revision = store.history_session(id).unwrap().unwrap().revision;
    undo_session(
        &store,
        id,
        revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert!(
        !b.join("file").exists() && !b.join("nested/other").exists() && !b.join("新目录").exists()
    );
    let changed = report
        .prepare(&selected(&report, Difference::Changed), &cancel)
        .unwrap();
    assert_eq!(changed.conflict_strategy(), ConflictStrategy::Replace);
    assert_eq!(
        execute_operation(&changed.confirm(), &TestAtomic, &trash, &Default::default()).state,
        TaskState::Succeeded
    );
    assert_eq!(fs::read(b.join("changed")).unwrap(), b"new");
}

#[test]
fn compare_refuses_nested_roots_unsafe_subtrees_and_stale_previews() {
    let (_tmp, a, b) = folders();
    let cancel = CancelToken::new();
    assert!(compare(&a, &a, false, &cancel).is_err());
    assert!(compare(&a, &a.join("nested"), false, &cancel).is_err());
    fs::create_dir(a.join("hidden")).unwrap();
    fs::write(a.join("hidden/.private"), b"private").unwrap();
    fs::create_dir(a.join("tree")).unwrap();
    fs::write(a.join("tree/a"), b"yes").unwrap();
    fs::write(b.join("conflict"), b"original").unwrap();
    fs::write(a.join("conflict"), b"other").unwrap();
    let report = compare(&a, &b, false, &cancel).unwrap();
    assert_eq!(selected(&report, Difference::Blocked).len(), 1);
    let changed = selected(&report, Difference::Changed);
    fs::write(b.join("conflict"), b"third party").unwrap();
    assert!(report.prepare(&changed, &cancel).is_err());
    let only = selected(&report, Difference::Missing);
    let plan = report.prepare(&only, &cancel).unwrap();
    fs::write(a.join("tree/a"), b"not reviewed").unwrap();
    assert!(report.prepare(&only, &cancel).is_err());
    let result = execute_operation(
        &plan.confirm(),
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
    );
    assert_ne!(result.state, TaskState::Succeeded);
    assert!(!b.join("tree").exists());
    assert!(report.prepare(&BTreeSet::new(), &cancel).is_err());
    assert!(report.prepare(&[999].into(), &cancel).is_err());
}

#[test]
fn duplicates_compare_all_bytes_ignore_hard_links_and_check_the_retained_copy() {
    let (_tmp, a, b) = folders();
    let cancel = CancelToken::new();
    let mut content = vec![b'x'; 130_000];
    fs::write(a.join("original"), &content).unwrap();
    fs::hard_link(a.join("original"), a.join("original2")).unwrap();
    fs::write(b.join("nested/copy"), &content).unwrap();
    content[75000] = b'y';
    fs::write(a.join("different-middle"), content).unwrap();
    let report = duplicates(&[a.clone(), b.clone(), b.join("nested")], false, &cancel).unwrap();
    assert_eq!(report.rows().len(), 1);
    let plan = report.prepare(&[0].into(), &cancel).unwrap();
    let row = &report.rows()[0];
    assert_eq!(row.bytes, 130_000);
    fs::remove_file(row.counterpart().unwrap()).unwrap();
    assert!(report.prepare(&[0].into(), &cancel).is_err());
    let result = execute_operation(
        &plan.confirm(),
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
    );
    assert_ne!(result.state, TaskState::Succeeded);
    assert!(row.path.exists());
    fs::write(a.join("fresh"), b"fresh").unwrap();
    fs::write(b.join("fresh"), b"fresh").unwrap();
    let report = duplicates(&[a, b], false, &cancel).unwrap();
    let i = report.rows().iter().position(|r| r.bytes == 5).unwrap();
    let plan = report.prepare(&[i].into(), &cancel).unwrap();
    assert_eq!(
        execute_operation(
            &plan.confirm(),
            &TestAtomic,
            &TestTrash::new(),
            &Default::default()
        )
        .state,
        TaskState::Succeeded
    );
    assert!(report.rows()[i].counterpart().unwrap().exists());
    assert!(!report.rows()[i].path.exists());
}

#[test]
fn dense_collisions_keep_one_user_chosen_file_across_the_entire_group() {
    let (_tmp, a, b) = folders();
    let cancel = CancelToken::new();
    for i in 0..80u8 {
        let mut data = [42u8; 200];
        data[80] = 79 - i;
        fs::write(a.join(format!("{i:02}")), data).unwrap();
    }
    for file in ["keep", "other"] {
        fs::copy(a.join("30"), b.join(file)).unwrap();
    }
    let mut report = duplicates(&[a.clone(), b.clone()], false, &cancel).unwrap();
    assert_eq!(
        report.roots(),
        [fs::canonicalize(&a).unwrap(), fs::canonicalize(&b).unwrap()]
    );
    assert_eq!(report.rows().len(), 2);
    assert!(report.keep_duplicate(2).is_err());
    let keeper = report.rows()[0].path.clone();
    report.keep_duplicate(0).unwrap();
    assert!(
        report
            .rows()
            .iter()
            .all(|row| row.counterpart() == Some(keeper.as_path()) && row.path != keeper)
    );
    let plan = report.prepare(&[0, 1].into(), &cancel).unwrap();
    let result = execute_operation(
        &plan.confirm(),
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
    );
    assert_eq!(result.state, TaskState::Succeeded);
    assert!(keeper.exists() && !a.join("30").exists() && !b.join("other").exists());
    assert!(a.join("31").exists());
}

#[test]
fn recursive_search_respects_hidden_files_root_deduplication_links_and_cancel() {
    let (_tmp, a, b) = folders();
    let cancel = CancelToken::new();
    fs::write(a.join("nested/report.txt"), b"one").unwrap();
    fs::write(a.join(".hidden.txt"), b"hidden").unwrap();
    fs::write(b.join("outside.txt"), b"outside").unwrap();
    #[cfg(unix)]
    support::symlink(&b, a.join("shortcut")).unwrap();
    let paths = [a.clone(), a.join("nested")];
    let mut report = search(&paths, false, &cancel, |entry| {
        entry.display_name.ends_with("txt")
    })
    .unwrap();
    assert_eq!(report.rows().len(), 1);
    assert!(!report.rows()[0].selectable());
    assert!(report.keep_duplicate(0).is_err());
    assert_eq!(
        search(&paths, true, &cancel, |_| true)
            .unwrap()
            .rows()
            .len(),
        2
    );
    cancel.cancel();
    assert_eq!(
        search(&paths, true, &cancel, |_| true).unwrap_err().kind,
        AppErrorKind::Cancelled
    );
    assert_eq!(
        duplicates(&paths, true, &cancel).unwrap_err().kind,
        AppErrorKind::Cancelled
    );
    assert_eq!(
        compare(&a, &b, true, &cancel).unwrap_err().kind,
        AppErrorKind::Cancelled
    );
}
