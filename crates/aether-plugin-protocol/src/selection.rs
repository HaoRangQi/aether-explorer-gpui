//! 包内可选的命令适用条件，不授予文件访问能力，也不改变旧版清单。
use crate::{MAX_FILE_EXTENSIONS, ManifestError, PluginManifest};
use serde::Deserialize;
use std::{collections::HashSet, path::Path};

pub const SELECTION_PATH: &str = "assets/aether-selection.json";
pub const MAX_SELECTION_BYTES: usize = 32 * 1024;
pub const MAX_SELECTED_FILES: usize = 1024;

/// 只取扩展名与数量；不传递路径，不读取内容。
pub struct FileSelection(Vec<String>);

impl FileSelection {
    pub fn from_paths<'a>(paths: impl IntoIterator<Item = &'a Path>) -> Self {
        Self(
            paths
                .into_iter()
                .map(|path| {
                    path.extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or_default()
                        .to_ascii_lowercase()
                })
                .collect(),
        )
    }

    pub fn single_extension(&self) -> Option<&str> {
        match self.0.as_slice() {
            [ext] if !ext.is_empty() => Some(ext.as_str()),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandRules(Vec<Rule>);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Document {
    schema_version: u32,
    commands: Vec<Rule>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rule {
    id: String,
    #[serde(default = "one")]
    min_files: usize,
    #[serde(default = "max_files")]
    max_files: usize,
    #[serde(default, deserialize_with = "crate::present_vec")]
    extensions: Option<Vec<String>>,
}
fn one() -> usize {
    1
}
fn max_files() -> usize {
    MAX_SELECTED_FILES
}

impl CommandRules {
    /// 包内规则只能收窄改名上限；未带规则的命令也必须匹配宿主计划预算。
    pub(crate) fn for_manifest(mut self, manifest: &PluginManifest) -> Self {
        if manifest.api_version == crate::RENAME_API_VERSION {
            for command in &manifest.contributes.commands {
                if let Some(rule) = self.0.iter_mut().find(|r| r.id == command.id) {
                    rule.max_files = rule.max_files.min(crate::MAX_RENAME_FILES);
                } else {
                    self.0.push(Rule {
                        id: command.id.clone(),
                        min_files: 1,
                        max_files: crate::MAX_RENAME_FILES,
                        extensions: None,
                    });
                }
            }
        }
        self
    }
    pub fn parse(bytes: &[u8], manifest: &PluginManifest) -> Result<Self, ManifestError> {
        if bytes.len() > MAX_SELECTION_BYTES {
            return Err(ManifestError::InvalidContribution(
                "Selection rules exceed 32 KiB".into(),
            ));
        }
        let doc: Document = serde_json::from_slice(bytes)
            .map_err(|e| ManifestError::Json(format!("{SELECTION_PATH}: {e}")))?;
        if doc.schema_version != 1 || doc.commands.is_empty() {
            return Err(ManifestError::InvalidContribution(
                "Expected selection schemaVersion 1 and non-empty commands".into(),
            ));
        }
        let mut ids = HashSet::new();
        for rule in &doc.commands {
            let valid_extensions = rule.extensions.as_ref().is_none_or(|values| {
                let mut seen = HashSet::new();
                (1..=MAX_FILE_EXTENSIONS).contains(&values.len())
                    && values
                        .iter()
                        .all(|ext| crate::valid_extension(ext) && seen.insert(ext))
            });
            if !ids.insert(&rule.id)
                || !manifest
                    .contributes
                    .commands
                    .iter()
                    .any(|c| c.id == rule.id)
                || !(1..=rule.max_files).contains(&rule.min_files)
                || rule.max_files > MAX_SELECTED_FILES
                || (manifest.api_version == crate::RENAME_API_VERSION
                    && rule.min_files > crate::MAX_RENAME_FILES)
                || !valid_extensions
            {
                return Err(ManifestError::InvalidContribution(format!(
                    "Invalid command selection: {}",
                    rule.id
                )));
            }
        }
        Ok(Self(doc.commands))
    }

    pub fn accepts(&self, command: &str, files: &FileSelection) -> bool {
        let count = files.0.len();
        (1..=MAX_SELECTED_FILES).contains(&count)
            && self
                .0
                .iter()
                .find(|rule| rule.id == command)
                .is_none_or(|rule| {
                    (rule.min_files..=rule.max_files).contains(&count)
                        && rule
                            .extensions
                            .as_ref()
                            .is_none_or(|allowed| files.0.iter().all(|ext| allowed.contains(ext)))
                })
    }
}
