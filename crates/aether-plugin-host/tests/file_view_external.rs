//! 使用真实命令包验证视图资产，与不含视图的旧版改名包分别验收。
use aether_core::{Store, plugins::PluginSource};
use aether_plugin_runtime::installation::PluginService;
use std::{fs, sync::Arc};

const ID: &str = "example.batch-rename";

#[test]
#[ignore = "requires AETHER_VIEW_PACKAGE built outside the workspace"]
fn verified_file_view_is_reloaded_without_invoking_the_guest_and_removed_on_revoke() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open_memory().unwrap());
    let root = dir.path().join("plugins");
    let service = PluginService::new(
        store.clone(),
        root.clone(),
        env!("CARGO_BIN_EXE_aether-plugin-host").into(),
    );
    let bytes = fs::read(std::env::var_os("AETHER_VIEW_PACKAGE").unwrap()).unwrap();
    let install = service
        .review_install_enabled(&bytes, PluginSource::Local)
        .unwrap();
    service.install_reviewed(&install).unwrap();
    let registry = store.load_code_plugins().unwrap();
    let hash = &registry.installed[0].package_hash;
    let fresh = || {
        PluginService::new(
            store.clone(),
            root.clone(),
            dir.path().join("absent-helper"),
        )
    };
    let reader = fresh();
    let (catalog, errors) = reader.browser_catalog(&registry);
    assert!(errors.is_empty());
    assert_eq!(catalog.views[hash].group("sorted-1.txt").1, "已整理");
    assert_eq!(catalog.views[hash].group("1.txt").1, "待整理");
    assert_eq!(catalog.commands, reader.command_catalog(&registry).0);
    let revoked = service.change(|r| r.grant(ID, vec![])).unwrap();
    assert!(reader.browser_catalog(&revoked).0.views.is_empty());
    fs::write(root.join(hash).join("plugin.wasm"), b"changed").unwrap();
    let (broken, errors) = fresh().browser_catalog(&registry);
    assert!(broken.commands.is_empty() && broken.views.is_empty());
    assert_eq!(errors.len(), 1);
}
