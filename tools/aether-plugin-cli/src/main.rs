mod collection;
mod scaffold;
mod skin;

use std::{
    fs::File,
    fs::OpenOptions,
    io::Read,
    path::{Path, PathBuf},
};

use aether_plugin_protocol::{
    PluginManifest,
    package::{MAX_PACKAGE_BYTES, PluginBundle},
};
use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use walkdir::WalkDir;
use zip::{ZipWriter, write::SimpleFileOptions};

#[derive(Debug, Parser)]
#[command(
    name = "aether-plugin",
    version,
    about = "Aether Explorer plugin tooling"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Create an independent, tested Rust component project with a local SDK.
    Init {
        directory: PathBuf,
        #[arg(long)]
        id: String,
        #[arg(long)]
        name: String,
    },
    /// Check a package against a matching host, without activating the plugin.
    Compat {
        path: PathBuf,
        /// Trusted aether-plugin-host executable (defaults to the CLI's sibling).
        #[arg(long)]
        host: Option<PathBuf>,
    },
    /// Create or check a declarative JSON skin for this host.
    Skin {
        #[command(subcommand)]
        command: skin::Command,
    },
    /// Create or inspect a local collection of skins, icons and code plugins.
    Collection {
        #[command(subcommand)]
        command: collection::Command,
    },
    /// Validate a manifest or a packaged plugin.
    Validate { path: PathBuf },
    /// Print the manifest and package contents.
    Inspect { path: PathBuf },
    /// Create a reproducible .aether-plugin archive from a directory.
    Pack {
        directory: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Init {
            directory,
            id,
            name,
        } => scaffold::create(&directory, &id, &name)?,
        Command::Compat { path, host } => scaffold::compat(&path, host)?,
        Command::Skin { command } => command.run()?,
        Command::Collection { command } => command.run()?,
        Command::Validate { path } => {
            let manifest = load_manifest(&path)?;
            println!(
                "valid {} {} {}",
                manifest.id, manifest.version, manifest.api_version
            );
        }
        Command::Inspect { path } => inspect(&path)?,
        Command::Pack { directory, output } => pack(&directory, &output)?,
    }
    Ok(())
}

