use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod catalog;
pub mod ipc;
pub mod package;

pub const MANIFEST_VERSION: u32 = 1;
pub const PLUGIN_API_VERSION: &str = "0.1.0";
pub const MAX_MANIFEST_BYTES: usize = 128 * 1024;
const MAX_COMMANDS: usize = 32;
const MAX_PREVIEWS: usize = 16;
const MAX_FILE_EXTENSIONS: usize = 16;
const MAX_CAPABILITIES: usize = 8;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Capability {
    #[serde(rename = "selected-files.read")]
    SelectedFilesRead,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PluginManifest {
    pub manifest_version: u32,
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub api_version: String,
    pub capabilities: Vec<Capability>,
    pub contributes: Contributions,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Contributions {
    pub commands: Vec<CommandContribution>,
    pub previews: Vec<PreviewContribution>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommandContribution {
    pub id: String,
    pub title: String,
    pub handler: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PreviewContribution {
    pub id: String,
    pub name: String,
    pub extensions: Vec<String>,
    pub handler: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawManifest {
    manifest_version: u32,
    id: String,
    name: String,
    description: String,
    version: String,
    api_version: String,
    #[serde(default)]
    capabilities: Vec<String>,
    contributes: RawContributions,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawContributions {
    #[serde(default)]
    commands: Vec<CommandContribution>,
    #[serde(default)]
    previews: Vec<PreviewContribution>,
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum ManifestError {
    #[error("manifest is {size} bytes; maximum is {limit} bytes")]
    TooLarge { size: usize, limit: usize },
    #[error("invalid JSON manifest: {0}")]
    Json(String),
    #[error("unsupported manifest version {0}")]
    UnsupportedManifestVersion(u32),
    #[error("invalid plugin id: {0}")]
    InvalidPluginId(String),
    #[error("invalid semantic version: {0}")]
    InvalidVersion(String),
    #[error("unsupported plugin API version: {0}")]
    IncompatibleApi(String),
    #[error("unknown capability: {0}")]
    UnknownCapability(String),
    #[error("duplicate capability: {0}")]
    DuplicateCapability(String),
    #[error("duplicate contribution id: {0}")]
    DuplicateContribution(String),
    #[error("invalid contribution: {0}")]
    InvalidContribution(String),
}

impl PluginManifest {
    pub fn parse_json(bytes: &[u8]) -> Result<Self, ManifestError> {
        if bytes.len() > MAX_MANIFEST_BYTES {
            return Err(ManifestError::TooLarge {
                size: bytes.len(),
                limit: MAX_MANIFEST_BYTES,
            });
        }

        let raw: RawManifest = serde_json::from_slice(bytes)
            .map_err(|error| ManifestError::Json(error.to_string()))?;
        if raw.manifest_version != MANIFEST_VERSION {
            return Err(ManifestError::UnsupportedManifestVersion(
                raw.manifest_version,
            ));
        }
        if !valid_plugin_id(&raw.id) {
            return Err(ManifestError::InvalidPluginId(raw.id));
        }
        validate_text("name", &raw.name, 128)?;
        validate_text("description", &raw.description, 4096)?;
        parse_version(&raw.version)?;
        validate_api_version(&raw.api_version)?;

        if raw.capabilities.len() > MAX_CAPABILITIES {
            return Err(ManifestError::InvalidContribution(format!(
                "at most {MAX_CAPABILITIES} capabilities are allowed"
            )));
        }
        let mut requested_capabilities = std::collections::HashSet::<String>::new();
        let mut capabilities = Vec::with_capacity(raw.capabilities.len());
        for capability in raw.capabilities {
            if !requested_capabilities.insert(capability.clone()) {
                return Err(ManifestError::DuplicateCapability(capability));
            }
            capabilities.push(match capability.as_str() {
                "selected-files.read" => Capability::SelectedFilesRead,
                _ => return Err(ManifestError::UnknownCapability(capability)),
            });
        }

        validate_contributions(&raw.contributes)?;
        Ok(Self {
            manifest_version: raw.manifest_version,
            id: raw.id,
            name: raw.name,
            description: raw.description,
            version: raw.version,
            api_version: raw.api_version,
            capabilities,
            contributes: Contributions {
                commands: raw.contributes.commands,
                previews: raw.contributes.previews,
            },
        })
    }

    pub fn qualified_command_id(&self, local_id: &str) -> String {
        format!("{}:{local_id}", self.id)
    }

    pub fn qualified_preview_id(&self, local_id: &str) -> String {
        format!("{}:{local_id}", self.id)
    }
}

fn parse_version(value: &str) -> Result<semver::Version, ManifestError> {
    semver::Version::parse(value).map_err(|_| ManifestError::InvalidVersion(value.to_owned()))
}

fn validate_api_version(value: &str) -> Result<(), ManifestError> {
    let api = parse_version(value)?;
    let supported = parse_version(PLUGIN_API_VERSION).expect("static supported API version");
    if api.major != supported.major || api.minor != supported.minor {
        return Err(ManifestError::IncompatibleApi(value.to_owned()));
    }
    Ok(())
}

fn validate_text(label: &str, value: &str, max_len: usize) -> Result<(), ManifestError> {
    if value.trim().is_empty() || value.len() > max_len || value.contains('\0') {
        return Err(ManifestError::InvalidContribution(format!(
            "{label} must be non-empty and no longer than {max_len} bytes"
        )));
    }
    Ok(())
}

fn valid_plugin_id(value: &str) -> bool {
    let mut parts = value.split('.');
    let Some(first) = parts.next() else {
        return false;
    };
    let valid_part = |part: &str| {
        !part.is_empty()
            && part.len() <= 63
            && part.as_bytes()[0].is_ascii_alphanumeric()
            && part.as_bytes()[part.len() - 1].is_ascii_alphanumeric()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    };
    value.len() <= 128 && valid_part(first) && parts.all(valid_part) && value.contains('.')
}

fn validate_contributions(contributions: &RawContributions) -> Result<(), ManifestError> {
    if contributions.commands.is_empty() && contributions.previews.is_empty() {
        return Err(ManifestError::InvalidContribution(
            "at least one command or preview provider is required".to_owned(),
        ));
    }
    if contributions.commands.len() > MAX_COMMANDS {
        return Err(ManifestError::InvalidContribution(format!(
            "at most {MAX_COMMANDS} commands are allowed"
        )));
    }
    if contributions.previews.len() > MAX_PREVIEWS {
        return Err(ManifestError::InvalidContribution(format!(
            "at most {MAX_PREVIEWS} preview providers are allowed"
        )));
    }

    let mut ids = std::collections::HashSet::new();
    for command in &contributions.commands {
        validate_local_id(&command.id)?;
        if !ids.insert(command.id.as_str()) {
            return Err(ManifestError::DuplicateContribution(command.id.clone()));
        }
        validate_text("command title", &command.title, 128)?;
        validate_handler(&command.handler)?;
    }
    for preview in &contributions.previews {
        validate_local_id(&preview.id)?;
        if !ids.insert(preview.id.as_str()) {
            return Err(ManifestError::DuplicateContribution(preview.id.clone()));
        }
        validate_text("preview name", &preview.name, 128)?;
        validate_handler(&preview.handler)?;
        if preview.extensions.is_empty() || preview.extensions.len() > MAX_FILE_EXTENSIONS {
            return Err(ManifestError::InvalidContribution(format!(
                "preview {} must declare 1..={MAX_FILE_EXTENSIONS} extensions",
                preview.id
            )));
        }
        let mut extensions = std::collections::HashSet::new();
        for extension in &preview.extensions {
            if extension.is_empty()
                || extension.len() > 16
                || !extension
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
                || !extensions.insert(extension)
            {
                return Err(ManifestError::InvalidContribution(format!(
                    "invalid or duplicate extension for preview {}",
                    preview.id
                )));
            }
        }
    }
    Ok(())
}

fn validate_local_id(value: &str) -> Result<(), ManifestError> {
    if value.is_empty()
        || value.len() > 48
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        || !value.as_bytes()[0].is_ascii_lowercase()
        || value.ends_with('-')
    {
        return Err(ManifestError::InvalidContribution(format!(
            "invalid local id: {value}"
        )));
    }
    Ok(())
}

fn validate_handler(value: &str) -> Result<(), ManifestError> {
    if value.is_empty()
        || value.len() > 64
        || !value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
        })
        || !value.as_bytes()[0].is_ascii_lowercase()
    {
        return Err(ManifestError::InvalidContribution(format!(
            "invalid handler: {value}"
        )));
    }
    Ok(())
}
