//! 随应用分发的代码包目录，只描述可安装内容，不授予执行权限。
use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::PluginManifest;

pub const MAX_CATALOG_BYTES: usize = 512 * 1024;

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BundledCatalog {
    pub schema_version: u32,
    pub packages: Vec<BundledPackage>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BundledPackage {
    pub file: String,
    pub manifest: PluginManifest,
}

#[derive(Debug, Error)]
#[error("Invalid bundled plugin catalog: {0}")]
pub struct CatalogError(String);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CatalogDocument {
    schema_version: u32,
    packages: Vec<PackageDocument>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PackageDocument {
    file: String,
    manifest: serde_json::Value,
}

impl BundledCatalog {
    pub fn parse_json(bytes: &[u8]) -> Result<Self, CatalogError> {
        if bytes.len() > MAX_CATALOG_BYTES {
            return Err(CatalogError("exceeds 512 KiB".into()));
        }
        let document: CatalogDocument =
            serde_json::from_slice(bytes).map_err(|error| CatalogError(error.to_string()))?;
        if document.schema_version != 1 || document.packages.len() > 16 {
            return Err(CatalogError(
                "unsupported schema or more than 16 packages".into(),
            ));
        }
        let mut catalog = Self {
            schema_version: document.schema_version,
            packages: Vec::with_capacity(document.packages.len()),
        };
        let mut files = HashSet::new();
        let mut ids = HashSet::new();
        for package in document.packages {
            let manifest = serde_json::to_vec(&package.manifest)
                .map_err(|error| CatalogError(error.to_string()))?;
            let manifest = PluginManifest::parse_json(&manifest)
                .map_err(|error| CatalogError(error.to_string()))?;
            let name = package
                .file
                .strip_suffix(".aether-plugin")
                .unwrap_or_default();
            if name.is_empty()
                || name.len() > 80
                || !name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                || !files.insert(package.file.clone())
                || !ids.insert(manifest.id.clone())
            {
                return Err(CatalogError(
                    "unsafe filename or duplicate file/plugin id".into(),
                ));
            }
            catalog.packages.push(BundledPackage {
                file: package.file,
                manifest,
            });
        }
        Ok(catalog)
    }
}
