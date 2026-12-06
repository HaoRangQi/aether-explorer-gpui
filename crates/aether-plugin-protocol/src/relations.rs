//! 精确贡献身份；展示名称、扩展名与 handler 都不是身份。
use serde::{Deserialize, Serialize};

use crate::{ManifestError, valid_plugin_id, validate_local_id};

pub const ZIP_ARCHIVE_SLOT: &str = "archive.create.zip.v1";

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ContributionKind {
    Command,
    Preview,
    ArchiveEncoder,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContributionRef {
    pub kind: ContributionKind,
    pub plugin_id: String,
    pub contribution_id: String,
}

impl ContributionRef {
    pub fn validate(&self) -> Result<(), ManifestError> {
        if !valid_plugin_id(&self.plugin_id) {
            return Err(ManifestError::InvalidPluginId(self.plugin_id.clone()));
        }
        validate_local_id(&self.contribution_id)
    }
}
