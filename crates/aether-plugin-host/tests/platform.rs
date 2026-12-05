use aether_core::{FileEntry, Location, OperationContext, Store, plugins::PluginSource};
use aether_plugin_protocol::{Capability, package::PluginBundle};
use aether_plugin_runtime::{installation::PluginService, invocation::FileGrant};
use std::{
    io::{Cursor, Write},
    path::Path,
    sync::Arc,
};

fn pack(manifest: &aether_plugin_protocol::PluginManifest, component: &[u8]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(
        "aether-plugin.json",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    zip.write_all(&serde_json::to_vec(manifest).unwrap())
        .unwrap();
    zip.start_file("plugin.wasm", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(component).unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn real_package_permissions_run_update_rollback_and_tamper_rejection() {
    let temp = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(temp.path().join("profile.sqlite3")).unwrap());
    let service = PluginService::new(
        store.clone(),
        temp.path().join("plugins"),
        env!("CARGO_BIN_EXE_aether-plugin-host").into(),
    );
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/code/checksum.aether-plugin"),
    )
    .expect("run scripts/build-plugins.py first");
    let bundle = PluginBundle::parse(&bytes).unwrap();
    let id = bundle.manifest.id.clone();
    service.install(&bytes, PluginSource::Local).unwrap();
    assert!(!store.load_code_plugins().unwrap().installed[0].enabled);
    assert!(
        service
            .change(|registry| registry.set_enabled(&id, true))
            .is_err()
    );
    service
        .change(|registry| {
            registry.grant(&id, vec![Capability::SelectedFilesRead])?;
            registry.set_enabled(&id, true)
        })
        .unwrap();
    let path = temp.path().join("测试.txt");
    std::fs::write(&path, b"abc").unwrap();
    let run = || {
        let entry = FileEntry::from_path(&path).unwrap();
        let file = FileGrant::from_entry(&entry, &Location::Local(temp.path().into())).unwrap();
        let invocation = service
            .invocation(&id, "calculate", vec![file], "pane-1".into(), 1)
            .unwrap();
        service.run(invocation, &OperationContext::default())
    };
    assert_eq!(
        run().unwrap().rows[0].cells[1],
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let before = store.load_code_plugins().unwrap();
    let mut manifest = bundle.manifest.clone();
    manifest.version = "0.2.0".into();
    assert!(
        service
            .install(&pack(&manifest, b"\0asm\x0d\0\x01\0"), PluginSource::Local)
            .is_err()
    );
    assert_eq!(
        store.load_code_plugins().unwrap(),
        before,
        "failed activation replaced the working package"
    );
    service
        .install(&pack(&manifest, &bundle.component), PluginSource::Local)
        .unwrap();
    let updated = store.load_code_plugins().unwrap();
    assert!(!updated.installed[0].enabled && updated.installed[0].granted.is_empty());
    service.change(|registry| registry.rollback(&id)).unwrap();
    service
        .change(|registry| {
            registry.grant(&id, vec![Capability::SelectedFilesRead])?;
            registry.set_enabled(&id, true)
        })
        .unwrap();
    assert_eq!(run().unwrap().rows.len(), 1);
    std::fs::write(service.component(&bundle.sha256), b"tampered").unwrap();
    assert!(
        run().is_err(),
        "changed content ran under the old hash grant"
    );
    assert!(
        store.load_code_plugins().unwrap().installed[0].enabled,
        "tamper changed durable permissions"
    );
    service.change(|registry| registry.uninstall(&id)).unwrap();
    assert!(
        !service.component(&bundle.sha256).exists(),
        "uninstall kept optional component bytes"
    );
}
