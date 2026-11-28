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
