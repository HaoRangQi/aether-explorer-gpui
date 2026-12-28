//! 与真实组件交互，验证命令和预览输出，且快照与后续磁盘内容彼此隔离。
use aether_core::{
    CancelToken, DirectoryIssue, FileEntry, Location, Store, plugins::PluginSource,
    transfer::TransferManager,
};
use aether_plugin_protocol::{ContributionKind, ContributionRef};
use aether_plugin_runtime::{
    installation::PluginService,
    invocation::{CommandOutput, FileGrant},
};
use std::{
    fs,
    io::{Cursor, Write},
    sync::Arc,
};

const ID: &str = "example.archive-preview";

fn zip_bytes(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for &(name, bytes) in files {
        writer
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(bytes).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
#[ignore = "requires AETHER_DIRECTORY_PACKAGE built with the public ZIP example"]
fn actual_command_and_preview_share_the_declared_directory_not_a_local_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let service = PluginService::new(
        Arc::new(Store::open_memory().unwrap()),
        root.join("plugins"),
        env!("CARGO_BIN_EXE_aether-plugin-host").into(),
    );
    let package = fs::read(std::env::var_os("AETHER_DIRECTORY_PACKAGE").unwrap()).unwrap();
    let install = service
        .review_install_enabled(&package, PluginSource::Local)
        .unwrap();
    service.install_reviewed(&install).unwrap();
    let path = root.join("项目.zip");
    let request = |kind, id: &str| {
        let selected = FileGrant::from_entry(
            &FileEntry::from_path(&path).unwrap(),
            &Location::Local(root.into()),
        )
        .unwrap();
        service
            .invocation_contribution(
                &ContributionRef {
                    kind,
                    plugin_id: ID.into(),
                    contribution_id: id.into(),
                },
                vec![selected],
                "pane".into(),
                1,
            )
            .unwrap()
    };
    fs::write(
        &path,
        zip_bytes(&[("合同/月报.csv", b"one"), ("合同/清单.txt", b"two")]),
    )
    .unwrap();
    let cmd = || request(ContributionKind::Command, "list-archive");
    let (output, listing) = service.run_for_browser(cmd(), &Default::default()).unwrap();
    let CommandOutput::Table(table) = output else {
        panic!("expected ZIP table")
    };
    let tasks = TransferManager::new();
    tasks.register_plugin("zip", "Preview", ID, vec![path.clone()], CancelToken::new());
    tasks.start("zip").unwrap();
    tasks.finish_plugin_table("zip", table, listing).unwrap();
    let result = tasks.task("zip").unwrap();
    assert_eq!(result.plugin_result.unwrap().table.unwrap().rows.len(), 2);
    let snapshot = result.directory.unwrap().unwrap();
    assert_eq!(snapshot.name(), "项目.zip");
    assert_eq!(snapshot.children().next().unwrap().size(), 6);
    assert_eq!(snapshot.for_row(1).unwrap().name(), "清单.txt");
    assert!(!root.join("合同").exists());
    let preview = request(ContributionKind::Preview, "zip-table");
    let (_, other) = service
        .run_for_browser(preview, &Default::default())
        .unwrap();
    assert_ne!(other.unwrap().unwrap(), snapshot);
    fs::write(&path, zip_bytes(&[("../escape", b"four")])).unwrap();
    let (output, fallback) = service.run_for_browser(cmd(), &Default::default()).unwrap();
    assert_eq!(fallback, Some(Err(DirectoryIssue::InvalidRow(1))));
    assert!(matches!(output, CommandOutput::Table(t) if t.rows[0].cells[0] == "../escape"));
    let queued = cmd();
    service.change(|r| r.set_enabled(ID, false)).unwrap();
    assert!(
        service
            .run_for_browser(queued, &Default::default())
            .is_err()
    );
    fs::remove_file(path).unwrap();
    assert_eq!(
        snapshot.for_row(0).unwrap().relative_path(),
        "合同/月报.csv"
    );
}
