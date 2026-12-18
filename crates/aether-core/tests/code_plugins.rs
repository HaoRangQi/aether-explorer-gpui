use aether_core::{
    AppErrorKind, Store,
    plugins::{CodePluginRegistry, PluginSource},
};
use aether_plugin_protocol::{Capability, PluginManifest};
use serde_json::json;

fn manifest(id: &str, version: &str) -> PluginManifest {
    PluginManifest::parse_json(
        &serde_json::to_vec(&json!({
            "manifestVersion":1, "id":id, "name":"Fixture", "description":"Fixture plugin",
            "version":version, "apiVersion":"0.1.0", "capabilities":["selected-files.read"],
            "contributes":{"commands":[{"id":"check", "title":"Check", "handler":"check"}]}
        }))
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn exclusive_behavior_replacement_is_atomic_and_can_be_reassigned() {
    let mut registry = CodePluginRegistry::default();
    let mut package = PluginManifest::parse_json(include_bytes!(
        "../../../examples/plugin-dusk/aether-plugin.json"
    ))
    .unwrap();
    for (id, hash) in [("sample.first", "a"), ("sample.second", "b")] {
        package.id = id.into();
        registry
            .install(package.clone(), hash.repeat(64), PluginSource::Local)
            .unwrap();
    }
    registry.set_enabled("sample.first", true).unwrap();
    let before = registry.clone();
    assert_eq!(
        registry
            .set_enabled("sample.second", true)
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    assert_eq!(registry, before);
    registry.set_enabled("sample.first", false).unwrap();
    registry.set_enabled("sample.second", true).unwrap();
}

#[test]
fn install_review_enable_revoke_and_update_have_no_implicit_authority() {
    let mut registry = CodePluginRegistry::default();
    let id = "example.checksum";
    registry
        .install(
            manifest(id, "1.0.0"),
            "a".repeat(64),
            PluginSource::Official,
        )
        .unwrap();
    assert!(!registry.installed[0].enabled);
    assert!(registry.installed[0].granted.is_empty());
    assert_eq!(
        registry.set_enabled(id, true).unwrap_err().kind,
        AppErrorKind::PermissionDenied
    );
    registry
        .grant(id, vec![Capability::SelectedFilesRead])
        .unwrap();
    registry.set_enabled(id, true).unwrap();
    registry.grant(id, vec![]).unwrap();
    assert!(
        !registry.installed[0].enabled,
        "revoking permissions must disable the plugin"
    );
    registry
        .grant(id, vec![Capability::SelectedFilesRead])
        .unwrap();
    registry.set_enabled(id, true).unwrap();
    registry
        .install(manifest(id, "2.0.0"), "b".repeat(64), PluginSource::Local)
        .unwrap();
    let installed = &registry.installed[0];
    assert!(!installed.enabled);
    assert!(installed.granted.is_empty());
    assert_eq!(
        installed.previous.as_ref().unwrap().package_hash,
        "a".repeat(64)
    );
    assert_eq!(installed.source, PluginSource::Local);
    registry.rollback(id).unwrap();
    assert_eq!(registry.installed[0].manifest.version, "1.0.0");
    assert_eq!(registry.installed[0].source, PluginSource::Official);
    assert!(!registry.installed[0].enabled);
    assert!(
        registry.installed[0].granted.is_empty(),
        "rollback also needs explicit review"
    );
    registry.validate().unwrap();
}

#[test]
fn invalid_changes_are_atomic_and_unknown_or_unrequested_permissions_are_rejected() {
    let mut registry = CodePluginRegistry::default();
    registry
        .install(
            manifest("example.one", "1.0.0"),
            "a".repeat(64),
            PluginSource::Local,
        )
        .unwrap();
    let before = registry.clone();
    let mut incompatible = manifest("example.one", "2.0.0");
    incompatible.api_version = "99.0.0".into();
    assert!(
        registry
            .install(incompatible, "b".repeat(64), PluginSource::Local)
            .is_err()
    );
    for hash in ["../escape".into(), "a".repeat(63), "G".repeat(64)] {
        assert!(
            registry
                .install(manifest("example.one", "2.0.0"), hash, PluginSource::Local)
                .is_err()
        );
    }
    assert!(
        registry
            .grant(
                "example.one",
                vec![Capability::SelectedFilesRead, Capability::SelectedFilesRead]
            )
            .is_err()
    );
    assert!(registry.grant("missing.plugin", vec![]).is_err());
    assert!(registry.set_enabled("missing.plugin", true).is_err());
    assert!(registry.rollback("example.one").is_err());
    assert!(registry.uninstall("missing.plugin").is_err());
    assert_eq!(registry, before);
    let mut no_request = manifest("example.no-read", "1.0.0");
    no_request.capabilities.clear();
    registry
        .install(no_request, "b".repeat(64), PluginSource::Local)
        .unwrap();
    assert!(
        registry
            .grant("example.no-read", vec![Capability::SelectedFilesRead])
            .is_err()
    );
    registry.set_enabled("example.no-read", true).unwrap();
    let encoded = serde_json::to_value(&registry).unwrap();
    let mut unknown = encoded;
    unknown["installed"][0]["granted"] = json!(["network"]);
    assert!(serde_json::from_value::<CodePluginRegistry>(unknown).is_err());
}

#[test]
fn code_plugins_coexist_with_a_bounded_registry_and_uninstall_does_not_change_other_plugins() {
    let mut registry = CodePluginRegistry::default();
    for index in 0..16 {
        registry
            .install(
                manifest(&format!("example.plugin-{index}"), "1.0.0"),
                "a".repeat(64),
                PluginSource::Local,
            )
            .unwrap();
    }
    let before = registry.clone();
    assert!(
        registry
            .install(
                manifest("example.overflow", "1.0.0"),
                "b".repeat(64),
                PluginSource::Local
            )
            .is_err()
    );
    assert_eq!(registry, before);
    registry.uninstall("example.plugin-0").unwrap();
    assert_eq!(registry.installed.len(), 15);
    assert_eq!(registry.installed[0], before.installed[1]);
}

#[test]
fn store_cas_reopen_validation_and_settings_writes_keep_code_registry_independent() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("code.sqlite3");
    let store = Store::open(&path).unwrap();
    let mut registry = store.load_code_plugins().unwrap();
    assert_eq!(registry.revision, 0);
    registry
        .install(
            manifest("example.checksum", "1.0.0"),
            "a".repeat(64),
            PluginSource::Local,
        )
        .unwrap();
    registry
        .grant("example.checksum", vec![Capability::SelectedFilesRead])
        .unwrap();
    registry.set_enabled("example.checksum", true).unwrap();
    let saved = store.save_code_plugins(&registry, 0).unwrap();
    assert_eq!(saved.revision, 1);
    assert_eq!(
        store.save_code_plugins(&registry, 0).unwrap_err().kind,
        AppErrorKind::Conflict
    );
    let mut invalid = saved.clone();
    invalid.installed[0].package_hash = "/tmp/untrusted.wasm".into();
    assert!(store.save_code_plugins(&invalid, 1).is_err());
    let settings = store.load_settings().unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    assert_eq!(store.load_code_plugins().unwrap(), saved);
    assert!(
        store.export_public().unwrap()["settings"]
            .get("codePlugins")
            .is_none()
    );
    drop(store);
    assert_eq!(
        Store::open(&path).unwrap().load_code_plugins().unwrap(),
        saved
    );
}

#[test]
fn persisted_records_revalidate_manifests_grants_previous_versions_and_ids() {
    let store = Store::open_memory().unwrap();
    let mut registry = CodePluginRegistry::default();
    registry
        .install(
            manifest("example.one", "1.0.0"),
            "a".repeat(64),
            PluginSource::Local,
        )
        .unwrap();
    registry
        .install(
            manifest("example.one", "2.0.0"),
            "b".repeat(64),
            PluginSource::Local,
        )
        .unwrap();
    let before = store.load_code_plugins().unwrap();
    for kind in 0..5 {
        let mut invalid = registry.clone();
        match kind {
            0 => invalid.installed[0].manifest.manifest_version = 99,
            1 => {
                invalid.installed[0].previous.as_mut().unwrap().manifest.id =
                    "another.plugin".into()
            }
            2 => invalid.installed[0].enabled = true,
            3 => invalid.installed.push(invalid.installed[0].clone()),
            _ => invalid.installed[0]
                .previous
                .as_mut()
                .unwrap()
                .package_hash
                .clear(),
        }
        assert!(
            store.save_code_plugins(&invalid, 0).is_err(),
            "accepted invalid case {kind}"
        );
        assert_eq!(store.load_code_plugins().unwrap(), before);
    }
}

#[test]
fn preferred_preview_requires_a_matching_contribution_and_survives_disable_but_not_uninstall() {
    let mut registry = CodePluginRegistry::default();
    let mut plugin = manifest("example.data-preview", "1.0.0");
    plugin
        .contributes
        .previews
        .push(aether_plugin_protocol::PreviewContribution {
            id: "table".into(),
            name: "Table preview".into(),
            extensions: vec!["csv".into(), "json".into()],
            handler: "table".into(),
            replaces: Vec::new(),
        });
    registry
        .install(plugin, "a".repeat(64), PluginSource::Local)
        .unwrap();
    registry
        .prefer_preview("csv", Some("example.data-preview:table"))
        .unwrap();
    assert_eq!(
        registry.preferred_previews["csv"],
        "example.data-preview:table"
    );
    assert!(registry.preferred_preview("csv").is_none());
    let before = registry.clone();
    for (extension, id) in [
        ("png", "example.data-preview:table"),
        ("csv", "example.data-preview:missing"),
        ("csv", "absent.plugin:table"),
        ("CSV", "example.data-preview:table"),
    ] {
        assert!(registry.prefer_preview(extension, Some(id)).is_err());
        assert_eq!(registry, before);
    }
    registry
        .grant("example.data-preview", vec![Capability::SelectedFilesRead])
        .unwrap();
    registry.set_enabled("example.data-preview", true).unwrap();
    assert_eq!(
        registry.preferred_preview("csv"),
        Some("example.data-preview:table")
    );
    registry.set_enabled("example.data-preview", false).unwrap();
    assert!(registry.preferred_preview("csv").is_none());
    assert_eq!(
        registry.preferred_previews["csv"],
        "example.data-preview:table"
    );
    registry.prefer_preview("csv", None).unwrap();
    assert!(registry.preferred_previews.is_empty());
    registry
        .prefer_preview("csv", Some("example.data-preview:table"))
        .unwrap();
    registry.uninstall("example.data-preview").unwrap();
    assert!(registry.preferred_previews.is_empty());
}

#[test]
fn stored_preview_preferences_are_bounded_and_missing_providers_do_not_break_loading() {
    let store = Store::open_memory().unwrap();
    let mut registry = store.load_code_plugins().unwrap();
    registry
        .preferred_previews
        .insert("csv".into(), "removed.plugin:table".into());
    let saved = store.save_code_plugins(&registry, 0).unwrap();
    assert!(
        store
            .load_code_plugins()
            .unwrap()
            .preferred_preview("csv")
            .is_none()
    );
    for (extension, id) in [("../csv", "removed.plugin:table"), ("csv", "../invalid")] {
        let mut bad = saved.clone();
        bad.preferred_previews.insert(extension.into(), id.into());
        assert!(store.save_code_plugins(&bad, 1).is_err());
        assert_eq!(store.load_code_plugins().unwrap(), saved);
    }
}
