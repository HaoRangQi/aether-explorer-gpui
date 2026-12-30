use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod ai_codec;
pub mod behavior;
pub mod catalog;
pub mod collection;
pub mod declaration;
pub mod directory;
pub mod file_view;
pub mod ipc;
pub mod package;
mod relations;
pub mod selection;
pub use relations::{ContributionKind, ContributionRef, ZIP_ARCHIVE_SLOT};

pub const MANIFEST_VERSION: u32 = 2;
pub const PLUGIN_API_VERSION: &str = "0.1.0";
pub const ARCHIVE_PLUGIN_API_VERSION: &str = "0.2.0";
pub const SURFACE_PLUGIN_API_VERSION: &str = "0.3.0";
pub const BEHAVIOR_PLUGIN_API_VERSION: &str = "0.4.0";
pub const AI_CODEC_API_VERSION: &str = "0.5.0";
pub const REMOTE_BEHAVIOR_API_VERSION: &str = "0.6.0";
pub const RENAME_API_VERSION: &str = "0.7.0";
pub const MAX_RENAME_FILES: usize = 500;
pub const MAX_MANIFEST_BYTES: usize = 128 * 1024;
const MAX_COMMANDS: usize = 32;
const MAX_PREVIEWS: usize = 16;
const MAX_FILE_EXTENSIONS: usize = 16;
const MAX_CAPABILITIES: usize = 8;
const MAX_ARCHIVE_ENCODERS: usize = 4;
const MAX_RELATIONS: usize = 16;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Capability {
    #[serde(rename = "selected-files.read")]
    SelectedFilesRead,
    #[serde(rename = "archive-input.read")]
    ArchiveInputRead,
    #[serde(rename = "archive-output.write")]
    ArchiveOutputWrite,
    #[serde(rename = "ai.requests.adapt")]
    AiRequestsAdapt,
    #[serde(rename = "remote.names.filter")]
    RemoteNamesFilter,
    #[serde(rename = "rename.propose")]
    RenamePropose,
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
    pub contributes: Box<Contributions>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Contributions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_codec: Option<Box<ai_codec::Contribution>>,
    pub commands: Vec<CommandContribution>,
    pub previews: Vec<PreviewContribution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub archive_encoders: Vec<ArchiveEncoderContribution>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface_field: Option<Box<SurfaceFieldContribution>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub behaviors: Vec<behavior::Hook>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceFieldContribution {
    pub id: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommandContribution {
    pub id: String,
    pub title: String,
    pub handler: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replaces: Vec<ContributionRef>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PreviewContribution {
    pub id: String,
    pub name: String,
    pub extensions: Vec<String>,
    pub handler: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replaces: Vec<ContributionRef>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchiveEncoderContribution {
    pub id: String,
    pub name: String,
    pub handler: String,
    pub slot: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replaces: Vec<ContributionRef>,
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
    #[serde(default, deserialize_with = "present_vec")]
    conflicts: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawContributions {
    #[serde(default, deserialize_with = "present_codec")]
    ai_codec: Option<ai_codec::Contribution>,
    #[serde(default)]
    commands: Vec<RawCommandContribution>,
    #[serde(default)]
    previews: Vec<RawPreviewContribution>,
    #[serde(default, deserialize_with = "present_vec")]
    archive_encoders: Option<Vec<ArchiveEncoderContribution>>,
    #[serde(default, deserialize_with = "present_surface")]
    surface_field: Option<SurfaceFieldContribution>,
    #[serde(default, deserialize_with = "present_vec")]
    behaviors: Option<Vec<behavior::Hook>>,
}

fn present_surface<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<SurfaceFieldContribution>, D::Error> {
    SurfaceFieldContribution::deserialize(d).map(Some)
}

fn present_codec<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<ai_codec::Contribution>, D::Error> {
    ai_codec::Contribution::deserialize(d).map(Some)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawCommandContribution {
    id: String,
    title: String,
    handler: String,
    #[serde(default, deserialize_with = "present_vec")]
    replaces: Option<Vec<ContributionRef>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawPreviewContribution {
    id: String,
    name: String,
    extensions: Vec<String>,
    handler: String,
    #[serde(default, deserialize_with = "present_vec")]
    replaces: Option<Vec<ContributionRef>>,
}

fn present_vec<'de, D, T>(deserializer: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Vec::deserialize(deserializer).map(Some)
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
        if !matches!(raw.manifest_version, 1 | 2) {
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
        validate_api_version(raw.manifest_version, &raw.api_version)?;
        if raw.api_version == RENAME_API_VERSION
            && (raw.capabilities != ["rename.propose"]
                || raw.contributes.commands.is_empty()
                || !raw.contributes.previews.is_empty()
                || raw.contributes.archive_encoders.is_some())
        {
            return Err(ManifestError::InvalidContribution(
                "Rename commands require only rename.propose and cannot mix contributions".into(),
            ));
        }
        if (raw.api_version == SURFACE_PLUGIN_API_VERSION)
            != raw.contributes.surface_field.is_some()
            || matches!(
                raw.api_version.as_str(),
                BEHAVIOR_PLUGIN_API_VERSION | REMOTE_BEHAVIOR_API_VERSION
            ) != raw.contributes.behaviors.is_some()
            || (raw.api_version == AI_CODEC_API_VERSION) != raw.contributes.ai_codec.is_some()
        {
            return Err(ManifestError::IncompatibleApi(raw.api_version));
        }
        if let Some(field) = &raw.contributes.surface_field {
            validate_local_id(&field.id)?;
        }
        if let Some(codec) = &raw.contributes.ai_codec {
            validate_local_id(&codec.id)?;
            if raw.capabilities != ["ai.requests.adapt"]
                || !raw.contributes.commands.is_empty()
                || !raw.contributes.previews.is_empty()
                || raw.contributes.archive_encoders.is_some()
            {
                return Err(ManifestError::InvalidContribution(
                    "AI codecs require only ai.requests.adapt and cannot mix contributions".into(),
                ));
            }
        }
        if let Some(hooks) = &raw.contributes.behaviors {
            let mut targets = std::collections::HashSet::new();
            if hooks.is_empty()
                || hooks.iter().any(|hook| {
                    hook.target.api_version() != raw.api_version || !targets.insert(hook.target)
                })
            {
                return Err(ManifestError::InvalidContribution(
                    "expected unique behavior targets for this API version".into(),
                ));
            }
        }
        let valid_access = if raw.api_version == REMOTE_BEHAVIOR_API_VERSION {
            raw.capabilities == ["remote.names.filter"]
        } else {
            raw.capabilities.is_empty()
        };
        if (raw.contributes.surface_field.is_some() || raw.contributes.behaviors.is_some())
            && (!valid_access
                || !raw.contributes.commands.is_empty()
                || !raw.contributes.previews.is_empty()
                || raw.contributes.archive_encoders.is_some())
        {
            return Err(ManifestError::InvalidContribution(
                "isolated components cannot request file capabilities or other contributions"
                    .into(),
            ));
        }
        if raw.manifest_version == 1
            && (raw.conflicts.is_some()
                || raw.contributes.archive_encoders.is_some()
                || raw
                    .contributes
                    .commands
                    .iter()
                    .any(|item| item.replaces.is_some())
                || raw
                    .contributes
                    .previews
                    .iter()
                    .any(|item| item.replaces.is_some()))
        {
            return Err(ManifestError::InvalidContribution(
                "manifest version 1 does not support relations or archive encoders".into(),
            ));
        }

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
                "rename.propose" if raw.api_version == RENAME_API_VERSION => {
                    Capability::RenamePropose
                }
                "archive-input.read"
                    if raw.manifest_version == 2 && api_supports_archive(&raw.api_version) =>
                {
                    Capability::ArchiveInputRead
                }
                "archive-output.write"
                    if raw.manifest_version == 2 && api_supports_archive(&raw.api_version) =>
                {
                    Capability::ArchiveOutputWrite
                }
                "remote.names.filter" if raw.api_version == REMOTE_BEHAVIOR_API_VERSION => {
                    Capability::RemoteNamesFilter
                }
                "ai.requests.adapt" if raw.api_version == AI_CODEC_API_VERSION => {
                    Capability::AiRequestsAdapt
                }
                _ => return Err(ManifestError::UnknownCapability(capability)),
            });
        }

        validate_contributions(&raw.contributes)?;
        let conflicts = raw.conflicts.unwrap_or_default();
        validate_conflicts(&raw.id, &conflicts)?;
        let contributes = Contributions {
            ai_codec: raw.contributes.ai_codec.map(Box::new),
            behaviors: raw.contributes.behaviors.unwrap_or_default(),
            surface_field: raw.contributes.surface_field.map(Box::new),
            commands: raw
                .contributes
                .commands
                .into_iter()
                .map(|item| CommandContribution {
                    id: item.id,
                    title: item.title,
                    handler: item.handler,
                    replaces: item.replaces.unwrap_or_default(),
                })
                .collect(),
            previews: raw
                .contributes
                .previews
                .into_iter()
                .map(|item| PreviewContribution {
                    id: item.id,
                    name: item.name,
                    extensions: item.extensions,
                    handler: item.handler,
                    replaces: item.replaces.unwrap_or_default(),
                })
                .collect(),
            archive_encoders: raw.contributes.archive_encoders.unwrap_or_default(),
        };
        for (kind, id, replaces) in contributes
            .commands
            .iter()
            .map(|item| (ContributionKind::Command, &item.id, &item.replaces))
            .chain(
                contributes
                    .previews
                    .iter()
                    .map(|item| (ContributionKind::Preview, &item.id, &item.replaces)),
            )
            .chain(
                contributes
                    .archive_encoders
                    .iter()
                    .map(|item| (ContributionKind::ArchiveEncoder, &item.id, &item.replaces)),
            )
        {
            validate_replaces(&raw.id, kind, id, replaces)?;
        }
        if !contributes.archive_encoders.is_empty()
            && (!api_supports_archive(&raw.api_version)
                || !capabilities.contains(&Capability::ArchiveInputRead)
                || !capabilities.contains(&Capability::ArchiveOutputWrite))
        {
            return Err(ManifestError::InvalidContribution(
                "archive encoders require API 0.2 and both archive capabilities".into(),
            ));
        }
        Ok(Self {
            manifest_version: raw.manifest_version,
            id: raw.id,
            name: raw.name,
            description: raw.description,
            version: raw.version,
            api_version: raw.api_version,
            capabilities,
            contributes: Box::new(contributes),
            conflicts,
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

fn validate_api_version(manifest_version: u32, value: &str) -> Result<(), ManifestError> {
    if manifest_version == 2
        && matches!(
            value,
            SURFACE_PLUGIN_API_VERSION
                | BEHAVIOR_PLUGIN_API_VERSION
                | AI_CODEC_API_VERSION
                | REMOTE_BEHAVIOR_API_VERSION
                | RENAME_API_VERSION
        )
    {
        return Ok(());
    }
    let api = parse_version(value)?;
    if api.major != 0 || (api.minor != 1 && !(manifest_version == 2 && api.minor == 2)) {
        return Err(ManifestError::IncompatibleApi(value.to_owned()));
    }
    Ok(())
}

fn api_supports_archive(value: &str) -> bool {
    semver::Version::parse(value).is_ok_and(|version| version.major == 0 && version.minor == 2)
}

fn validate_text(label: &str, value: &str, max_len: usize) -> Result<(), ManifestError> {
    if value.trim().is_empty() || value.len() > max_len || value.contains('\0') {
        return Err(ManifestError::InvalidContribution(format!(
            "{label} must be non-empty and no longer than {max_len} bytes"
        )));
    }
    Ok(())
}

pub fn valid_extension(value: &str) -> bool {
    (1..=16).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

pub fn valid_plugin_id(value: &str) -> bool {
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
    if contributions.surface_field.is_some()
        || contributions.behaviors.is_some()
        || contributions.ai_codec.is_some()
    {
        return Ok(());
    }
    if contributions.commands.is_empty()
        && contributions.previews.is_empty()
        && contributions
            .archive_encoders
            .as_ref()
            .is_none_or(Vec::is_empty)
    {
        return Err(ManifestError::InvalidContribution(
            "at least one command, preview provider or archive encoder is required".to_owned(),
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
    if contributions
        .archive_encoders
        .as_ref()
        .is_some_and(|items| items.len() > MAX_ARCHIVE_ENCODERS)
    {
        return Err(ManifestError::InvalidContribution(format!(
            "at most {MAX_ARCHIVE_ENCODERS} archive encoders are allowed"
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
            if !valid_extension(extension) || !extensions.insert(extension) {
                return Err(ManifestError::InvalidContribution(format!(
                    "invalid or duplicate extension for preview {}",
                    preview.id
                )));
            }
        }
    }
    for encoder in contributions.archive_encoders.iter().flatten() {
        validate_local_id(&encoder.id)?;
        if !ids.insert(encoder.id.as_str()) {
            return Err(ManifestError::DuplicateContribution(encoder.id.clone()));
        }
        validate_text("archive encoder name", &encoder.name, 128)?;
        validate_handler(&encoder.handler)?;
        if encoder.slot != ZIP_ARCHIVE_SLOT {
            return Err(ManifestError::InvalidContribution(format!(
                "unknown archive slot: {}",
                encoder.slot
            )));
        }
    }
    Ok(())
}

fn validate_conflicts(plugin_id: &str, conflicts: &[String]) -> Result<(), ManifestError> {
    let mut ids = std::collections::HashSet::new();
    if conflicts.len() > MAX_RELATIONS
        || conflicts
            .iter()
            .any(|id| id == plugin_id || !valid_plugin_id(id) || !ids.insert(id))
    {
        return Err(ManifestError::InvalidContribution(
            "conflicts require at most 16 unique other plugin IDs".into(),
        ));
    }
    Ok(())
}

fn validate_replaces(
    plugin_id: &str,
    kind: ContributionKind,
    id: &str,
    replaces: &[ContributionRef],
) -> Result<(), ManifestError> {
    if replaces.len() > MAX_RELATIONS {
        return Err(ManifestError::InvalidContribution(
            "at most 16 replacement targets are allowed per contribution".into(),
        ));
    }
    let mut targets = std::collections::HashSet::new();
    for target in replaces {
        target.validate()?;
        if target.kind != kind
            || (target.plugin_id == plugin_id && target.contribution_id == id)
            || !targets.insert(target)
        {
            return Err(ManifestError::InvalidContribution(
                "replacement targets must be unique, same-kind and not self".into(),
            ));
        }
    }
    Ok(())
}

pub fn validate_local_id(value: &str) -> Result<(), ManifestError> {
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
