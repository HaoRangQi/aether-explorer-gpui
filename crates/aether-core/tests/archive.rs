mod support;
use aether_core::{archive::*, operations::*, *};
use std::{fs::File, io::Write, os::unix::fs::symlink, path::Path};
use support::*;
fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(File::create(path).unwrap());
    for (name, bytes) in entries {
        if name.ends_with('/') {
            zip.add_directory(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
        } else {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(bytes).unwrap();
        }
    }
    zip.finish().unwrap();
}

#[test]
fn extraction_keep_both_preserves_originals_and_undo_removes_only_new_outputs() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir_all(out.join("folder")).unwrap();
    std::fs::write(out.join("same.txt"), b"original").unwrap();
    std::fs::write(out.join("folder/old.txt"), b"old").unwrap();
    let archive = root.path().join("data.zip");
    make_zip(
        &archive,
        &[("same.txt", b"new"), ("folder/new.txt", b"nested")],
    );
    let store = Store::open_memory().unwrap();
    let trash = TestTrash::new();
    for suffix in [" copy", " copy 2"] {
        let plan = prepare_operation(
            FileOperation::Extract {
                archive: archive.clone(),
                output_dir: out.clone(),
            },
            ConflictStrategy::KeepBoth,
        )
        .unwrap()
        .confirm();
        let result = execute_recorded_operation(
            &store,
            &plan,
            &TestAtomic,
            &trash,
            &Default::default(),
            "manual",
            "Extract",
        )
        .unwrap();
        assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
        assert_eq!(
            std::fs::read(out.join(format!("same{suffix}.txt"))).unwrap(),
            b"new"
        );
        assert_eq!(
            std::fs::read(out.join(format!("folder{suffix}/new.txt"))).unwrap(),
            b"nested"
        );
    }
    let record = store.latest_undoable_history().unwrap().unwrap();
    let undone = history::undo_session(
        &store,
        &record.id,
        record.revision,
        &TestAtomic,
        &trash,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(undone.status, "undone", "{undone:?}");
    assert!(!out.join("same copy 2.txt").exists());
    assert!(!out.join("folder copy 2").exists());
    assert_eq!(std::fs::read(out.join("same.txt")).unwrap(), b"original");
    assert_eq!(std::fs::read(out.join("folder/old.txt")).unwrap(), b"old");
    assert_eq!(
        std::fs::read(out.join("folder copy/new.txt")).unwrap(),
        b"nested"
    );
}

#[test]
fn extraction_skip_and_replace_apply_to_whole_top_level_items() {
    for strategy in [ConflictStrategy::Skip, ConflictStrategy::Replace] {
        let root = tempfile::tempdir().unwrap();
        let out = root.path().join("out");
        std::fs::create_dir(&out).unwrap();
        std::fs::write(out.join("same.txt"), b"original").unwrap();
        let archive = root.path().join("data.zip");
        make_zip(&archive, &[("same.txt", b"new"), ("fresh.txt", b"fresh")]);
        let plan = prepare_operation(
            FileOperation::Extract {
                archive,
                output_dir: out.clone(),
            },
            strategy,
        )
        .unwrap()
        .confirm();
        let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
        assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
        assert_eq!(std::fs::read(out.join("fresh.txt")).unwrap(), b"fresh");
        assert_eq!(
            std::fs::read(out.join("same.txt")).unwrap(),
            if strategy == ConflictStrategy::Skip {
                b"original".as_slice()
            } else {
                b"new".as_slice()
            }
        );
        assert_eq!(
            result.effects[0].overwritten,
            strategy == ConflictStrategy::Replace
        );
    }
}

