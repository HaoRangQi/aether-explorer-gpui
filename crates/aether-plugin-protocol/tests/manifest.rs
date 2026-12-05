use aether_plugin_protocol::{ManifestError, PluginManifest};

const VALID: &str = r#"
{
  "manifestVersion": 1,
  "id": "com.example.checksum",
  "name": "Checksum",
  "description": "Calculate checksums for selected files.",
  "version": "1.0.0",
  "apiVersion": "0.1.0",
  "capabilities": ["selected-files.read"],
  "contributes": {
    "commands": [
      { "id": "calculate", "title": "Calculate SHA-256", "handler": "calculate" }
    ],
    "previews": []
  }
}
"#;

#[test]
fn accepts_a_valid_namespaced_manifest_and_qualifies_contribution_ids() {
    let manifest = PluginManifest::parse_json(VALID.as_bytes()).expect("valid manifest");

    assert_eq!(manifest.id, "com.example.checksum");
    assert_eq!(
        manifest.qualified_command_id("calculate"),
        "com.example.checksum:calculate"
    );
    assert!(
        manifest
            .capabilities
            .contains(&aether_plugin_protocol::Capability::SelectedFilesRead)
    );
}

#[test]
fn rejects_unknown_capabilities_instead_of_silently_granting_them() {
    let invalid = VALID.replace("selected-files.read", "filesystem.anywhere");

    assert!(matches!(
        PluginManifest::parse_json(invalid.as_bytes()),
        Err(ManifestError::UnknownCapability(_))
    ));
}

#[test]
fn rejects_duplicate_contribution_ids_before_registration() {
    let invalid = VALID.replace(
        "\"previews\": []",
        "\"previews\": [{ \"id\": \"calculate\", \"name\": \"CSV\", \"extensions\": [\"csv\"], \"handler\": \"preview_csv\" }]",
    );

    assert!(matches!(
        PluginManifest::parse_json(invalid.as_bytes()),
        Err(ManifestError::DuplicateContribution(_))
    ));
}

#[test]
fn rejects_duplicate_capabilities_and_plugins_without_any_contributions() {
    let duplicate_capability = VALID.replace(
        "[\"selected-files.read\"]",
        "[\"selected-files.read\", \"selected-files.read\"]",
    );
    assert!(matches!(
        PluginManifest::parse_json(duplicate_capability.as_bytes()),
        Err(ManifestError::DuplicateCapability(_))
    ));

    let no_contributions = VALID.replace(
        "[\n      { \"id\": \"calculate\", \"title\": \"Calculate SHA-256\", \"handler\": \"calculate\" }\n    ]",
        "[]",
    );
    assert!(matches!(
        PluginManifest::parse_json(no_contributions.as_bytes()),
        Err(ManifestError::InvalidContribution(_))
    ));
}

#[test]
fn rejects_incompatible_api_versions_and_oversized_manifests() {
    let incompatible = VALID.replace("0.1.0", "0.2.0");
    assert!(matches!(
        PluginManifest::parse_json(incompatible.as_bytes()),
        Err(ManifestError::IncompatibleApi(_))
    ));

    let oversized = vec![b' '; aether_plugin_protocol::MAX_MANIFEST_BYTES + 1];
    assert!(matches!(
        PluginManifest::parse_json(&oversized),
        Err(ManifestError::TooLarge { .. })
    ));
}
