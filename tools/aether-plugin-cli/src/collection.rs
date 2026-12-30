//! 只组合已打包的原始字节。不复制来源、授权、选择或安装状态。
use aether_plugin_protocol::{
    collection::{Collection, Kind, LIMIT, MAX_MEMBERS},
    declaration::{validate_id, validate_text},
    package::PluginBundle,
};
use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use std::{
    collections::BTreeSet,
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[derive(Debug, Subcommand)]
pub(super) enum Command {
    /// Combine 2–16 plugins in a new .aether-set. Repeat flags to add more members.
    Pack {
        #[arg(long)]
        name: String,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long)]
        skin: Vec<PathBuf>,
        #[arg(long)]
        icon: Vec<PathBuf>,
        #[arg(long)]
        code: Vec<PathBuf>,
    },
    /// Show member IDs, versions, byte sizes and requested capabilities without running code.
    Inspect { path: PathBuf },
}

impl Command {
    pub(super) fn run(self) -> Result<()> {
        match self {
            Self::Pack {
                name,
                output,
                skin,
                icon,
                code,
            } => {
                let inputs = [(Kind::Skin, skin), (Kind::Icon, icon), (Kind::Code, code)]
                    .into_iter()
                    .flat_map(|(kind, files)| files.into_iter().map(move |p| (kind, p)));
                pack(name, inputs, &output)?;
                println!("created {}", output.display());
            }
            Self::Inspect { path } => {
                let set = Collection::parse(&read(&path, LIMIT)?)?;
                println!("{} · {} plugins (local)", set.name, set.members.len());
                for line in inspect(&set)? {
                    println!("{line}");
                }
            }
        }
        Ok(())
    }
}

fn read(path: &Path, limit: usize) -> Result<Vec<u8>> {
    ensure!(
        path.symlink_metadata()?.is_file(),
        "Expected a regular file: {}",
        path.display()
    );
    let mut data = Vec::new();
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut data)?;
    ensure!(
        data.len() <= limit,
        "File exceeds remaining size limit: {}",
        path.display()
    );
    Ok(data)
}

fn inspect(set: &Collection) -> Result<Vec<String>> {
    let mut seen = BTreeSet::new();
    let mut lines = Vec::new();
    for (kind, bytes) in &set.members {
        let (id, version, info) = match kind {
            Kind::Skin => {
                let p = super::skin::validate(bytes, None)?;
                (p.id, p.version, "declarative".to_owned())
            }
            Kind::Icon => {
                // 图标的完整角色、SVG 与配色验证属于宿主。作者 CLI 不链接文件核心。
                let p: serde_json::Value = serde_json::from_slice(bytes)?;
                ensure!(
                    p["schemaVersion"] == 1
                        && p["contributes"]["fileIcons"]["icons"]
                            .as_object()
                            .is_some_and(|v| !v.is_empty()),
                    "Expected a file icon package"
                );
                let id = p["id"].as_str().context("Missing icon package ID")?;
                let version = p["version"].as_str().context("Missing icon version")?;
                validate_id(id)?;
                validate_text(
                    p["name"].as_str().unwrap_or_default(),
                    120,
                    "icon package name",
                )?;
                validate_text(version, 32, "icon version")?;
                (
                    id.into(),
                    version.into(),
                    "declarative; full icon validation on import".into(),
                )
            }
            Kind::Code => {
                let p = PluginBundle::parse(bytes)?.manifest;
                (
                    p.id,
                    p.version,
                    format!("capabilities={}", serde_json::to_string(&p.capabilities)?),
                )
            }
        };
        ensure!(
            seen.insert((*kind, id.clone())),
            "Duplicate {kind:?} plugin: {id}"
        );
        lines.push(format!(
            "{kind:?} · {id} {version} · {} bytes · {info}",
            bytes.len()
        ));
    }
    Ok(lines)
}

fn pack(name: String, inputs: impl Iterator<Item = (Kind, PathBuf)>, output: &Path) -> Result<()> {
    ensure!(
        output.extension().is_some_and(|v| v == "aether-set"),
        "Expected a .aether-set output file"
    );
    let mut set = Collection {
        name,
        members: Vec::new(),
    };
    let mut remaining = LIMIT;
    for (kind, path) in inputs {
        ensure!(set.members.len() < MAX_MEMBERS, "Too many plugins");
        let bytes = read(&path, remaining.min(kind.limit()))
            .with_context(|| format!("cannot read {}", path.display()))?;
        remaining -= bytes.len();
        set.members.push((kind, bytes));
    }
    inspect(&set)?;
    let bytes = set.encode()?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .with_context(|| format!("cannot create {}", output.display()))?;
    if let Err(e) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(output);
        return Err(e.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspect_packed_plugins_and_reject_duplicates_or_overwrite() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let skin = (Kind::Skin, root.join("examples/skins/finder-classic.json"));
        let icon = (Kind::Icon, root.join("plugins/icons/lan-color.json"));
        let dir = tempfile::tempdir()?;
        let out = dir.path().join("example.aether-set");
        for invalid in [
            vec![skin.clone()],
            vec![skin.clone(), skin.clone()],
            vec![skin.clone(), (Kind::Icon, skin.1.clone())],
        ] {
            assert!(pack("Test".into(), invalid.into_iter(), &out).is_err());
            assert!(!out.exists());
        }
        let valid = [skin, icon];
        pack("Library".into(), valid.clone().into_iter(), &out)?;
        assert!(pack("Overwrite".into(), valid.into_iter(), &out).is_err());
        let set = Collection::parse(&read(&out, LIMIT)?)?;
        assert_eq!(set.name, "Library");
        let lines = inspect(&set)?;
        assert!(lines[0].contains("indie.finder-classic"));
        assert!(lines[1].contains("aether.icons-lan-color"));
        Ok(())
    }
}
