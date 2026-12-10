#[path = "archive/encoder.rs"]
mod encoder;
mod support;
use aether_core::{archive::*, operations::*, *};
use encoder::{Behavior, TestEncoder};
use std::{fs::File, io::Write, path::Path};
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
fn legacy_compression_requires_an_explicit_provider_without_creating_output() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    let output = root.path().join("out.zip");
    std::fs::write(&source, b"approved").unwrap();
    let plan = prepare_operation(
        FileOperation::Compress {
            sources: vec![source],
            output: output.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation(&plan, &TestAtomic, &TestTrash::new(), &Default::default());
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    assert_eq!(
        result.effects[0].error.as_ref().unwrap().code,
        "archive.provider_required"
    );
    assert!(!output.exists());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
#[allow(deprecated)]
fn legacy_zip_writer_cannot_bypass_the_selected_provider() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    std::fs::write(&source, b"approved").unwrap();
    let mut output = std::io::Cursor::new(Vec::new());
    let error = write_zip(&mut output, &[source], &[], &Default::default()).unwrap_err();
    assert_eq!(error.code, "archive.provider_required");
    assert!(output.into_inner().is_empty());
}

#[test]
fn compression_rejects_empty_source_selection() {
    let root = tempfile::tempdir().unwrap();
    assert!(
        prepare_operation(
            FileOperation::Compress {
                sources: Vec::new(),
                output: root.path().join("empty.zip"),
            },
            ConflictStrategy::Abort,
        )
        .is_err()
    );
}

fn compressed_fixture(behavior: Behavior) -> (tempfile::TempDir, OperationResult) {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    std::fs::write(&source, b"approved payload").unwrap();
    let confirmed = prepare_operation(
        FileOperation::Compress {
            sources: vec![source],
            output: root.path().join("out.zip"),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation_with_archive(
        &confirmed,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        &TestEncoder::new(behavior),
    );
    (root, result)
}

#[test]
fn provider_archive_commits_only_a_complete_lossless_zip() {
    let (root, result) = compressed_fixture(Behavior::Valid);
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 2);
    let mut zip = zip::ZipArchive::new(File::open(root.path().join("out.zip")).unwrap()).unwrap();
    let mut contents = Vec::new();
    std::io::Read::read_to_end(&mut zip.by_name("input").unwrap(), &mut contents).unwrap();
    assert_eq!(contents, b"approved payload");
}

#[cfg(unix)]
#[test]
fn provider_archive_preserves_file_and_directory_permission_bits() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    std::fs::create_dir(&source).unwrap();
    let file = source.join("readonly");
    std::fs::write(&file, b"approved").unwrap();
    std::fs::set_permissions(&source, std::fs::Permissions::from_mode(0o750)).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o440)).unwrap();
    let output = root.path().join("out.zip");
    let confirmed = prepare_operation(
        FileOperation::Compress {
            sources: vec![source],
            output: output.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation_with_archive(
        &confirmed,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        &TestEncoder::default(),
    );
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    let mut zip = zip::ZipArchive::new(File::open(output).unwrap()).unwrap();
    assert_eq!(
        zip.by_name("input/").unwrap().unix_mode().unwrap() & 0o777,
        0o750
    );
    assert_eq!(
        zip.by_name("input/readonly").unwrap().unix_mode().unwrap() & 0o777,
        0o440
    );
    assert_eq!(
        std::fs::metadata(file).unwrap().permissions().mode() & 0o777,
        0o440
    );
}

#[test]
fn deflate_member_tail_is_rejected_even_when_plaintext_and_zip_sizes_match() {
    let (root, result) = compressed_fixture(Behavior::DeflateMemberTail);
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    assert_eq!(
        result.effects[0].error.as_ref().unwrap().code,
        "archive.invalid"
    );
    assert!(
        result.effects[0]
            .error
            .as_ref()
            .unwrap()
            .detail
            .contains("unconsumed compressed bytes")
    );
    assert!(!root.path().join("out.zip").exists());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    assert_eq!(
        std::fs::read(root.path().join("input")).unwrap(),
        b"approved payload"
    );
}

#[test]
fn invalid_stream_or_output_never_commits_and_cleans_its_private_stage() {
    for behavior in [
        Behavior::WrongReadToken,
        Behavior::WrongReadOffset,
        Behavior::UnreadFinish,
        Behavior::NextBeforeFinish,
        Behavior::ReplayFinish,
        Behavior::MissingFinish,
        Behavior::MissingEnumerationEnd,
        Behavior::Omit,
        Behavior::Extra,
        Behavior::AlterContents,
        Behavior::WrongOutputToken,
        Behavior::WrongOutputOffset,
        Behavior::FailAfterWrite,
        Behavior::TrailingBytes,
        Behavior::PrefixBytes,
        Behavior::Duplicate,
        Behavior::UnsafeName,
        Behavior::SwallowReadError,
        Behavior::ZeroRead,
        Behavior::OversizedRead,
        Behavior::ZeroWrite,
        Behavior::OversizedWrite,
        Behavior::ChangeSize,
        Behavior::InvalidZip,
    ] {
        let (root, result) = compressed_fixture(behavior);
        assert_eq!(result.state, TaskState::Failed, "{behavior:?}: {result:?}");
        assert!(!root.path().join("out.zip").exists(), "{result:?}");
        assert_eq!(
            std::fs::read_dir(root.path()).unwrap().count(),
            1,
            "{result:?}"
        );
        assert_eq!(
            std::fs::read(root.path().join("input")).unwrap(),
            b"approved payload"
        );
    }
}

#[test]
fn provider_keeps_empty_files_directories_unicode_and_safe_symlink_text() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("目录");
    std::fs::create_dir_all(source.join("空目录")).unwrap();
    std::fs::write(source.join("空文件"), b"").unwrap();
    std::fs::write(source.join("中文.txt"), b"unicode").unwrap();
    std::fs::write(source.join(".aether-legitimate"), b"keep").unwrap();
    symlink("中文.txt", source.join("链接")).unwrap();
    let output = source.join("ARCHIVE.ZIP");
    let confirmed = prepare_operation(
        FileOperation::Compress {
            sources: vec![source],
            output: output.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation_with_archive(
        &confirmed,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        &TestEncoder::default(),
    );
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    let mut zip = zip::ZipArchive::new(File::open(output).unwrap()).unwrap();
    assert_eq!(zip.len(), 6);
    assert!(zip.by_name("目录/空目录/").unwrap().is_dir());
    assert_eq!(zip.by_name("目录/空文件").unwrap().size(), 0);
    assert!(zip.by_name("目录/.aether-legitimate").is_ok());
    let mut link = zip.by_name("目录/链接").unwrap();
    assert!(link.is_symlink());
    let mut target = String::new();
    std::io::Read::read_to_string(&mut link, &mut target).unwrap();
    assert_eq!(target, "中文.txt");
}

#[test]
fn altered_link_and_directory_reads_are_rejected() {
    for behavior in [Behavior::AlterLink, Behavior::ReadDirectory] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("directory");
        std::fs::create_dir(&source).unwrap();
        symlink("unfollowed-target", source.join("link")).unwrap();
        let output = root.path().join("out.zip");
        let plan = prepare_operation(
            FileOperation::Compress {
                sources: vec![source],
                output: output.clone(),
            },
            ConflictStrategy::Abort,
        )
        .unwrap()
        .confirm();
        let result = execute_operation_with_archive(
            &plan,
            &TestAtomic,
            &TestTrash::new(),
            &Default::default(),
            &TestEncoder::new(behavior),
        );
        assert_eq!(result.state, TaskState::Failed, "{result:?}");
        assert!(!output.exists());
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }
}

#[test]
fn execution_budget_is_enforced_before_commit() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    std::fs::write(&source, b"approved").unwrap();
    let plan = prepare_operation(
        FileOperation::Compress {
            sources: vec![source],
            output: root.path().join("out.zip"),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    for budget in [
        ArchiveExecutionBudget {
            entries: 0,
            ..Default::default()
        },
        ArchiveExecutionBudget {
            name_bytes: 1,
            ..Default::default()
        },
        ArchiveExecutionBudget {
            file_bytes: 1,
            ..Default::default()
        },
        ArchiveExecutionBudget {
            input_bytes: 1,
            ..Default::default()
        },
        ArchiveExecutionBudget {
            output_bytes: 1,
            ..Default::default()
        },
    ] {
        let result = execute_operation_with_archive_budget(
            &plan,
            &TestAtomic,
            &TestTrash::new(),
            &Default::default(),
            &TestEncoder::default(),
            budget,
        );
        assert_eq!(result.state, TaskState::Failed, "{result:?}");
        assert_eq!(
            result.effects[0].error.as_ref().unwrap().kind,
            AppErrorKind::ResourceLimit,
            "{result:?}"
        );
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }
}

#[test]
fn cancellation_at_commit_barrier_cleans_stage_and_preserves_destination() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    let output = root.path().join("out.zip");
    std::fs::write(&source, b"approved").unwrap();
    std::fs::write(&output, b"original").unwrap();
    let plan = prepare_operation(
        FileOperation::Compress {
            sources: vec![source],
            output: output.clone(),
        },
        ConflictStrategy::Replace,
    )
    .unwrap()
    .confirm();
    let context = OperationContext::default();
    let cancel = context.cancel.clone();
    let encoder = TestEncoder {
        before_commit: Some(Box::new(move || cancel.cancel())),
        ..Default::default()
    };
    let result =
        execute_operation_with_archive(&plan, &TestAtomic, &TestTrash::new(), &context, &encoder);
    assert_eq!(result.state, TaskState::Cancelled, "{result:?}");
    assert_eq!(std::fs::read(output).unwrap(), b"original");
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 2);
}

