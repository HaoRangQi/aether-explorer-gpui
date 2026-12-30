use aether_core::skin_plugins::{BUNDLED_SKINS, MAX_BYTES, SkinPackage, default_package};
use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[derive(Debug, Subcommand)]
pub(super) enum Command {
    /// Write a new, independent template. Existing files are never replaced.
    Init {
        path: PathBuf,
        #[arg(long)]
        id: String,
        #[arg(long)]
        name: String,
    },
    /// Check a JSON skin with the same validator used by the app.
    Check {
        path: PathBuf,
        /// Require this installed ID when preparing an update.
        #[arg(long)]
        expected_id: Option<String>,
    },
}

impl Command {
    pub(super) fn run(self) -> Result<()> {
        match self {
            Self::Init { path, id, name } => {
                create(&path, id, name)?;
                println!("created {}", path.display());
            }
            Self::Check { path, expected_id } => {
                let p = check(&path, expected_id.as_deref())
                    .with_context(|| format!("invalid skin {}", path.display()))?;
                println!(
                    "valid {} {} schemaVersion={} shell={:?}",
                    p.id, p.version, p.schema_version, p.contributes.skin.layout.shell
                );
            }
        }
        Ok(())
    }
}

fn validate(bytes: &[u8], expected_id: Option<&str>) -> Result<SkinPackage> {
    let package = SkinPackage::parse(bytes).map_err(|error| anyhow::anyhow!("{}", error.detail))?;
    ensure!(
        package.id != default_package().id,
        "Reserved default skin ID"
    );
    if let Some(id) = expected_id {
        ensure!(package.id == id, "Expected skin {id}, got {}", package.id);
    }
    Ok(package)
}

fn create(path: &Path, id: String, name: String) -> Result<()> {
    ensure!(
        !BUNDLED_SKINS.iter().any(|(known, _)| *known == id),
        "Choose an ID distinct from bundled skins"
    );
    let mut skin = default_package().clone();
    skin.id = id;
    skin.name = name;
    skin.version = "1.0.0".into();
    let mut bytes = serde_json::to_vec_pretty(&skin)?;
    bytes.push(b'\n');
    validate(&bytes, None)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("cannot create {}", path.display()))?;
    file.write_all(&bytes)?;
    Ok(())
}

fn check(path: &Path, expected_id: Option<&str>) -> Result<SkinPackage> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    validate(&bytes, expected_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_installs_checks_identity_and_never_overwrites() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("demo.json");
        for id in ["aether.default", "new.yehang", "bad id"] {
            assert!(create(&path, id.into(), "Demo".into()).is_err());
            assert!(!path.exists());
        }
        create(&path, "studio.tide".into(), "潮汐".into())?;
        assert!(create(&path, "studio.other".into(), "Other".into()).is_err());
        let package = check(&path, Some("studio.tide"))?;
        assert_eq!(package.name, "潮汐");
        assert!(check(&path, Some("studio.other")).is_err());
        let mut registry = aether_core::skin_plugins::SkinRegistry::default();
        registry.install(&std::fs::read(path)?)?;
        registry.select(&package.id)?;
        assert_eq!(registry.current(), &package);
        Ok(())
    }

    #[test]
    fn check_rejects_incompatible_schema_layout_and_size() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("broken.json");
        let mut skin = serde_json::to_value(default_package())?;
        skin["id"] = "studio.tide".into();
        for (pointer, value) in [
            ("/schemaVersion", 2.into()),
            ("/contributes/skin/layout/shell", "unsupported".into()),
            ("/contributes/skin/geometry/gap", 0.into()),
        ] {
            let mut bad = skin.clone();
            *bad.pointer_mut(pointer).unwrap() = value;
            std::fs::write(&path, serde_json::to_vec(&bad)?)?;
            assert!(check(&path, None).is_err());
        }
        std::fs::write(&path, vec![b' '; MAX_BYTES + 1])?;
        assert!(
            check(&path, None)
                .unwrap_err()
                .to_string()
                .contains("64 KiB")
        );
        Ok(())
    }
}
