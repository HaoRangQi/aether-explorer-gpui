use std::{
    collections::HashSet,
    io::{Cursor, Read},
};

use sha2::{Digest, Sha256};
use thiserror::Error;
use zip::ZipArchive;

use crate::directory::{DIRECTORY_PATH, DirectorySource, MAX_DIRECTORY_BYTES};
use crate::file_view::{FILE_VIEW_PATH, FileView, MAX_VIEW_BYTES};
use crate::selection::{CommandRules, MAX_SELECTION_BYTES, SELECTION_PATH};
use crate::{MAX_MANIFEST_BYTES, ManifestError, PluginManifest};

pub const MAX_PACKAGE_BYTES: usize = 128 * 1024 * 1024;
pub const MAX_PACKAGE_ENTRIES: usize = 512;
pub const MAX_COMPONENT_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginBundle {
    pub selection: CommandRules,
    pub file_view: Option<FileView>,
    pub directory: Option<DirectorySource>,
    pub manifest: PluginManifest,
    pub component: Vec<u8>,
    pub sha256: String,
}

#[derive(Debug, Error)]
pub enum PackageError {
    #[error("plugin package is {size} bytes; maximum is {limit} bytes")]
    PackageTooLarge { size: usize, limit: usize },
    #[error("invalid plugin package archive: {0}")]
    Archive(String),
    #[error("plugin package contains an unsafe or duplicate path")]
    UnsafePath,
    #[error("plugin package has too many entries (maximum 512)")]
    TooManyEntries,
    #[error("plugin package exceeds the uncompressed size limit")]
    UncompressedTooLarge,
    #[error("plugin package needs aether-plugin.json and plugin.wasm")]
    MissingRequiredFiles,
    #[error("invalid plugin manifest: {0}")]
    Manifest(#[from] ManifestError),
    #[error("plugin.wasm is not a WebAssembly component")]
    InvalidComponent,
}

impl PluginBundle {
    pub fn parse(bytes: &[u8]) -> Result<Self, PackageError> {
        if bytes.len() > MAX_PACKAGE_BYTES {
            return Err(PackageError::PackageTooLarge {
                size: bytes.len(),
                limit: MAX_PACKAGE_BYTES,
            });
        }
        let cursor = Cursor::new(bytes);
        let mut archive =
            ZipArchive::new(cursor).map_err(|error| PackageError::Archive(error.to_string()))?;
        if archive.len() > MAX_PACKAGE_ENTRIES {
            return Err(PackageError::TooManyEntries);
        }

        let mut names = HashSet::new();
        let mut total_size = 0u64;
        let mut manifest = None;
        let mut selection = None;
        let mut file_view = None;
        let mut directory = None;
        let mut component = None;
        for index in 0..archive.len() {
            let mut entry = archive
                .by_index(index)
                .map_err(|error| PackageError::Archive(error.to_string()))?;
            let name = entry
                .name()
                .map_err(|error| PackageError::Archive(error.to_string()))?
                .into_owned();
            let path = name.strip_suffix('/').unwrap_or(&name);
            if name.starts_with('/')
                || name.contains(['\\', ':'])
                || path
                    .split('/')
                    .any(|part| part == ".." || part == "." || part.is_empty())
                || !names.insert(name.clone())
                || entry
                    .unix_mode()
                    .is_some_and(|mode| mode & 0o170000 == 0o120000)
            {
                return Err(PackageError::UnsafePath);
            }
            total_size = total_size
                .checked_add(entry.size())
                .ok_or(PackageError::UncompressedTooLarge)?;
            if total_size > MAX_PACKAGE_BYTES as u64 {
                return Err(PackageError::UncompressedTooLarge);
            }

            match name.as_str() {
                SELECTION_PATH | FILE_VIEW_PATH | DIRECTORY_PATH => {
                    let (asset, limit) = match name.as_str() {
                        SELECTION_PATH => (&mut selection, MAX_SELECTION_BYTES),
                        DIRECTORY_PATH => (&mut directory, MAX_DIRECTORY_BYTES),
                        _ => (&mut file_view, MAX_VIEW_BYTES),
                    };
                    let mut bytes = Vec::new();
                    entry
                        .by_ref()
                        .take((limit + 1) as u64)
                        .read_to_end(&mut bytes)
                        .map_err(|error| PackageError::Archive(error.to_string()))?;
                    *asset = Some(bytes);
                }
                "aether-plugin.json" => {
                    let mut manifest_bytes = Vec::with_capacity(4096);
                    entry
                        .by_ref()
                        .take((MAX_MANIFEST_BYTES + 1) as u64)
                        .read_to_end(&mut manifest_bytes)
                        .map_err(|error| PackageError::Archive(error.to_string()))?;
                    manifest = Some(PluginManifest::parse_json(&manifest_bytes)?);
                    std::io::copy(&mut entry, &mut std::io::sink())
                        .map_err(|error| PackageError::Archive(error.to_string()))?;
                }
                "plugin.wasm" => {
                    if entry.size() < 8 || entry.size() > MAX_COMPONENT_BYTES {
                        return Err(PackageError::InvalidComponent);
                    }
                    let mut bytes = Vec::with_capacity(entry.size() as usize);
                    entry
                        .read_to_end(&mut bytes)
                        .map_err(|error| PackageError::Archive(error.to_string()))?;
                    if !bytes.starts_with(b"\0asm\x0d\0\x01\0") {
                        return Err(PackageError::InvalidComponent);
                    }
                    component = Some(bytes);
                }
                _ => {
                    std::io::copy(&mut entry, &mut std::io::sink())
                        .map_err(|error| PackageError::Archive(error.to_string()))?;
                }
            }
        }

        let manifest = manifest.ok_or(PackageError::MissingRequiredFiles)?;
        let component = component.ok_or(PackageError::MissingRequiredFiles)?;
        let directory = directory
            .as_deref()
            .map(|bytes| DirectorySource::parse(bytes, &manifest))
            .transpose()?;
        let file_view = file_view
            .as_deref()
            .map(|bytes| FileView::parse(bytes, &manifest))
            .transpose()?;
        let selection = selection
            .as_deref()
            .map(|bytes| CommandRules::parse(bytes, &manifest))
            .transpose()?
            .unwrap_or_default()
            .for_manifest(&manifest);
        let sha256 = format!("{:x}", Sha256::digest(bytes));
        Ok(Self {
            selection,
            file_view,
            directory,
            manifest,
            component,
            sha256,
        })
    }
}