#[test]
fn output_and_stage_exclusions_do_not_consume_the_entry_budget() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(source.join("file"), b"approved").unwrap();
    let output = source.join("out.zip");
    std::fs::write(&output, b"previous ZIP").unwrap();
    let confirmed = prepare_operation(
        FileOperation::Compress {
            sources: vec![source],
            output: output.clone(),
        },
        ConflictStrategy::Replace,
    )
    .unwrap()
    .confirm();
    let budget = ArchiveExecutionBudget {
        entries: 2,
        ..Default::default()
    };
    let result = execute_operation_with_archive_budget(
        &confirmed,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        &TestEncoder::default(),
        budget,
    );
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    assert_eq!(list_zip(&output, Default::default()).unwrap().len(), 2);
}

#[test]
fn depth_limit_duplicate_names_and_non_utf8_names_fail_without_outputs() {
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("input");
    std::fs::create_dir_all(directory.join("child")).unwrap();
    let output = root.path().join("out.zip");
    let plan = prepare_operation(
        FileOperation::Compress {
            sources: vec![directory],
            output: output.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation_with_archive_budget(
        &plan,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        &TestEncoder::default(),
        ArchiveExecutionBudget {
            depth: 1,
            ..Default::default()
        },
    );
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    assert_eq!(
        result.effects[0].error.as_ref().unwrap().kind,
        AppErrorKind::ResourceLimit
    );
    let mut sources = Vec::new();
    for parent in ["a", "b"] {
        std::fs::create_dir(root.path().join(parent)).unwrap();
        let path = root.path().join(parent).join("same");
        std::fs::write(&path, b"payload").unwrap();
        sources.push(path);
    }
    let plan = prepare_operation(
        FileOperation::Compress {
            sources,
            output: output.clone(),
        },
        ConflictStrategy::Abort,
    )
    .unwrap()
    .confirm();
    let result = execute_operation_with_archive(
        &plan,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        &TestEncoder::default(),
    );
    assert_eq!(result.state, TaskState::Failed, "{result:?}");
    let non_utf8 = root.path().join(non_unicode_name("invalid-", 0xff));
    match std::fs::write(&non_utf8, b"payload") {
        Ok(()) => {
            let plan = prepare_operation(
                FileOperation::Compress {
                    sources: vec![non_utf8],
                    output: output.clone(),
                },
                ConflictStrategy::Abort,
            )
            .unwrap()
            .confirm();
            let result = execute_operation_with_archive(
                &plan,
                &TestAtomic,
                &TestTrash::new(),
                &Default::default(),
                &TestEncoder::default(),
            );
            assert_eq!(result.state, TaskState::Failed, "{result:?}");
            assert_eq!(
                result.effects[0].error.as_ref().unwrap().kind,
                AppErrorKind::Unsupported
            );
        }
        // APFS 在创建之前便拒绝非法 UTF-8；合法 Unicode 由真实归档测试覆盖。
        #[cfg(unix)]
        Err(error) if error.raw_os_error() == Some(libc::EILSEQ) => {}
        Err(error) => panic!("{error}"),
    }
    assert!(!output.exists());
    assert!(std::fs::read_dir(root.path()).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".aether-")
    }));
}

