use std::io::Write;

use aether_plugin_protocol::package::{PackageError, PluginBundle};
use sha2::Digest;
use zip::{ZipWriter, write::SimpleFileOptions};

const MANIFEST: &[u8] = br#"{"manifestVersion":1,"id":"example.checksum","name":"Checksum","description":"Test plugin","version":"0.1.0","apiVersion":"0.1.0","capabilities":["selected-files.read"],"contributes":{"commands":[{"id":"calculate","title":"Calculate","handler":"calculate"}],"previews":[]}}"#;

fn archive(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn directory_sources_are_checked_even_when_the_guest_is_a_valid_component() {
    let check = |bytes: &[u8]| {
        PluginBundle::parse(&archive(&[
            ("aether-plugin.json", MANIFEST),
            ("assets/aether-directory.json", bytes),
            ("plugin.wasm", b"\0asm\x0d\0\x01\0"),
        ]))
    };
    let mut doc = serde_json::json!({"schemaVersion":1,"handler":"calculate","pathColumn":"p",
        "kindColumn":"k","sizeColumn":"s","fileKind":"file","directoryKind":"dir","linkKind":"link"});
    assert!(check(&serde_json::to_vec(&doc).unwrap()).is_ok());
    for (key, bad) in [
        ("handler", "missing"),
        ("fileKind", "dir"),
        ("sizeColumn", "p"),
        ("packedSizeColumn", "s"),
        ("kindColumn", ""),
        ("linkKind", "\n"),
        ("openWith", "shell"),
    ] {
        let mut invalid = doc.clone();
        invalid[key] = bad.into();
        assert!(
            check(&serde_json::to_vec(&invalid).unwrap()).is_err(),
            "{invalid}"
        );
    }
    doc["schemaVersion"] = 2.into();
    assert!(check(&serde_json::to_vec(&doc).unwrap()).is_err());
    assert!(check(&vec![b' '; 16_385]).is_err());
}

#[test]
fn invalid_file_view_assets_are_not_ignored_in_an_otherwise_valid_package() {
    let parse = |rules: &[u8]| {
        PluginBundle::parse(&archive(&[
            ("assets/aether-file-view.json", rules),
            ("aether-plugin.json", MANIFEST),
            ("plugin.wasm", b"\0asm\x0d\0\x01\0"),
        ]))
    };
    let doc = serde_json::json!({"schemaVersion":1,"title":"Progress","groups":[
        {"label":"Done","prefix":"sorted-"}],"remainder":"Pending"});
    let view = parse(&serde_json::to_vec(&doc).unwrap())
        .unwrap()
        .file_view
        .unwrap();
    assert_eq!(view.title(), "Progress");
    assert_eq!(view.group("sorted-旅行.jpg"), (0, "Done"));
    assert_eq!(view.group("Sorted-旅行.jpg"), (1, "Pending"));
    for (key, value) in [
        ("schemaVersion", serde_json::json!(2)),
        ("title", serde_json::json!("\u{202e}abc")),
        ("remainder", serde_json::json!("Done")),
        ("groups", serde_json::json!([])),
        ("groups", serde_json::json!([{"label":"A","prefix":"../"}])),
        ("groups", serde_json::json!([{"label":"A","prefix":""}])),
        (
            "groups",
            serde_json::json!([{"label":"A","prefix":"a"},{"label":"B","prefix":"ab"}]),
        ),
        ("hideUnmatched", serde_json::json!(true)),
    ] {
        let mut bad = doc.clone();
        bad[key] = value;
        assert!(parse(&serde_json::to_vec(&bad).unwrap()).is_err(), "{bad}");
    }
    assert!(parse(&vec![b' '; 16385]).is_err());
}

#[test]
fn rename_budget_applies_even_when_package_omits_selection_rules() {
    use aether_plugin_protocol::selection::FileSelection;
    let manifest = include_bytes!("../../../examples/plugin-batch-rename/aether-plugin.json");
    let bundle = PluginBundle::parse(&archive(&[
        ("aether-plugin.json", manifest),
        ("plugin.wasm", b"\0asm\x0d\0\x01\0"),
    ]))
    .unwrap();
    let accepts = |n| {
        bundle.selection.accepts(
            "prefix",
            &FileSelection::from_paths(std::iter::repeat_n(std::path::Path::new("a.txt"), n)),
        )
    };
    assert!(accepts(500));
    assert!(!accepts(501));
}

#[test]
fn optional_selection_rules_are_typed_bounded_and_never_change_the_manifest() {
    use aether_plugin_protocol::selection::FileSelection;
    use std::path::Path;
    let parse = |rules: &[u8]| {
        PluginBundle::parse(&archive(&[
            ("assets/aether-selection.json", rules),
            ("aether-plugin.json", MANIFEST),
            ("plugin.wasm", b"\0asm\x0d\0\x01\0"),
        ]))
    };
    let document = |rules: &str| format!(r#"{{"schemaVersion":1,"commands":[{rules}]}}"#);
    let rule = r#"{"id":"calculate","minFiles":2,"maxFiles":2,"extensions":["csv","json"]}"#;
    let bundle = parse(document(rule).as_bytes()).unwrap();
    assert_eq!(
        bundle.manifest,
        aether_plugin_protocol::PluginManifest::parse_json(MANIFEST).unwrap()
    );
    let accepts = |paths: &[&str]| {
        bundle.selection.accepts(
            "calculate",
            &FileSelection::from_paths(paths.iter().map(Path::new)),
        )
    };
    assert!(accepts(&["a.CSV", "b.json"]));
    for files in [
        vec!["a.csv"],
        vec!["a.csv", "README"],
        vec!["a.csv", "b.txt"],
        vec!["a.csv", "b.csv", "c.csv"],
    ] {
        assert!(!accepts(&files));
    }
    for bad in [
        r#"{"id":"gone","maxFiles":1}"#,
        r#"{"id":"calculate","maxFiles":0}"#,
        r#"{"id":"calculate","maxFiles":1025}"#,
        r#"{"id":"calculate","minFiles":2,"maxFiles":1}"#,
        r#"{"id":"calculate","grant":true}"#,
        r#"{"id":"calculate","extensions":["CSV"]}"#,
        r#"{"id":"calculate","extensions":["jpg","jpg"]}"#,
        r#"{"id":"calculate","extensions":null}"#,
        r#"{"id":"calculate","extensions":[]}"#,
        &format!("{rule},{rule}"),
        "",
    ] {
        assert!(parse(document(bad).as_bytes()).is_err(), "{bad}");
    }
    assert!(parse(&vec![b' '; 32769]).is_err());
}

#[test]
fn parses_bounded_plugin_bundle_and_hashes_exact_package_bytes() {
    let bytes = archive(&[
        ("aether-plugin.json", MANIFEST),
        ("plugin.wasm", b"\0asm\x0d\0\x01\0"),
    ]);
    let bundle = PluginBundle::parse(&bytes).unwrap();
    assert!(bundle.file_view.is_none());
    assert_eq!(bundle.manifest.id, "example.checksum");
    assert_eq!(bundle.component, b"\0asm\x0d\0\x01\0");
    assert_eq!(bundle.sha256, format!("{:x}", sha2::Sha256::digest(&bytes)));
}

#[test]
fn rejects_traversal_and_packages_missing_the_component() {
    let traversal = archive(&[
        ("aether-plugin.json", MANIFEST),
        ("plugin.wasm", b"\0asm\x0d\0\x01\0"),
        ("../escape", b"bad"),
    ]);
    assert!(matches!(
        PluginBundle::parse(&traversal),
        Err(PackageError::UnsafePath)
    ));

    let no_component = archive(&[("aether-plugin.json", MANIFEST)]);
    assert!(matches!(
        PluginBundle::parse(&no_component),
        Err(PackageError::MissingRequiredFiles)
    ));
}

#[test]
fn rejects_core_modules_and_fake_magic_instead_of_accepting_them_as_components() {
    for component in [&b"\0asm\x01\0\0\0"[..], &b"\0asmnot-wasm"[..]] {
        let bytes = archive(&[("aether-plugin.json", MANIFEST), ("plugin.wasm", component)]);
        assert!(matches!(
            PluginBundle::parse(&bytes),
            Err(PackageError::InvalidComponent)
        ));
    }
}

#[test]
fn bundle_parser_uses_the_same_strict_v2_manifest_contract() {
    let mut manifest: serde_json::Value = serde_json::from_slice(MANIFEST).unwrap();
    manifest["manifestVersion"] = serde_json::json!(2);
    manifest["conflicts"] = serde_json::json!(["example.other"]);
    manifest["contributes"]["commands"][0]["replaces"] = serde_json::json!([{
        "kind":"command", "pluginId":"example.other", "contributionId":"calculate"
    }]);
    let encoded = serde_json::to_vec(&manifest).unwrap();
    let bytes = archive(&[
        ("aether-plugin.json", &encoded),
        ("plugin.wasm", b"\0asm\x0d\0\x01\0"),
    ]);
    let parsed = PluginBundle::parse(&bytes).unwrap();
    assert_eq!(parsed.manifest.contributes.commands[0].replaces.len(), 1);
    assert_eq!(parsed.manifest.api_version, "0.1.0");
    manifest["contributes"]["commands"][0]["replaces"][0]["pluginId"] =
        serde_json::json!("example.checksum");
    let encoded = serde_json::to_vec(&manifest).unwrap();
    let bytes = archive(&[
        ("aether-plugin.json", &encoded),
        ("plugin.wasm", b"\0asm\x0d\0\x01\0"),
    ]);
    assert!(matches!(
        PluginBundle::parse(&bytes),
        Err(PackageError::Manifest(_))
    ));
}
