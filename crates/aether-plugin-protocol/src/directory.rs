//! 有界表格结果的可选目录语义。列按 ID 解析，不根据显示标题或插件名称推断。
use crate::{ManifestError, PLUGIN_API_VERSION, PluginManifest, ipc::TableColumn};
use serde::Deserialize;
use std::collections::HashSet;

pub const DIRECTORY_PATH: &str = "assets/aether-directory.json";
pub const MAX_DIRECTORY_BYTES: usize = 16 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DirectorySource(Document);

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Document {
    schema_version: u32,
    handler: String,
    path_column: String,
    kind_column: String,
    size_column: String,
    packed_size_column: Option<String>,
    file_kind: String,
    directory_kind: String,
    link_kind: String,
}

pub struct DirectoryColumns<'a> {
    schema: &'a Document,
    layout: DirectoryLayout,
}

/// 按列 ID 解析后的原表列号，供宿主排版和排序，不依赖本地化标题。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DirectoryLayout {
    pub path: usize,
    pub kind: usize,
    pub size: usize,
    pub packed: Option<usize>,
}

impl DirectoryLayout {
    pub fn is_bytes(self, column: usize) -> bool {
        column == self.size || self.packed == Some(column)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryType {
    Directory,
    File,
    Link,
}

pub struct DirectoryRow<'a> {
    pub path: &'a str,
    pub kind: EntryType,
    pub size: u64,
    pub packed: Option<u64>,
}

fn distinct<'a>(values: impl IntoIterator<Item = &'a str>) -> bool {
    let mut seen = HashSet::new();
    values.into_iter().all(|v| {
        (1..=64).contains(&v.len())
            && v.trim() == v
            && !v.chars().any(char::is_control)
            && seen.insert(v)
    })
}

impl DirectorySource {
    pub fn parse(bytes: &[u8], manifest: &PluginManifest) -> Result<Self, ManifestError> {
        let invalid = || {
            ManifestError::InvalidContribution(format!(
                "Invalid directory source: {DIRECTORY_PATH}"
            ))
        };
        if bytes.len() > MAX_DIRECTORY_BYTES || manifest.api_version != PLUGIN_API_VERSION {
            return Err(invalid());
        }
        let doc: Document = serde_json::from_slice(bytes)
            .map_err(|e| ManifestError::Json(format!("{DIRECTORY_PATH}: {e}")))?;
        let valid_handler = manifest
            .contributes
            .commands
            .iter()
            .any(|c| c.handler == doc.handler)
            || manifest
                .contributes
                .previews
                .iter()
                .any(|p| p.handler == doc.handler);
        if doc.schema_version != 1
            || !valid_handler
            || !distinct(
                [doc.path_column.as_str(), &doc.kind_column, &doc.size_column]
                    .into_iter()
                    .chain(doc.packed_size_column.as_deref()),
            )
            || !distinct([doc.file_kind.as_str(), &doc.directory_kind, &doc.link_kind])
        {
            return Err(invalid());
        }
        Ok(Self(doc))
    }

    pub fn handler(&self) -> &str {
        &self.0.handler
    }

    pub fn columns(&self, columns: &[TableColumn]) -> Option<DirectoryColumns<'_>> {
        let schema = &self.0;
        let index = |id: &str| columns.iter().position(|column| column.id == id);
        Some(DirectoryColumns {
            schema,
            layout: DirectoryLayout {
                path: index(&schema.path_column)?,
                kind: index(&schema.kind_column)?,
                size: index(&schema.size_column)?,
                packed: match &schema.packed_size_column {
                    Some(id) => Some(index(id)?),
                    None => None,
                },
            },
        })
    }
}

impl DirectoryColumns<'_> {
    pub fn layout(&self) -> DirectoryLayout {
        self.layout
    }

    pub fn has_packed_size(&self) -> bool {
        self.layout.packed.is_some()
    }

    pub fn decode<'a>(&self, cells: &'a [String]) -> Option<DirectoryRow<'a>> {
        let number = |i: usize| {
            let value = cells.get(i)?;
            value
                .bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| value.parse::<u64>().ok())
                .flatten()
        };
        let value = cells.get(self.layout.kind)?;
        let kind = if value == &self.schema.file_kind {
            EntryType::File
        } else if value == &self.schema.directory_kind {
            EntryType::Directory
        } else if value == &self.schema.link_kind {
            EntryType::Link
        } else {
            return None;
        };
        Some(DirectoryRow {
            path: cells.get(self.layout.path)?,
            kind,
            size: number(self.layout.size)?,
            packed: match self.layout.packed {
                Some(i) => Some(number(i)?),
                None => None,
            },
        })
    }
}