#[test]
fn source_change_before_finish_and_provider_revocation_before_commit_are_rejected() {
    use aether_plugin_protocol::ipc::ArchiveEntryKind;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    for revoke in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("input");
        let output = root.path().join("out.zip");
        std::fs::write(&source, b"approved").unwrap();
        let confirmed = prepare_operation(
            FileOperation::Compress {
                sources: vec![source.clone()],
                output: output.clone(),
            },
            ConflictStrategy::Abort,
        )
        .unwrap()
        .confirm();
        let revoked = Arc::new(AtomicBool::new(false));
        let encoder = if revoke {
            let flag = revoked.clone();
            TestEncoder {
                revoked,
                before_commit: Some(Box::new(move || flag.store(true, Ordering::SeqCst))),
                ..Default::default()
            }
        } else {
            TestEncoder {
                before_finish: Some(Box::new(move |entry| {
                    if entry.kind == ArchiveEntryKind::File {
                        std::fs::write(&source, b"changed!").unwrap();
                    }
                })),
                ..Default::default()
            }
        };
        let result = execute_operation_with_archive(
            &confirmed,
            &TestAtomic,
            &TestTrash::new(),
            &Default::default(),
            &encoder,
        );
        assert_eq!(result.state, TaskState::Failed, "{result:?}");
        assert_eq!(
            result.effects[0].error.as_ref().unwrap().kind,
            if revoke {
                AppErrorKind::PermissionDenied
            } else {
                AppErrorKind::SourceChanged
            }
        );
        assert!(!output.exists());
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }
}

