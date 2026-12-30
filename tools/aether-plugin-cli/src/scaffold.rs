//! 创建独立工程时只携带公开 SDK 和固定模板，不读取源码树或现有工作台数据。
use aether_plugin_protocol::{PLUGIN_API_VERSION, PluginManifest};
use anyhow::{Context, Result, ensure};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

macro_rules! sdk_sources {
    ($($file:literal),+ $(,)?) => {&[$(($file,include_str!(concat!("../../../sdk/aether-plugin-sdk/",$file)))),+]};
}
const SDK: &[(&str, &str)] = sdk_sources!(
    "Cargo.toml",
    "src/lib.rs",
    "src/reader.rs",
    "src/v02/mod.rs",
    "src/v02/streams.rs",
    "src/v02/tests.rs",
    "src/v03.rs",
    "src/v04.rs",
    "src/v05.rs",
    "src/v06.rs",
    "src/v07.rs",
    "wit/plugin.wit",
    "wit-v02/plugin.wit",
    "wit-v03/plugin.wit",
    "wit-v04/plugin.wit",
    "wit-v05/plugin.wit",
    "wit-v06/plugin.wit",
    "wit-v07/plugin.wit",
);
const LOCK: &str = include_str!("../../../examples/plugin-selection-report/Cargo.lock");
const TOOLCHAIN: &str =
    include_str!("../../../examples/plugin-selection-report/rust-toolchain.toml");
const LICENSE: &str = include_str!("../../../examples/plugin-selection-report/LICENSE");
const CARGO: &str = include_str!("../../../examples/plugin-selection-report/Cargo.toml");

pub(super) fn create(root: &Path, id: &str, name: &str) -> Result<()> {
    let manifest = serde_json::json!({
        "manifestVersion":1,"id":id,"name":name,"description":"Summarize selection sizes without opening files.",
        "version":"0.1.0","apiVersion":PLUGIN_API_VERSION,"capabilities":[],
        "contributes":{"commands":[{"id":"summary","title":name,"handler":"summary"}],"previews":[]}
    });
    let json = serde_json::to_string_pretty(&manifest)?;
    PluginManifest::parse_json(json.as_bytes())?;
    let cargo = CARGO
        .replace("plugin-selection-report", "plugin-starter")
        .replace("../../sdk/aether-plugin-sdk", "sdk/aether-plugin-sdk");
    let lock = LOCK.replace("aether-plugin-selection-report", "aether-plugin-starter");
    fs::create_dir(root)
        .with_context(|| format!("Choose a new project directory: {}", root.display()))?;
    let create = |relative: &str, content: &str| -> Result<()> {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().context("Missing project directory")?)?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
            .with_context(|| format!("Cannot create {}", path.display()))?;
        file.write_all(content.as_bytes())?;
        Ok(())
    };
    for (file, content) in SDK {
        create(&format!("sdk/aether-plugin-sdk/{file}"), content)?;
    }
    for (file, content) in [
        ("Cargo.toml", cargo.as_str()),
        ("Cargo.lock", lock.as_str()),
        ("rust-toolchain.toml", TOOLCHAIN),
        ("src/lib.rs", include_str!("starter/lib.rs.in")),
        ("README.md", include_str!("starter/README.md.in")),
        ("LICENSE", LICENSE),
        ("sdk/aether-plugin-sdk/LICENSE", LICENSE),
        ("bundle/aether-plugin.json", json.as_str()),
        ("bundle/LICENSE", LICENSE),
        (
            ".gitignore",
            "/target/\n/bundle/plugin.wasm\n/src/bindings.rs\n*.aether-plugin\n",
        ),
    ] {
        create(file, content)?;
    }
    println!(
        "created {} · {id} · no file access\nSee README.md for build, package and compatibility checks.",
        root.display()
    );
    Ok(())
}

/// 只使用与工具同目录或操作者显式指定的宿主，不搜索插件目录或 PATH。
pub(super) fn compat(path: &Path, host: Option<PathBuf>) -> Result<()> {
    let host = match host {
        Some(path) => path
            .canonicalize()
            .context("Cannot locate the specified host")?,
        None => std::env::current_exe()?.with_file_name(format!(
            "aether-plugin-host{}",
            std::env::consts::EXE_SUFFIX
        )),
    };
    ensure!(
        host.is_file(),
        "Missing {}. Build aether-plugin-host or pass --host <trusted executable>.",
        host.display()
    );
    ensure!(path.is_file(), "Expected a regular .aether-plugin package");
    let status = Command::new(&host)
        .arg("--check-package")
        .arg(path)
        .status()
        .context("Failed to start the compatibility checker")?;
    ensure!(
        status.success(),
        "{} did not pass host compatibility checks",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standalone_project_rejects_invalid_metadata_and_never_replaces_files() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path().join("My plugin");
        assert!(create(&dir, "broken/id", "Test").is_err());
        assert!(!dir.exists());
        create(&dir, "author.report", "Résumé · 统计")?;
        let package = super::super::load_manifest(&dir.join("bundle"))?;
        assert!(package.capabilities.is_empty());
        assert_eq!(package.id, "author.report");
        assert_eq!(package.name, "Résumé · 统计");
        let input = dir.join("src/lib.rs");
        fs::write(&input, "do not replace")?;
        assert!(create(&dir, "other.report", "Name").is_err());
        assert_eq!(fs::read_to_string(input)?, "do not replace");
        assert!(compat(&dir, Some(dir.join("missing"))).is_err());
        Ok(())
    }
    #[test]
    fn sdk_world_versions_match_host_and_keep_legacy_bindings_identical() {
        use aether_plugin_protocol as api;
        let versions = [
            api::PLUGIN_API_VERSION,
            api::ARCHIVE_PLUGIN_API_VERSION,
            api::SURFACE_PLUGIN_API_VERSION,
            api::BEHAVIOR_PLUGIN_API_VERSION,
            api::AI_CODEC_API_VERSION,
            api::REMOTE_BEHAVIOR_API_VERSION,
            api::RENAME_API_VERSION,
        ];
        let wit = SDK
            .iter()
            .filter(|(path, _)| path.ends_with("plugin.wit"))
            .collect::<Vec<_>>();
        assert_eq!(wit.len(), versions.len());
        for ((_, content), version) in wit.iter().zip(versions) {
            assert!(content.starts_with(&format!("package aether:plugin@{version};")));
        }
        assert_eq!(
            wit[0].1,
            include_str!("../../../crates/aether-plugin-protocol/wit/plugin.wit")
        );
        assert_eq!(
            wit[1].1,
            include_str!("../../../crates/aether-plugin-protocol/wit-v02/plugin.wit")
        );
    }
}
