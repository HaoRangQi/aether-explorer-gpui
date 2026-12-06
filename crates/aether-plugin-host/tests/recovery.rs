use std::{path::PathBuf, sync::Arc};

use aether_core::{FileEntry, Location, OperationContext, Store, plugins::PluginSource};
use aether_plugin_protocol::package::PluginBundle;
use aether_plugin_runtime::{installation::PluginService, invocation::FileGrant};

fn run(handler: &str) {
    let package = std::env::var_os("AETHER_RECOVERY_PLUGIN_PACKAGE")
        .expect("set AETHER_RECOVERY_PLUGIN_PACKAGE to the public SDK recovery component");
    let bytes = std::fs::read(package).unwrap();
    let bundle = PluginBundle::parse(&bytes).unwrap();
    assert_eq!(bundle.manifest.id, "cleanroom.stream-recovery");
    assert!(bundle.manifest.capabilities.is_empty());
    let temp = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(temp.path().join("profile.sqlite3")).unwrap());
    let helper = std::env::var_os("AETHER_PLUGIN_HOST")
        .map(PathBuf::from)
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_aether-plugin-host").into());
    let service = PluginService::new(store, temp.path().join("plugins"), helper);
    service.install(&bytes, PluginSource::Local).unwrap();
    service
        .change(|registry| registry.set_enabled(&bundle.manifest.id, true))
        .unwrap();
    let path = temp.path().join("selected.txt");
    std::fs::write(&path, b"selection only; no read grant").unwrap();
    let entry = FileEntry::from_path(&path).unwrap();
    let file = FileGrant::from_entry(&entry, &Location::Local(temp.path().into())).unwrap();
    let invocation = service
        .invocation(
            &bundle.manifest.id,
            handler,
            vec![file],
            "recovery-pane".into(),
            1,
        )
        .unwrap();
    assert!(!invocation.read_allowed);
    let result = service
        .run(invocation, &OperationContext::default())
        .unwrap();
    assert!(result.complete);
    assert_eq!(result.rows.len(), 129);
    assert_eq!(result.rows[128].id, "row-128");
    assert_eq!(
        result.rows[128].cells,
        [format!("Recovered after {handler} rejection")]
    );
    service
        .change(|registry| registry.uninstall(&bundle.manifest.id))
        .unwrap();
    assert!(!service.component(&bundle.sha256).exists());
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"selection only; no read grant"
    );
}

#[test]
#[ignore = "requires AETHER_RECOVERY_PLUGIN_PACKAGE"]
fn rejected_row_count_can_be_rebatched() {
    run("rows");
}

#[test]
#[ignore = "requires AETHER_RECOVERY_PLUGIN_PACKAGE"]
fn rejected_cell_can_be_shortened() {
    run("cell");
}

#[test]
#[ignore = "requires AETHER_RECOVERY_PLUGIN_PACKAGE"]
fn rejected_frame_can_be_split() {
    run("frame");
}

#[test]
#[ignore = "requires AETHER_RECOVERY_PLUGIN_PACKAGE"]
fn rejected_progress_can_be_corrected() {
    run("progress");
}