#[test]
fn provider_lifetime_ends_after_commit_or_failure_cleanup() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    for behavior in [
        Behavior::Valid,
        Behavior::FailAfterWrite,
        Behavior::AlterContents,
    ] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("input");
        let output = root.path().join("out.zip");
        std::fs::write(&source, b"approved").unwrap();
        let confirmed = prepare_operation(
            FileOperation::Compress {
                sources: vec![source],
                output: output.clone(),
            },
            ConflictStrategy::Abort,
        )
        .unwrap()
        .confirm();
        let finished = Arc::new(AtomicUsize::new(0));
        let flag = finished.clone();
        let root_path = root.path().to_owned();
        let success = matches!(behavior, Behavior::Valid);
        let encoder = TestEncoder {
            behavior,
            after_execution: Some(Box::new(move || {
                assert_eq!(output.exists(), success);
                assert_eq!(
                    std::fs::read_dir(&root_path).unwrap().count(),
                    if success { 2 } else { 1 }
                );
                flag.fetch_add(1, Ordering::SeqCst);
            })),
            ..Default::default()
        };
        let result = execute_operation_with_archive(
            &confirmed,
            &TestAtomic,
            &TestTrash::new(),
            &Default::default(),
            &encoder,
        );
        assert_eq!(
            result.state,
            if success {
                TaskState::Succeeded
            } else {
                TaskState::Failed
            },
            "{result:?}"
        );
        assert_eq!(finished.load(Ordering::SeqCst), 1);
    }
}

