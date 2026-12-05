use std::io::{BufRead, Read, Write};

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const IPC_PROTOCOL_VERSION: u32 = 1;
pub const MAX_IPC_FRAME_BYTES: usize = 1024 * 1024;
pub const MAX_FILE_CHUNK_BYTES: u32 = 64 * 1024;
pub const MAX_TABLE_ROWS_PER_UPDATE: usize = 128;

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
    Hello {
        plugin_id: String,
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
    Ready,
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
        match self {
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
