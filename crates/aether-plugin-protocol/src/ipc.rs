use std::io::{BufRead, Read, Write};

use serde::{Deserialize, Serialize};
use thiserror::Error;

mod archive;
pub use archive::{ArchiveEntry, ArchiveEntryKind, ArchiveReply};

pub const IPC_PROTOCOL_VERSION: u32 = 2;
pub const MAX_IPC_FRAME_BYTES: usize = 1024 * 1024;
pub const MAX_FILE_CHUNK_BYTES: u32 = 64 * 1024;
pub const MAX_TABLE_ROWS_PER_UPDATE: usize = 128;

pub const SURFACE_AXIS: usize = 97;
pub const SURFACE_VALUES: usize = SURFACE_AXIS * SURFACE_AXIS * 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurfaceSpec {
    pub width: u32,
    pub height: u32,
    pub radius: u32,
    pub range: u32,
    pub scale: u32,
}

impl SurfaceSpec {
    // 宽高按采样像素计。其余参数使用百万分之一单位，与绘制缓存键一致。
    pub fn valid(self) -> bool {
        (500_000..=2_000_000).contains(&self.scale)
            && u64::from(self.width) * u64::from(self.height) <= 1_000_000
            && u64::from(self.width.min(self.height)) * 1_000_000 >= 2 * u64::from(self.scale)
            && u64::from(self.radius) * 2 * u64::from(self.scale)
                <= u64::from(self.width.min(self.height)) * 1_000_000_000_000
                    + u64::from(self.scale)
            && self.range <= 1_000_000
    }

