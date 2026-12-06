use std::io::{self, Read, Write};

use super::{ArchiveEntry, ArchiveEntryKind, PluginError, failed, host, types::ReadChunk};

const CHUNK_BYTES: usize = 64 * 1024;

pub struct ArchiveWriter {
    state: WriterState,
}

impl ArchiveWriter {
    pub fn new(request_id: u64, output_token: &str) -> Result<Self, PluginError> {
        Ok(Self {
            state: WriterState::new(request_id, output_token)?,
        })
    }

    pub fn bytes_written(&self) -> u64 {
        self.state.offset
    }
}

impl Write for ArchiveWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.state
            .write_with(buffer, |request, token, offset, bytes| {
                host::append_output(request, token, offset, bytes)
            })
    }

    fn flush(&mut self) -> io::Result<()> {
        // 每块已有宿主确认；持久化与最终提交由 Core 完成。
        Ok(())
    }
}

pub(super) struct WriterState {
    request_id: u64,
    token: String,
    pub(super) offset: u64,
}

impl WriterState {
    pub(super) fn new(request_id: u64, token: &str) -> Result<Self, PluginError> {
        validate(request_id, token)?;
        Ok(Self {
            request_id,
            token: token.into(),
            offset: 0,
        })
    }

    pub(super) fn write_with(
        &mut self,
        bytes: &[u8],
        append: impl FnOnce(u64, &str, u64, &[u8]) -> Result<u64, PluginError>,
    ) -> io::Result<usize> {
        if bytes.is_empty() {
            return Ok(0);
        }
        let length = bytes.len().min(CHUNK_BYTES);
        let expected = self
            .offset
            .checked_add(length as u64)
            .ok_or_else(|| io::Error::other(failed("archive output offset overflow")))?;
        let acknowledged = append(self.request_id, &self.token, self.offset, &bytes[..length])
            .map_err(io::Error::other)?;
        if acknowledged != expected {
            return Err(io::Error::other(failed(
                "invalid archive output acknowledgement",
            )));
        }
        self.offset = acknowledged;
        Ok(length)
    }
}

pub struct EntryReader {
    state: ReaderState,
}

impl EntryReader {
    pub fn new(request_id: u64, entry: &ArchiveEntry) -> Result<Self, PluginError> {
        if entry.kind != ArchiveEntryKind::File {
            return Err(failed("only regular archive entries can be read"));
        }
        Ok(Self {
            state: ReaderState::new(request_id, &entry.token, entry.size)?,
        })
    }

    /// Finish only after every byte and EOF have been consumed by the encoder.
    pub fn finish(self) -> Result<(), PluginError> {
        if !self.state.complete() {
            return Err(failed("archive entry must be read to EOF before finishing"));
        }
        host::finish_entry(self.state.request_id, &self.state.token)
    }
}

impl Read for EntryReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.state.read_with(buffer, host::read_entry)
    }
}

pub(super) struct ReaderState {
    request_id: u64,
    token: String,
    size: u64,
    fetched: u64,
    delivered: u64,
    chunk: Vec<u8>,
    cursor: usize,
    eof: bool,
}

impl ReaderState {
    pub(super) fn new(request_id: u64, token: &str, size: u64) -> Result<Self, PluginError> {
        validate(request_id, token)?;
        Ok(Self {
            request_id,
            token: token.into(),
            size,
            fetched: 0,
            delivered: 0,
            chunk: Vec::new(),
            cursor: 0,
            eof: false,
        })
    }

    pub(super) fn complete(&self) -> bool {
        self.eof && self.delivered == self.size && self.cursor == self.chunk.len()
    }

    pub(super) fn read_with(
        &mut self,
        buffer: &mut [u8],
        fetch: impl FnOnce(u64, &str, u64, u32) -> Result<ReadChunk, PluginError>,
    ) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        if self.cursor == self.chunk.len() {
            if self.eof {
                return Ok(0);
            }
            let remaining = self.size - self.fetched;
            let maximum = remaining.clamp(1, CHUNK_BYTES as u64) as u32;
            let chunk = fetch(self.request_id, &self.token, self.fetched, maximum)
                .map_err(io::Error::other)?;
            if chunk.bytes.len() > maximum as usize
                || chunk.bytes.len() as u64 > remaining
                || (chunk.bytes.is_empty() && !chunk.end_of_file)
                || chunk.end_of_file && self.fetched + chunk.bytes.len() as u64 != self.size
            {
                return Err(io::Error::other(failed(
                    "invalid archive input chunk or size",
                )));
            }
            self.fetched += chunk.bytes.len() as u64;
            self.eof = chunk.end_of_file;
            self.chunk = chunk.bytes;
            self.cursor = 0;
        }
        let length = buffer.len().min(self.chunk.len() - self.cursor);
        buffer[..length].copy_from_slice(&self.chunk[self.cursor..self.cursor + length]);
        self.cursor += length;
        self.delivered += length as u64;
        Ok(length)
    }
}

fn validate(request: u64, token: &str) -> Result<(), PluginError> {
    if request == 0 || token.is_empty() || token.len() > 128 || token.contains('\0') {
        return Err(failed("invalid archive request or token"));
    }
    Ok(())
}
