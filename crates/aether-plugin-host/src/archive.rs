//! API 0.2 bindings retain the API 0.1 execution and transport owner.
use super::{HostState, aether as v01};
use aether_plugin_protocol::ipc::{
    ArchiveEntryKind, ArchiveReply, HostRequest, MAX_FILE_CHUNK_BYTES, PluginErrorCode, PluginEvent,
};

wasmtime::component::bindgen!({
    path: "../aether-plugin-protocol/wit-v02",
    world: "archive-plugin",
});

use self::aether::plugin::types as types02;

pub(super) fn error(code: PluginErrorCode, message: impl Into<String>) -> types02::PluginError {
    types02::PluginError {
        code: match code {
            PluginErrorCode::Cancelled => types02::ErrorCode::Cancelled,
            PluginErrorCode::PermissionDenied => types02::ErrorCode::PermissionDenied,
            PluginErrorCode::FileChanged => types02::ErrorCode::FileChanged,
            PluginErrorCode::FileUnavailable => types02::ErrorCode::FileUnavailable,
            PluginErrorCode::ResourceLimit => types02::ErrorCode::ResourceLimit,
            PluginErrorCode::Failed => types02::ErrorCode::Failed,
        },
        message: message.into(),
    }
}

fn convert_error(error01: v01::plugin::types::PluginError) -> types02::PluginError {
    use v01::plugin::types::ErrorCode;
    error(
        match error01.code {
            ErrorCode::Cancelled => PluginErrorCode::Cancelled,
            ErrorCode::PermissionDenied => PluginErrorCode::PermissionDenied,
            ErrorCode::FileChanged => PluginErrorCode::FileChanged,
            ErrorCode::FileUnavailable => PluginErrorCode::FileUnavailable,
            ErrorCode::ResourceLimit => PluginErrorCode::ResourceLimit,
            ErrorCode::Failed => PluginErrorCode::Failed,
        },
        error01.message,
    )
}

impl HostState {
    fn archive_exchange(
        &mut self,
        request: u64,
        event: PluginEvent,
    ) -> Result<ArchiveReply, types02::PluginError> {
        if self.active_request != Some(request) || self.archive_output.is_none() {
            return Err(error(
                PluginErrorCode::PermissionDenied,
                "no active archive invocation",
            ));
        }
        self.send(event)
            .map_err(|err| error(PluginErrorCode::Failed, err.to_string()))?;
        match self
            .receive()
            .map_err(|err| error(PluginErrorCode::Failed, err.to_string()))?
        {
            HostRequest::ArchiveReply { request_id, reply } if request_id == request => Ok(reply),
            HostRequest::ArchiveError {
                request_id,
                code,
                message,
            } if request_id == request => Err(error(code, message)),
            HostRequest::Cancel { request_id } if request_id == request => {
                Err(error(PluginErrorCode::Cancelled, "archive cancelled"))
            }
            _ => Err(error(
                PluginErrorCode::Failed,
                "unexpected archive broker response",
            )),
        }
    }
}

impl self::aether::plugin::types::Host for HostState {}

impl self::aether::plugin::host::Host for HostState {
    fn read_selected_file(
        &mut self,
        request_id: u64,
        file_token: String,
        offset: u64,
        max_bytes: u32,
    ) -> Result<types02::ReadChunk, types02::PluginError> {
        <Self as v01::plugin::host::Host>::read_selected_file(
            self, request_id, file_token, offset, max_bytes,
        )
        .map(|chunk| types02::ReadChunk {
            bytes: chunk.bytes,
            end_of_file: chunk.end_of_file,
        })
        .map_err(convert_error)
    }

    fn publish_progress(
        &mut self,
        progress: types02::Progress,
    ) -> Result<(), types02::PluginError> {
        <Self as v01::plugin::host::Host>::publish_progress(
            self,
            v01::plugin::types::Progress {
                request_id: progress.request_id,
                phase: progress.phase,
                completed: progress.completed,
                total: progress.total,
            },
        )
        .map_err(convert_error)
    }