#[test]
fn sequential_zip_stream_and_zip64_data_descriptors_are_accepted() {
    use aether_plugin_protocol::ipc::ArchiveEntryKind;
    struct StreamingEncoder {
        zip64: bool,
    }
    impl ArchiveEncoder for StreamingEncoder {
        fn encode(&self, io: &mut dyn ArchiveIo, _: &OperationContext) -> Result<()> {
            let mut zip = zip::ZipWriter::new_stream(Vec::new());
            while let Some(entry) = io.next_entry()? {
                let options = zip::write::SimpleFileOptions::default()
                    .unix_permissions(entry.mode)
                    .large_file(self.zip64);
                match entry.kind {
                    ArchiveEntryKind::Directory => zip
                        .add_directory(format!("{}/", entry.name), options)
                        .unwrap(),
                    ArchiveEntryKind::Symlink => zip
                        .add_symlink(&entry.name, entry.link_target.as_deref().unwrap(), options)
                        .unwrap(),
                    ArchiveEntryKind::File => {
                        zip.start_file(&entry.name, options).unwrap();
                        let mut offset = 0;
                        loop {
                            let chunk = io.read_entry(&entry.token, offset, 65_536)?;
                            zip.write_all(&chunk.bytes).unwrap();
                            offset += chunk.bytes.len() as u64;
                            if chunk.end_of_file {
                                break;
                            }
                        }
                    }
                }
                io.finish_entry(&entry.token)?;
            }
            let bytes = zip.finish().unwrap().into_inner();
            let token = io.output_token().to_owned();
            let mut offset = 0;
            for chunk in bytes.chunks(65_536) {
                offset = io.append_output(&token, offset, chunk)?;
            }
            Ok(())
        }
        fn check_authorization(&self) -> Result<()> {
            Ok(())
        }
        fn commit_authorized(&self, commit: &mut dyn FnMut() -> Result<()>) -> Result<()> {
            commit()
        }
    }
    for zip64 in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let input = root.path().join("input");
        std::fs::create_dir_all(input.join("empty-directory")).unwrap();
        std::fs::write(input.join("empty"), b"").unwrap();
        std::fs::write(input.join("payload"), vec![42; 131_073]).unwrap();
        symlink("payload", input.join("link")).unwrap();
        let output = root.path().join("out.zip");
        let confirmed = prepare_operation(
            FileOperation::Compress {
                sources: vec![input],
                output: output.clone(),
            },
            ConflictStrategy::Abort,
        )
        .unwrap()
        .confirm();
        let result = execute_operation_with_archive(
            &confirmed,
            &TestAtomic,
            &TestTrash::new(),
            &Default::default(),
            &StreamingEncoder { zip64 },
        );
        assert_eq!(
            result.state,
            TaskState::Succeeded,
            "zip64={zip64}: {result:?}"
        );
        assert_eq!(
            zip::ZipArchive::new(File::open(output).unwrap())
                .unwrap()
                .len(),
            5
        );
    }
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
    let result = execute_operation_with_archive(
        &plan,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        &TestEncoder::default(),
    );
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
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
    let result = execute_operation_with_archive(
        &plan,
        &TestAtomic,
        &TestTrash::new(),
        &Default::default(),
        &TestEncoder::default(),
    );
    assert_eq!(result.state, TaskState::Succeeded, "{result:?}");
    let entries = list_zip(&archive, ArchiveBudget::default()).unwrap();
    assert_eq!(entries.len(), 2);
    assert!(
        entries
            .iter()
            .all(|e| !e.name.contains(".part") && !e.name.ends_with("data.zip"))
    );
}