#[test]
fn extraction_replace_rejects_a_destination_changed_after_confirmation() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    std::fs::write(out.join("same.txt"), b"original").unwrap();
    let archive = root.path().join("data.zip");
    make_zip(&archive, &[("same.txt", b"new")]);
    let plan = prepare_operation(
        FileOperation::Extract {
            archive,
            output_dir: out.clone(),
        },
        ConflictStrategy::Replace,
    )
    .unwrap()
    .confirm();
    std::fs::rename(out.join("same.txt"), out.join("original.txt")).unwrap();
    std::fs::write(out.join("same.txt"), b"other writer").unwrap();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed);
    assert_eq!(
        result.effects[0].error.as_ref().unwrap().kind,
        AppErrorKind::SourceChanged
    );
    assert_eq!(
        std::fs::read(out.join("same.txt")).unwrap(),
        b"other writer"
    );
}
#[test]
fn parent_segment_never_overwrites_victim() {
    let root = tempfile::tempdir().unwrap();
    let archive = root.path().join("bad.zip");
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    std::fs::write(out.join("victim.txt"), b"original").unwrap();
    make_zip(
        &archive,
        &[("newdir/", b""), ("newdir/../victim.txt", b"attack")],
    );
    assert!(
        extract_zip(
            &archive,
            &out,
            ArchiveBudget::default(),
            &TestAtomic,
            &Default::default()
        )
        .is_err()
    );
    assert_eq!(std::fs::read(out.join("victim.txt")).unwrap(), b"original");
    assert!(!out.join("newdir").exists());
}
#[test]
fn existing_parent_symlink_cannot_escape() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    let outside = root.path().join("outside");
    std::fs::create_dir(&out).unwrap();
    std::fs::create_dir(&outside).unwrap();
    symlink(&outside, out.join("link")).unwrap();
    let archive = root.path().join("bad.zip");
    make_zip(&archive, &[("link/new.txt", b"attack")]);
    assert!(
        extract_zip(
            &archive,
            &out,
            ArchiveBudget::default(),
            &TestAtomic,
            &Default::default()
        )
        .is_err()
    );
    assert!(!outside.join("new.txt").exists());
}
#[test]
fn duplicates_existing_files_and_budget_overflow_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let archive = root.path().join("data.zip");
    make_zip(&archive, &[("same", b"123"), ("./same", b"123")]);
    assert!(
        extract_zip(
            &archive,
            &out,
            ArchiveBudget::default(),
            &TestAtomic,
            &Default::default()
        )
        .is_err()
    );
    make_zip(&archive, &[("same", b"123")]);
    assert!(
        extract_zip(
            &archive,
            &out,
            ArchiveBudget {
                entries: 1,
                total_bytes: 2,
                file_bytes: 3
            },
            &TestAtomic,
            &Default::default()
        )
        .is_err()
    );
    assert!(!out.join("same").exists());
    extract_zip(
        &archive,
        &out,
        ArchiveBudget {
            entries: 1,
            total_bytes: 3,
            file_bytes: 3,
        },
        &TestAtomic,
        &Default::default(),
    )
    .unwrap();
    assert!(
        extract_zip(
            &archive,
            &out,
            ArchiveBudget::default(),
            &TestAtomic,
            &Default::default()
        )
        .is_err()
    );
    assert_eq!(std::fs::read(out.join("same")).unwrap(), b"123");
}
#[test]
fn compression_and_extraction_roundtrip_and_abort_preserves_existing_zip() {
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("中文.txt"), b"fixture").unwrap();
    let archive = root.path().join("data.zip");
    let plan = prepare_operation(
        FileOperation::Compress {
            sources: vec![input],
            output: archive.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Succeeded);
    let before = std::fs::read(&archive).unwrap();
    assert!(
        prepare_operation(
            FileOperation::Compress {
                sources: vec![root.path().join("input")],
                output: archive.clone()
            },
            ConflictStrategy::Abort
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&archive).unwrap(), before);
    let out = root.path().join("out");
    std::fs::create_dir(&out).unwrap();
    extract_zip(
        &archive,
        &out,
        ArchiveBudget::default(),
        &TestAtomic,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(
        std::fs::read(out.join("input/中文.txt")).unwrap(),
        b"fixture"
    );
}

#[test]
fn archive_inside_source_does_not_include_itself_or_staging_file() {
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("file"), b"fixture").unwrap();
    let archive = input.join("data.zip");
    let plan = prepare_operation(
        FileOperation::Compress {
            sources: vec![input],
            output: archive.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Succeeded);
    let entries = list_zip(&archive, ArchiveBudget::default()).unwrap();
    assert_eq!(entries.len(), 2);
    assert!(
        entries
            .iter()
            .all(|e| !e.name.contains(".part") && !e.name.ends_with("data.zip"))
    );
}
