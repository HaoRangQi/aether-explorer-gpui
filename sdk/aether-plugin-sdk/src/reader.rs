use std::io::{self, Read};

use crate::{ErrorCode, PluginError, SelectedFile, host, types::ReadChunk};

const CHUNK_BYTES: u32 = 64 * 1024;

/// A buffered, bounded reader for a file in the current selection snapshot.
pub struct SelectedFileReader {
    state: ReaderState,
}

impl SelectedFileReader {
    pub fn new(request_id: u64, file: &SelectedFile, max_bytes: u64) -> Result<Self, PluginError> {
        Ok(Self {
            state: ReaderState::new(request_id, file, max_bytes)?,
        })
    }

    /// Bytes delivered to the consumer, excluding buffered read-ahead.
    pub fn bytes_read(&self) -> u64 {
        self.state.delivered
    }
}

impl Read for SelectedFileReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.state.read_with(buffer, host::read_selected_file)
    }
}

/// Recover a typed host error after a parser returns an I/O error.
pub fn reader_error(error: io::Error) -> PluginError {
    let message = error.to_string();
    match error.into_inner() {
        Some(cause) => match cause.downcast::<PluginError>() {
            Ok(error) => *error,
            Err(error) => crate::failed(error.to_string()),
        },
        None => crate::failed(message),
    }
}

struct ReaderState {
    request_id: u64,
    token: String,
    max_bytes: u64,
    fetched: u64,
    delivered: u64,
    chunk: Vec<u8>,
    cursor: usize,
    eof: bool,
}

impl ReaderState {
    fn new(request_id: u64, file: &SelectedFile, max_bytes: u64) -> Result<Self, PluginError> {
        if max_bytes == 0 || file.size.is_some_and(|size| size > max_bytes) {
            return Err(limit_error(max_bytes));
        }
        Ok(Self {
            request_id,
            token: file.token.clone(),
            max_bytes,
            fetched: 0,
            delivered: 0,
            chunk: Vec::new(),
            cursor: 0,
            eof: false,
        })
    }

    fn read_with(
        &mut self,
        buffer: &mut [u8],
        mut read_chunk: impl FnMut(u64, &str, u64, u32) -> Result<ReadChunk, PluginError>,
    ) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        if self.cursor == self.chunk.len() {
            if self.eof {
                return Ok(0);
            }
            let remaining = self.max_bytes - self.fetched;
            if remaining == 0 {
                return Err(io::Error::other(limit_error(self.max_bytes)));
            }
            let maximum = remaining.min(u64::from(CHUNK_BYTES)) as u32;
            let chunk = read_chunk(self.request_id, &self.token, self.fetched, maximum)
                .map_err(io::Error::other)?;
            if chunk.bytes.len() > maximum as usize
                || (chunk.bytes.is_empty() && !chunk.end_of_file)
            {
                return Err(io::Error::other(crate::failed(
                    "invalid selected-file read chunk",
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

fn limit_error(max_bytes: u64) -> PluginError {
    PluginError {
        code: ErrorCode::ResourceLimit,
        message: format!("selected file exceeds the {max_bytes}-byte read limit"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(size: Option<u64>) -> SelectedFile {
        SelectedFile {
            token: "opaque-file".into(),
            display_name: "table.csv".into(),
            size,
        }
    }

    #[test]
    fn rejects_known_oversize_before_reading() {
        assert_eq!(
            SelectedFileReader::new(1, &file(Some(0)), 1)
                .unwrap()
                .bytes_read(),
            0
        );
        let error = SelectedFileReader::new(1, &file(Some(11)), 10)
            .err()
            .unwrap();
        assert!(matches!(error.code, ErrorCode::ResourceLimit));
    }

    #[test]
    fn buffers_host_chunks_and_tracks_consumed_bytes() {
        let mut reader = ReaderState::new(7, &file(Some(3)), 100_000).unwrap();
        let mut calls = 0;
        let mut source = |request, token: &str, offset, maximum| {
            calls += 1;
            assert_eq!(
                (request, token, offset, maximum),
                (7, "opaque-file", 0, CHUNK_BYTES)
            );
            Ok(ReadChunk {
                bytes: b"abc".to_vec(),
                end_of_file: true,
            })
        };
        let mut bytes = [0; 2];
        assert_eq!(reader.read_with(&mut bytes, &mut source).unwrap(), 2);
        assert_eq!(&bytes, b"ab");
        assert_eq!(reader.read_with(&mut bytes, &mut source).unwrap(), 1);
        assert_eq!(bytes[0], b'c');
        assert_eq!(reader.read_with(&mut bytes, &mut source).unwrap(), 0);
        assert_eq!(reader.delivered, 3);
        assert_eq!(calls, 1);
    }

    #[test]
    fn empty_buffer_never_reads_or_reports_eof() {
        let mut reader = ReaderState::new(1, &file(None), 10).unwrap();
        assert_eq!(
            reader
                .read_with(&mut [], |_, _, _, _| panic!("no read"))
                .unwrap(),
            0
        );
        assert!(!reader.eof);
    }

    #[test]
    fn unknown_size_cannot_read_beyond_explicit_budget() {
        let mut reader = ReaderState::new(1, &file(None), 3).unwrap();
        let mut buffer = [0; 10];
        assert_eq!(
            reader
                .read_with(&mut buffer, |_, _, offset, maximum| {
                    assert_eq!((offset, maximum), (0, 3));
                    Ok(ReadChunk {
                        bytes: b"abc".to_vec(),
                        end_of_file: false,
                    })
                })
                .unwrap(),
            3
        );
        let error = reader
            .read_with(&mut buffer, |_, _, _, _| panic!("budget exhausted"))
            .unwrap_err();
        assert!(matches!(reader_error(error).code, ErrorCode::ResourceLimit));
    }

    #[test]
    fn empty_non_eof_and_oversized_host_chunks_are_errors() {
        for chunk in [
            ReadChunk {
                bytes: vec![],
                end_of_file: false,
            },
            ReadChunk {
                bytes: vec![0; 11],
                end_of_file: true,
            },
        ] {
            let mut reader = ReaderState::new(1, &file(None), 10).unwrap();
            let error = reader
                .read_with(&mut [0; 2], |_, _, _, _| Ok(chunk.clone()))
                .unwrap_err();
            assert!(matches!(reader_error(error).code, ErrorCode::Failed));
        }
    }

    #[test]
    fn io_adapter_preserves_typed_cancellation() {
        let mut reader = ReaderState::new(1, &file(None), 10).unwrap();
        let error = reader
            .read_with(&mut [0; 2], |_, _, _, _| {
                Err(PluginError {
                    code: ErrorCode::Cancelled,
                    message: "cancelled by user".into(),
                })
            })
            .unwrap_err();
        let error = reader_error(error);
        assert!(matches!(error.code, ErrorCode::Cancelled));
        assert_eq!(error.message, "cancelled by user");
    }
}
