use std::process::Command;

fn inspect(manifest: &str) -> String {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("aether-plugin.json");
    std::fs::write(&path, manifest).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_aether-plugin"))
        .arg("inspect")
        .arg(path)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn validating_a_directory_checks_view_assets_but_a_manifest_alone_is_still_valid() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("aether-plugin.json");
    std::fs::write(
        &file,
        include_bytes!("../../../examples/plugin-batch-rename/aether-plugin.json"),
    )
    .unwrap();
    std::fs::create_dir(dir.path().join("assets")).unwrap();
    let asset = dir.path().join("assets/aether-file-view.json");
    let validate = |p: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_aether-plugin"))
            .arg("validate")
            .arg(p)
            .output()
            .unwrap()
            .status
            .success()
    };
    std::fs::write(&asset, "{}").unwrap();
    assert!(!validate(dir.path()));
    assert!(validate(&file));
    std::fs::write(
        &asset,
        include_bytes!("../../../examples/plugin-batch-rename/assets/aether-file-view.json"),
    )
    .unwrap();
    assert!(validate(dir.path()));
    let source = dir.path().join("assets/aether-directory.json");
    std::fs::write(&source, "{}").unwrap();
    assert!(!validate(dir.path()));
    assert!(validate(&file));
}

#[test]
fn inspect_exposes_archive_slot_and_exact_replacement_relationships() {
    let output = inspect(
        r#"{"manifestVersion":2,"id":"independent.zip","name":"Stored ZIP","description":"Test archive contribution","version":"0.1.0","apiVersion":"0.2.0","capabilities":["archive-input.read","archive-output.write"],"conflicts":["independent.checksum"],"contributes":{"commands":[],"previews":[],"archiveEncoders":[{"id":"stored","name":"Stored ZIP","handler":"encode","slot":"archive.create.zip.v1","replaces":[{"kind":"archive-encoder","pluginId":"example.zip-archive","contributionId":"zip"}]}]}}"#,
    );
    for expected in [
        "archiveEncoders",
        "archive.create.zip.v1",
        "archive-input.read",
        "archive-output.write",
        "replaces",
        "archive-encoder",
        "example.zip-archive",
        "contributionId",
        "zip",
        "conflicts",
        "independent.checksum",
    ] {
        assert!(output.contains(expected), "missing {expected} in {output}");
    }
}

#[test]
fn inspect_keeps_legacy_commands_and_previews_identifiable() {
    let output = inspect(
        r#"{"manifestVersion":1,"id":"example.legacy","name":"Legacy","description":"Legacy manifest","version":"0.1.0","apiVersion":"0.1.0","capabilities":[],"contributes":{"commands":[{"id":"run","title":"Run","handler":"shared"}],"previews":[{"id":"view","name":"View","extensions":["txt"],"handler":"shared"}]}}"#,
    );
    for expected in [
        "commands: 1",
        "previews: 1",
        "\"run\"",
        "\"view\"",
        "\"shared\"",
        "\"txt\"",
    ] {
        assert!(output.contains(expected), "missing {expected} in {output}");
    }
}