    // 两端对齐实际像素中心，加密边缘。单像素轴的所有节点重合。
    pub fn axis(self, pixels: u32) -> [f64; SURFACE_AXIS] {
        let scale = f64::from(self.scale) / 1e6;
        let first = 0.5 / scale;
        let size = f64::from(pixels) / scale;
        let half = (size * 0.5 - first).max(0.0);
        let a = 8.0_f64.min(half / 3.0);
        let b = 48.0_f64.min(half * 2.0 / 3.0);
        std::array::from_fn(|index| {
            let n = index.min(SURFACE_AXIS - 1 - index);
            let start = [0.0, a, b][(n / 16).min(2)];
            let end = [a, b, half][(n / 16).min(2)];
            let t = (n - 16 * (n / 16).min(2)) as f64 / 16.0;
            let pos = first + start + t * (end - start);
            if index <= SURFACE_AXIS / 2 {
                pos
            } else {
                size - pos
            }
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Envelope {
    pub protocol_version: u32,
    pub instance_id: String,
    pub epoch: u64,
    pub sequence: u64,
    pub message: IpcMessage,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "direction", content = "payload", rename_all = "snake_case")]
pub enum IpcMessage {
    Host(HostRequest),
    Plugin(PluginEvent),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum HostRequest {
    InvokeRemoteVisibility {
        request_id: u64,
        names: Vec<String>,
        input: Vec<bool>,
        output: Option<Vec<bool>>,
    },
    AiCodecBegin {
        request_id: u64,
        provider: crate::ai_codec::Provider,
        operation: crate::ai_codec::Operation,
    },
    AiCodecChunk {
        request_id: u64,
        offset: u32,
        bytes: Vec<u8>,
    },
    AiCodecFinish {
        request_id: u64,
    },
    InvokeBehavior {
        request_id: u64,
        dark: bool,
        input: crate::behavior::Value,
        output: Option<crate::behavior::Value>,
    },
    InvokeSurface {
        request_id: u64,
        spec: SurfaceSpec,
    },
    Hello {
        plugin_id: String,
    },
    HelloApi {
        plugin_id: String,
        api_version: String,
    },
    InvokeArchive {
        request_id: u64,
        handler: String,
        output_token: String,
    },
    ArchiveReply {
        request_id: u64,
        reply: ArchiveReply,
    },
    ArchiveError {
        request_id: u64,
        code: PluginErrorCode,
        message: String,
    },
    InvokeCommand {
        request_id: u64,
        handler: String,
        input: CommandInput,
    },
    FileReadResult {
        request_id: u64,
        result: FileReadResult,
    },
    FileReadError {
        request_id: u64,
        code: PluginErrorCode,
        message: String,
    },
    Cancel {
        request_id: u64,
    },
    Shutdown,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum PluginEvent {
    RenameProposals {
        request_id: u64,
        changes: Vec<RenameCandidate>,
    },
    RemoteVisibility {
        request_id: u64,
        forward: bool,
        visible: Vec<bool>,
    },
    AiCodecChunk {
        request_id: u64,
        offset: u32,
        bytes: Vec<u8>,
        complete: bool,
    },
    AiCodecError {
        request_id: u64,
        message: String,
    },
    Ready,
    Behavior {
        request_id: u64,
        forward: bool,
        value: crate::behavior::Value,
    },
    Surface {
        request_id: u64,
        values: Vec<i16>,
    },
    ArchiveNextEntry {
        request_id: u64,
    },
    ArchiveReadEntry {
        request_id: u64,
        entry_token: String,
        offset: u64,
        max_bytes: u32,
    },
    ArchiveFinishEntry {
        request_id: u64,
        entry_token: String,
    },
    ArchiveAppend {
        request_id: u64,
        output_token: String,
        offset: u64,
        bytes: Vec<u8>,
    },
    ReadSelectedFile {
        request_id: u64,
        file_token: String,
        offset: u64,
        max_bytes: u32,
    },
    Progress {
        request_id: u64,
        phase: String,
        completed: u64,
        total: Option<u64>,
    },
    TableUpdate(TableUpdate),
    Completed {
        request_id: u64,
    },
    Failed {
        request_id: u64,
        code: PluginErrorCode,
        message: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommandInput {
    pub pane_id: String,
    pub request_generation: u64,
    pub selected_files: Vec<SelectedFile>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SelectedFile {
    pub file_token: String,
    pub display_name: String,
    pub size: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RenameCandidate {
    pub file_token: String,
    pub new_name: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FileReadResult {
    pub bytes: Vec<u8>,
    pub end_of_file: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginErrorCode {
    Cancelled,
    PermissionDenied,
    FileChanged,
    FileUnavailable,
    ResourceLimit,
    Failed,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableUpdate {
    pub title: String,
    pub columns: Vec<TableColumn>,
    pub offset: u64,
    pub rows: Vec<TableRow>,
    pub complete: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableColumn {
    pub id: String,
    pub title: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableRow {
    pub id: String,
    pub cells: Vec<String>,
}

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("IPC frame is {size} bytes; maximum is {limit} bytes")]
    TooLarge { size: usize, limit: usize },
    #[error("IPC frame is missing its newline delimiter")]
    MissingDelimiter,
    #[error("IPC frame contains invalid JSON: {0}")]
    Json(String),
    #[error("unsupported IPC version {0}")]
    UnsupportedVersion(u32),
    #[error("invalid IPC envelope: {0}")]
    InvalidEnvelope(String),
    #[error("IPC transport failed: {0}")]
    Io(#[from] std::io::Error),
}

impl Envelope {
    fn validate(&self) -> Result<(), ProtocolError> {
        if self.protocol_version != IPC_PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(self.protocol_version));
        }
        if self.instance_id.is_empty()
            || self.instance_id.len() > 64
            || !self
                .instance_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err(ProtocolError::InvalidEnvelope(
                "invalid instance id".to_owned(),
            ));
        }
        if self.epoch == 0 || self.sequence == 0 {
            return Err(ProtocolError::InvalidEnvelope(
                "epoch and sequence must be positive".to_owned(),
            ));
        }
        self.message.validate()
    }
}

impl IpcMessage {
    fn validate(&self) -> Result<(), ProtocolError> {
        use crate::behavior::{MAX_REMOTE_NAME_BYTES, MAX_REMOTE_NAMES};
        match self {
            Self::Plugin(PluginEvent::RenameProposals {
                request_id,
                changes,
            }) => {
                let mut tokens = std::collections::HashSet::new();
                if *request_id == 0
                    || !(1..=crate::MAX_RENAME_FILES).contains(&changes.len())
                    || changes.iter().any(|c| {
                        !archive::valid_token(&c.file_token)
                            || !tokens.insert(&c.file_token)
                            || !(1..=255).contains(&c.new_name.len())
                    })
                {
                    return Err(ProtocolError::InvalidEnvelope(
                        "Invalid rename candidate list".into(),
                    ));
                }
                Ok(())
            }
            Self::Host(HostRequest::InvokeRemoteVisibility {
                request_id,
                names,
                input,
                output,
            }) if *request_id == 0
                || names.is_empty()
                || names.len() > MAX_REMOTE_NAMES
                || names.len() != input.len()
                || output
                    .as_ref()
                    .is_some_and(|mask| mask.len() != names.len())
                || names.iter().any(|n| {
                    matches!(n.as_str(), "" | "." | "..") || n.contains(['/', '\0', '\r', '\n'])
                })
                || names.iter().map(String::len).sum::<usize>() > MAX_REMOTE_NAME_BYTES =>
            {
                Err(archive::invalid("invalid remote name batch"))
            }
            Self::Plugin(PluginEvent::RemoteVisibility {
                request_id,
                visible,
                ..
            }) if *request_id == 0 || visible.is_empty() || visible.len() > MAX_REMOTE_NAMES => {
                Err(archive::invalid("invalid remote visibility mask"))
            }
            Self::Host(
                HostRequest::AiCodecBegin { request_id, .. }
                | HostRequest::AiCodecFinish { request_id },
            ) if *request_id == 0 => Err(archive::invalid("invalid AI codec request")),
            Self::Host(HostRequest::AiCodecChunk {
                request_id,
                offset,
                bytes,
            })
            | Self::Plugin(PluginEvent::AiCodecChunk {
                request_id,
                offset,
                bytes,
                ..
            }) if *request_id == 0
                || bytes.len() > crate::ai_codec::CODEC_CHUNK_BYTES
                || *offset as usize + bytes.len() > crate::ai_codec::MAX_CODEC_BYTES =>
            {
                Err(archive::invalid("invalid AI codec chunk"))
            }
            Self::Plugin(PluginEvent::AiCodecError {
                request_id,
                message,
            }) if *request_id == 0 || message.is_empty() || message.len() > 4096 => {
                Err(archive::invalid("invalid AI codec error"))
            }
            Self::Host(HostRequest::InvokeBehavior {
                request_id,
                input,
                output,
                ..
            }) if *request_id == 0
                || !input.valid()
                || output.is_some_and(|v| !v.valid() || v.target() != input.target()) =>
            {
                Err(archive::invalid("invalid behavior invocation"))
            }
            Self::Plugin(PluginEvent::Behavior {
                request_id, value, ..
            }) if *request_id == 0 || !value.valid() => {
                Err(archive::invalid("invalid behavior result"))
            }
            Self::Host(HostRequest::InvokeSurface { request_id, spec })
                if *request_id == 0 || !spec.valid() =>
            {
                Err(archive::invalid("invalid surface geometry"))
            }
            Self::Plugin(PluginEvent::Surface { request_id, values })
                if *request_id == 0
                    || values.len() != SURFACE_VALUES
                    || values.iter().skip(2).step_by(3).any(|v| *v < 0) =>
            {
                Err(archive::invalid("invalid surface grid"))
            }
            Self::Host(HostRequest::ArchiveReply { reply, .. }) => reply.validate(),
            Self::Host(HostRequest::HelloApi {
                plugin_id,
                api_version,
            }) if plugin_id.is_empty()
                || plugin_id.len() > 128
                || (api_version != crate::SURFACE_PLUGIN_API_VERSION
                    && api_version != crate::BEHAVIOR_PLUGIN_API_VERSION
                    && api_version != crate::AI_CODEC_API_VERSION
                    && api_version != crate::REMOTE_BEHAVIOR_API_VERSION
                    && api_version != crate::RENAME_API_VERSION
                    && !semver::Version::parse(api_version).is_ok_and(|version| {
                        version.major == 0 && matches!(version.minor, 1 | 2)
                    })) =>
            {
                Err(archive::invalid("unsupported plugin API handshake"))
            }
            Self::Host(HostRequest::InvokeArchive {
                output_token,
                handler,
                ..
            }) if !archive::valid_token(output_token)
                || handler.is_empty()
                || handler.len() > 64 =>
            {
                Err(archive::invalid("invalid archive invocation"))
            }
            Self::Host(HostRequest::ArchiveError { message, .. }) if message.len() > 4096 => {
                Err(archive::invalid("archive error exceeds 4096 bytes"))
            }
            Self::Plugin(PluginEvent::ArchiveReadEntry {
                entry_token,
                max_bytes,
                ..
            }) if !archive::valid_token(entry_token)
                || *max_bytes == 0
                || *max_bytes > MAX_FILE_CHUNK_BYTES =>
            {
                Err(archive::invalid("invalid archive read range or token"))
            }
            Self::Plugin(PluginEvent::ArchiveFinishEntry { entry_token, .. })
                if !archive::valid_token(entry_token) =>
            {
                Err(archive::invalid("invalid archive entry token"))
            }
            Self::Plugin(PluginEvent::ArchiveAppend {
                output_token,
                bytes,
                ..
            }) if !archive::valid_token(output_token)
                || bytes.is_empty()
                || bytes.len() > MAX_FILE_CHUNK_BYTES as usize =>
            {
                Err(archive::invalid("invalid archive output token or chunk"))
            }
            Self::Host(HostRequest::FileReadResult { result, .. })
                if result.bytes.len() > MAX_FILE_CHUNK_BYTES as usize =>
            {
                Err(ProtocolError::InvalidEnvelope(format!(
                    "file read result exceeds {MAX_FILE_CHUNK_BYTES} bytes"
                )))
            }
            Self::Plugin(PluginEvent::ReadSelectedFile {
                file_token,
                max_bytes,
                ..
            }) if file_token.is_empty()
                || file_token.len() > 128
                || *max_bytes == 0
                || *max_bytes > MAX_FILE_CHUNK_BYTES =>
            {
                Err(ProtocolError::InvalidEnvelope(
                    "selected-file read request has an invalid token or byte limit".to_owned(),
                ))
            }
            Self::Plugin(PluginEvent::Progress {
                phase,
                completed,
                total,
                ..
            }) if phase.trim().is_empty()
                || phase.len() > 128
                || total.is_some_and(|total| *completed > total) =>
            {
                Err(ProtocolError::InvalidEnvelope(
                    "progress fields are invalid".to_owned(),
                ))
            }
            Self::Plugin(PluginEvent::Failed { message, .. }) if message.len() > 4096 => {
                Err(ProtocolError::InvalidEnvelope(
                    "plugin error message exceeds 4096 bytes".to_owned(),
                ))
            }
            Self::Plugin(PluginEvent::TableUpdate(table)) if !table.is_valid() => {
                Err(ProtocolError::InvalidEnvelope(
                    "table update exceeds its row or cell bounds".to_owned(),
                ))
            }
            _ => Ok(()),
        }
    }
}

impl TableUpdate {
    fn is_valid(&self) -> bool {
        !self.title.is_empty()
            && self.title.len() <= 256
            && !self.columns.is_empty()
            && self.columns.len() <= 64
            && self.rows.len() <= MAX_TABLE_ROWS_PER_UPDATE
            && self.columns.iter().all(|column| {
                !column.id.is_empty()
                    && column.id.len() <= 64
                    && !column.title.is_empty()
                    && column.title.len() <= 128
            })
            && self.rows.iter().all(|row| {
                !row.id.is_empty()
                    && row.id.len() <= 128
                    && row.cells.len() == self.columns.len()
                    && row.cells.iter().all(|cell| cell.len() <= 16 * 1024)
            })
    }
}

pub fn encode_frame(envelope: &Envelope) -> Result<Vec<u8>, ProtocolError> {
    envelope.validate()?;
    let mut bytes =
        serde_json::to_vec(envelope).map_err(|error| ProtocolError::Json(error.to_string()))?;
    if bytes.len() + 1 > MAX_IPC_FRAME_BYTES {
        return Err(ProtocolError::TooLarge {
            size: bytes.len() + 1,
            limit: MAX_IPC_FRAME_BYTES,
        });
    }
    bytes.push(b'\n');
    Ok(bytes)
}

pub fn decode_frame(frame: &[u8]) -> Result<Envelope, ProtocolError> {
    if frame.len() > MAX_IPC_FRAME_BYTES {
        return Err(ProtocolError::TooLarge {
            size: frame.len(),
            limit: MAX_IPC_FRAME_BYTES,
        });
    }
    if frame.last() != Some(&b'\n') {
        return Err(ProtocolError::MissingDelimiter);
    }
    let envelope: Envelope =
        serde_json::from_slice(frame).map_err(|error| ProtocolError::Json(error.to_string()))?;
    envelope.validate()?;
    Ok(envelope)
}

pub fn read_frame(reader: &mut impl BufRead) -> Result<Option<Envelope>, ProtocolError> {
    let mut frame = Vec::new();
    let read = reader
        .take((MAX_IPC_FRAME_BYTES + 1) as u64)
        .read_until(b'\n', &mut frame)?;
    if read == 0 {
        return Ok(None);
    }
    if frame.len() > MAX_IPC_FRAME_BYTES {
        return Err(ProtocolError::TooLarge {
            size: frame.len(),
            limit: MAX_IPC_FRAME_BYTES,
        });
    }
    decode_frame(&frame).map(Some)
}

pub fn write_frame(writer: &mut impl Write, envelope: &Envelope) -> Result<(), ProtocolError> {
    writer.write_all(&encode_frame(envelope)?)?;
    writer.flush()?;
    Ok(())
}
