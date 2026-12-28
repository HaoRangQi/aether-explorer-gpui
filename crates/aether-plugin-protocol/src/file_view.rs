//! 声明式分组只消费宿主已有的叶名，不调用组件，也不改变条目或权限。
use crate::{ManifestError, PluginManifest};
use serde::Deserialize;
use std::collections::HashSet;

pub const FILE_VIEW_PATH: &str = "assets/aether-file-view.json";
pub const MAX_VIEW_BYTES: usize = 16 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileView(Document);

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Document {
    schema_version: u32,
    title: String,
    groups: Vec<Bucket>,
    remainder: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bucket {
    label: String,
    prefix: String,
}

fn valid(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text.trim() == text
        && !text.chars().any(|c| {
            c.is_control()
                || matches!(c, '/' | '\\' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}

impl FileView {
    pub fn parse(bytes: &[u8], manifest: &PluginManifest) -> Result<Self, ManifestError> {
        let invalid =
            || ManifestError::InvalidContribution(format!("Invalid file view: {FILE_VIEW_PATH}"));
        if bytes.len() > MAX_VIEW_BYTES || manifest.contributes.commands.is_empty() {
            return Err(invalid());
        }
        let doc: Document = serde_json::from_slice(bytes)
            .map_err(|e| ManifestError::Json(format!("{FILE_VIEW_PATH}: {e}")))?;
        if doc.schema_version != 1
            || !(1..=16).contains(&doc.groups.len())
            || !valid(&doc.title)
            || !valid(&doc.remainder)
        {
            return Err(invalid());
        }
        let mut labels = HashSet::from([&doc.remainder]);
        for (i, bucket) in doc.groups.iter().enumerate() {
            // 匹配必须唯一，不能让声明顺序决定重叠前缀归属。
            if !valid(&bucket.label)
                || !labels.insert(&bucket.label)
                || !valid(&bucket.prefix)
                || doc.groups[..i].iter().any(|b| {
                    bucket.prefix.starts_with(&b.prefix) || b.prefix.starts_with(&bucket.prefix)
                })
            {
                return Err(invalid());
            }
        }
        Ok(Self(doc))
    }

    pub fn title(&self) -> &str {
        &self.0.title
    }

    /// 返回包内顺序和标签。未匹配项总会进入末组，不允许隐藏文件。
    pub fn group(&self, leaf: &str) -> (usize, &str) {
        self.0
            .groups
            .iter()
            .enumerate()
            .find(|(_, b)| leaf.starts_with(&b.prefix))
            .map_or(
                (self.0.groups.len(), self.0.remainder.as_str()),
                |(i, b)| (i, b.label.as_str()),
            )
    }
}
