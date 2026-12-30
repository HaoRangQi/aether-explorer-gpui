//! 在无应用依赖、无读文件授权的真实进程中验证 CLI 生成物。
use aether_core::{FileEntry, Location, OperationContext, Store, plugins::PluginSource};
use aether_plugin_protocol::package::PluginBundle;
use aether_plugin_runtime::{installation::PluginService, invocation::FileGrant};
use std::{fs, path::PathBuf, process::Command, sync::Arc};

#[test]
#[ignore = "requires AETHER_STARTER_PACKAGE generated with aether-plugin init"]
fn standalone_summary_prelinks_and_runs_without_read_permission() {
    let path = PathBuf::from(std::env::var_os("AETHER_STARTER_PACKAGE").unwrap());
    let bytes = fs::read(&path).unwrap();
    let bundle = PluginBundle::parse(&bytes).unwrap();
    let id = &bundle.manifest.id;
    assert!(bundle.manifest.capabilities.is_empty());
    let host = env!("CARGO_BIN_EXE_aether-plugin-host");
    assert!(
        Command::new(host)
            .arg("--check-package")
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("profile.db")).unwrap());
    let service = PluginService::new(store.clone(), dir.path().join("extensions"), host.into());
    let plan = service
        .review_install_enabled(&bytes, PluginSource::Local)
        .unwrap();
    assert!(store.load_code_plugins().unwrap().installed.is_empty());
    let registry = service.install_reviewed(&plan).unwrap();
    assert!(registry.installed[0].enabled && registry.installed[0].granted.is_empty());
    let file = dir.path().join("note");
    fs::write(&file, b"test").unwrap();
    let grant = FileGrant::from_entry(
        &FileEntry::from_path(&file).unwrap(),
        &Location::Local(dir.path().to_owned()),
    )
    .unwrap();
    let command = service
        .invocation(id, "summary", vec![grant], "starter".to_owned(), 1)
        .unwrap();
    assert!(!command.read_allowed);
    let table = service.run(command, &OperationContext::default()).unwrap();
    assert!(table.complete);
    assert_eq!(table.rows[0].cells, ["1", "4", "0"]);
    service.change(|r| r.set_enabled(id, false)).unwrap();
    assert!(
        service
            .invocation(id, "summary", vec![], "starter".to_owned(), 2)
            .is_err()
    );
}