fn load_manifest(path: &Path) -> Result<PluginManifest> {
    let bytes = if path.is_dir() {
        std::fs::read(path.join("aether-plugin.json"))
            .with_context(|| format!("missing aether-plugin.json in {}", path.display()))?
    } else if path.extension().is_some_and(|ext| ext == "json") {
        std::fs::read(path)?
    } else {
        let mut file = File::open(path)?;
        let mut bytes = Vec::new();
        Read::by_ref(&mut file)
            .take((MAX_PACKAGE_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        return Ok(PluginBundle::parse(&bytes)?.manifest);
    };
    let manifest = PluginManifest::parse_json(&bytes)?;
    if path.is_dir() {
        use aether_plugin_protocol::directory::{
            DIRECTORY_PATH, DirectorySource, MAX_DIRECTORY_BYTES,
        };
        use aether_plugin_protocol::file_view::{FILE_VIEW_PATH, FileView, MAX_VIEW_BYTES};
        use aether_plugin_protocol::selection::{
            CommandRules, MAX_SELECTION_BYTES, SELECTION_PATH,
        };
        for (name, limit) in [
            (SELECTION_PATH, MAX_SELECTION_BYTES),
            (FILE_VIEW_PATH, MAX_VIEW_BYTES),
            (DIRECTORY_PATH, MAX_DIRECTORY_BYTES),
        ] {
            let rules = path.join(name);
            if !rules.try_exists()? {
                continue;
            }
            let mut bytes = Vec::new();
            File::open(rules)?
                .take((limit + 1) as u64)
                .read_to_end(&mut bytes)?;
            if name == SELECTION_PATH {
                CommandRules::parse(&bytes, &manifest)?;
            } else if name == DIRECTORY_PATH {
                DirectorySource::parse(&bytes, &manifest)?;
            } else {
                FileView::parse(&bytes, &manifest)?;
            }
        }
    }
    Ok(manifest)
}

fn inspect(path: &Path) -> Result<()> {
    let manifest = load_manifest(path)?;
    println!("{} {}", manifest.id, manifest.version);
    println!("name: {}", manifest.name);
    println!("api: {}", manifest.api_version);
    println!("capabilities: {}", manifest.capabilities.len());
    println!("commands: {}", manifest.contributes.commands.len());
    println!("previews: {}", manifest.contributes.previews.len());
    if let Some(codec) = &manifest.contributes.ai_codec {
        println!("AI codec: {}", codec.id);
    }
    for hook in &manifest.contributes.behaviors {
        println!(
            "behavior: {} {:?} {}",
            hook.target.id(),
            hook.mode,
            hook.priority
        );
    }
    if let Some(field) = &manifest.contributes.surface_field {
        println!("surface field: {}", field.id);
    }
    println!(
        "archive encoders: {}",
        manifest.contributes.archive_encoders.len()
    );
    println!("manifest:\n{}", serde_json::to_string_pretty(&manifest)?);
    if path.is_file() && path.extension().is_some_and(|ext| ext == "aether-plugin") {
        let mut archive = zip::ZipArchive::new(File::open(path)?)?;
        for index in 0..archive.len() {
            println!("file: {}", archive.by_index(index)?.name()?);
        }
    }
    Ok(())
}

fn pack(directory: &Path, output: &Path) -> Result<()> {
    if !directory.is_dir() {
        bail!("plugin directory does not exist: {}", directory.display());
    }
    let manifest = load_manifest(directory)?;
    let output = if output.is_absolute() {
        output.to_owned()
    } else {
        std::env::current_dir()?.join(output)
    };
    let source_directory = directory.canonicalize()?;
    let output_directory = output
        .parent()
        .context("package output must have a parent directory")?
        .canonicalize()?;
    if output_directory.starts_with(&source_directory) {
        bail!("package output must be outside the plugin source directory");
    }
    let entries = WalkDir::new(directory)
        .follow_links(false)
        .into_iter()
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if entries.iter().any(|entry| entry.file_type().is_symlink()) {
        bail!("symbolic links are not allowed in plugin packages");
    }
    let mut files = entries
        .into_iter()
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .filter(|file| {
            file.strip_prefix(directory).is_ok_and(|relative| {
                matches!(
                    relative.to_str(),
                    Some("aether-plugin.json" | "plugin.wasm" | "README.md" | "LICENSE")
                ) || relative
                    .components()
                    .next()
                    .is_some_and(|component| component.as_os_str() == "assets")
            })
        })
        .collect::<Vec<_>>();
    files.sort();
    if !files.iter().any(|file| {
        file.file_name()
            .is_some_and(|name| name == "aether-plugin.json")
    }) || !files
        .iter()
        .any(|file| file.file_name().is_some_and(|name| name == "plugin.wasm"))
    {
        bail!("plugin package needs root aether-plugin.json and plugin.wasm files");
    }
    let mut total_bytes = 0u64;
    for file in &files {
        if std::fs::symlink_metadata(file)?.file_type().is_symlink() {
            bail!("symbolic links are not allowed in plugin packages");
        }
        total_bytes = total_bytes
            .checked_add(std::fs::metadata(file)?.len())
            .context("plugin package size overflow")?;
        if total_bytes > MAX_PACKAGE_BYTES as u64 {
            bail!("plugin package exceeds {MAX_PACKAGE_BYTES} bytes");
        }
    }
    let component = std::fs::read(directory.join("plugin.wasm"))?;
    if !component.starts_with(b"\0asm") || component.len() as u64 > MAX_PACKAGE_BYTES as u64 {
        bail!("plugin.wasm is not a supported WebAssembly artifact");
    }
    let output_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&output)
        .with_context(|| format!("cannot create package {}", output.display()))?;
    let package = (|| {
        let mut archive = ZipWriter::new(output_file);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for file in files {
            let relative = file
                .strip_prefix(directory)?
                .to_string_lossy()
                .replace('\\', "/");
            archive.start_file(&relative, options)?;
            let mut input = File::open(&file)?;
            std::io::copy(&mut input, &mut archive)?;
        }
        archive.finish()?;
        let mut bytes = Vec::new();
        File::open(&output)?.read_to_end(&mut bytes)?;
        Ok::<_, anyhow::Error>(PluginBundle::parse(&bytes)?)
    })();
    let package = match package {
        Ok(package) => package,
        Err(error) => {
            let _ = std::fs::remove_file(&output);
            return Err(error);
        }
    };
    println!(
        "packed {} {} bytes sha256={}",
        manifest.id,
        std::fs::metadata(&output)?.len(),
        package.sha256
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const MANIFEST: &str = r#"{"manifestVersion":1,"id":"example.checksum","name":"Checksum","description":"Test plugin","version":"0.1.0","apiVersion":"0.1.0","capabilities":["selected-files.read"],"contributes":{"commands":[{"id":"calculate","title":"Calculate","handler":"calculate"}],"previews":[]}}"#;

    #[test]
    fn packaging_excludes_build_outputs_and_rejects_output_inside_source() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("plugin");
        std::fs::create_dir(&source).unwrap();
        std::fs::write(source.join("aether-plugin.json"), MANIFEST).unwrap();
        std::fs::write(source.join("plugin.wasm"), b"\0asm\x0d\0\x01\0").unwrap();
        std::fs::create_dir(source.join("target")).unwrap();
        std::fs::write(source.join("target/ignored"), b"build output").unwrap();

        assert!(pack(&source, &source.join("nested.aether-plugin")).is_err());
        let output = directory.path().join("plugin.aether-plugin");
        pack(&source, &output).unwrap();
        let archive = zip::ZipArchive::new(File::open(&output).unwrap()).unwrap();
        let mut bytes = Vec::new();
        File::open(&output)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        PluginBundle::parse(&bytes).unwrap();
        assert_eq!(archive.len(), 2);
    }

    #[test]
    fn package_validation_rejects_path_traversal_entries() {
        let mut archive = ZipWriter::new(std::io::Cursor::new(Vec::new()));
        archive
            .start_file("../escape.txt", SimpleFileOptions::default())
            .unwrap();
        archive.write_all(b"escape").unwrap();
        let cursor = archive.finish().unwrap();
        let bytes = cursor.into_inner();
        assert!(PluginBundle::parse(&bytes).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn packaging_never_truncates_a_file_reached_through_output_symlink() {
        use std::os::unix::fs::symlink;

        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("plugin");
        std::fs::create_dir(&source).unwrap();
        std::fs::write(source.join("aether-plugin.json"), MANIFEST).unwrap();
        let component = b"\0asmcomponent";
        std::fs::write(source.join("plugin.wasm"), component).unwrap();
        let output = directory.path().join("package.aether-plugin");
        symlink(source.join("plugin.wasm"), &output).unwrap();

        assert!(pack(&source, &output).is_err());
        assert_eq!(
            std::fs::read(source.join("plugin.wasm")).unwrap(),
            component
        );
    }
}