    fn publish_table(
        &mut self,
        request_id: u64,
        update: types02::TableUpdate,
    ) -> Result<(), types02::PluginError> {
        <Self as v01::plugin::host::Host>::publish_table(
            self,
            request_id,
            v01::plugin::types::TableUpdate {
                title: update.title,
                offset: update.offset,
                complete: update.complete,
                columns: update
                    .columns
                    .into_iter()
                    .map(|column| v01::plugin::types::TableColumn {
                        id: column.id,
                        title: column.title,
                    })
                    .collect(),
                rows: update
                    .rows
                    .into_iter()
                    .map(|row| v01::plugin::types::TableRow {
                        id: row.id,
                        cells: row.cells,
                    })
                    .collect(),
            },
        )
        .map_err(convert_error)
    }

    fn next_entry(
        &mut self,
        request_id: u64,
    ) -> Result<Option<types02::ArchiveEntry>, types02::PluginError> {
        match self.archive_exchange(request_id, PluginEvent::ArchiveNextEntry { request_id })? {
            ArchiveReply::Entry { entry } => Ok(entry.map(|entry| types02::ArchiveEntry {
                token: entry.token,
                name: entry.name,
                size: entry.size,
                mode: entry.mode,
                link_target: entry.link_target,
                kind: match entry.kind {
                    ArchiveEntryKind::File => types02::ArchiveEntryKind::File,
                    ArchiveEntryKind::Directory => types02::ArchiveEntryKind::Directory,
                    ArchiveEntryKind::Symlink => types02::ArchiveEntryKind::Symlink,
                },
            })),
            _ => Err(error(
                PluginErrorCode::Failed,
                "expected archive entry descriptor",
            )),
        }
    }

    fn read_entry(
        &mut self,
        request_id: u64,
        entry_token: String,
        offset: u64,
        max_bytes: u32,
    ) -> Result<types02::ReadChunk, types02::PluginError> {
        if max_bytes == 0 || max_bytes > MAX_FILE_CHUNK_BYTES {
            return Err(error(
                PluginErrorCode::ResourceLimit,
                "invalid archive read size",
            ));
        }
        match self.archive_exchange(
            request_id,
            PluginEvent::ArchiveReadEntry {
                request_id,
                entry_token,
                offset,
                max_bytes,
            },
        )? {
            ArchiveReply::Read { chunk } if chunk.bytes.len() <= max_bytes as usize => {
                Ok(types02::ReadChunk {
                    bytes: chunk.bytes,
                    end_of_file: chunk.end_of_file,
                })
            }
            _ => Err(error(
                PluginErrorCode::Failed,
                "expected bounded archive entry bytes",
            )),
        }
    }

    fn finish_entry(
        &mut self,
        request_id: u64,
        entry_token: String,
    ) -> Result<(), types02::PluginError> {
        match self.archive_exchange(
            request_id,
            PluginEvent::ArchiveFinishEntry {
                request_id,
                entry_token,
            },
        )? {
            ArchiveReply::Finished => Ok(()),
            _ => Err(error(
                PluginErrorCode::Failed,
                "expected finished entry acknowledgement",
            )),
        }
    }

    fn append_output(
        &mut self,
        request_id: u64,
        output_token: String,
        offset: u64,
        bytes: Vec<u8>,
    ) -> Result<u64, types02::PluginError> {
        if self.archive_output.as_deref() != Some(output_token.as_str()) {
            return Err(error(
                PluginErrorCode::PermissionDenied,
                "archive output token is out of scope",
            ));
        }
        match self.archive_exchange(
            request_id,
            PluginEvent::ArchiveAppend {
                request_id,
                output_token,
                offset,
                bytes,
            },
        )? {
            ArchiveReply::OutputAck { offset } => Ok(offset),
            _ => Err(error(
                PluginErrorCode::Failed,
                "expected archive output acknowledgement",
            )),
        }
    }
}
