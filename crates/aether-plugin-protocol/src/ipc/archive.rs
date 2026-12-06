//! 归档消息只传本次调用的 token 与有界字节，不传宿主路径。
use serde::{Deserialize, Serialize};

use super::{FileReadResult, MAX_FILE_CHUNK_BYTES, ProtocolError};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArchiveEntryKind {
    File,
    Directory,
    Symlink,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchiveEntry {
    pub token: String,
    pub name: String,
    pub kind: ArchiveEntryKind,
    pub size: u64,
    pub mode: u32,
    pub link_target: Option<String>,
}

impl ArchiveEntry {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        if !valid_token(&self.token)
            || self.name.is_empty()
            || self.name.len() > 4096
            || self.name.contains(['\0', '\\', ':'])
            || self
                .name
                .split('/')
                .any(|part| matches!(part, "" | "." | ".."))
            || self.link_target.as_ref().is_some_and(|target| {
                target.is_empty() || target.len() > 4096 || target.contains('\0')
            })
            || (self.kind == ArchiveEntryKind::Symlink) != self.link_target.is_some()
            || self.kind == ArchiveEntryKind::Directory && self.size != 0
        {
            return Err(invalid("invalid archive entry descriptor"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ArchiveReply {
    Entry { entry: Option<ArchiveEntry> },
    Read { chunk: FileReadResult },
    Finished,
    OutputAck { offset: u64 },
}

impl ArchiveReply {
    pub(super) fn validate(&self) -> Result<(), ProtocolError> {
        match self {
            Self::Entry { entry: Some(entry) } => entry.validate(),
            Self::Read { chunk } if chunk.bytes.len() > MAX_FILE_CHUNK_BYTES as usize => {
                Err(invalid("archive read exceeds 65536 bytes"))
            }
            _ => Ok(()),
        }
    }
}

pub(super) fn valid_token(token: &str) -> bool {
    !token.is_empty() && token.len() <= 128 && !token.contains('\0')
}

pub(super) fn invalid(message: &str) -> ProtocolError {
    ProtocolError::InvalidEnvelope(message.to_owned())
}
