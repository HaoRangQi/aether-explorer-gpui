use std::io::{self, Cursor, Read};

use aether_plugin_sdk::{PluginError, TableUpdate, failed, reader_error};

use super::table::Table;

pub(super) fn parse<F: FnMut(TableUpdate) -> Result<(), PluginError>>(
    mut reader: impl Read,
    table: &mut Table<F>,
) -> Result<(), PluginError> {
    // 先规范起始 BOM，避免引号校验和 csv 的 BOM 识别依赖首次 Read 的分块。
    let mut prefix = Vec::new();
    reader
        .by_ref()
        .take(3)
        .read_to_end(&mut prefix)
        .map_err(reader_error)?;
    if prefix == b"\xef\xbb\xbf" {
        prefix.clear();
    }
    let mut csv = ::csv::ReaderBuilder::new().from_reader(StrictQuotes {
        inner: Cursor::new(prefix).chain(reader),
        state: QuoteState::Start,
    });
    let headers = csv.headers().map_err(|error| failed(error.to_string()))?;
    table.columns(headers.iter().map(str::to_owned).collect())?;
    for record in csv.records() {
        let record = record.map_err(|error| failed(error.to_string()))?;
        table.push(record.iter().map(str::to_owned).collect())?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum QuoteState {
    Start,
    Bare,
    Quoted,
    Closed,
}

// csv 负责解析记录；仅补充它默认宽容接受的引号语法校验。
struct StrictQuotes<R> {
    inner: R,
    state: QuoteState,
}

impl<R: Read> Read for StrictQuotes<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        let length = self.inner.read(buffer)?;
        if length == 0 && matches!(self.state, QuoteState::Quoted) {
            return Err(io::Error::other("CSV contains an unclosed quoted field"));
        }
        for &byte in &buffer[..length] {
            self.state = match (self.state, byte) {
                (QuoteState::Start, b'"') => QuoteState::Quoted,
                (QuoteState::Quoted, b'"') => QuoteState::Closed,
                (QuoteState::Closed, b'"') => QuoteState::Quoted,
                (QuoteState::Quoted, _) => QuoteState::Quoted,
                (_, b',' | b'\r' | b'\n') => QuoteState::Start,
                (QuoteState::Closed, _) | (QuoteState::Bare, b'"') => {
                    return Err(io::Error::other("CSV has invalid quote placement"));
                }
                _ => QuoteState::Bare,
            };
        }
        Ok(length)
    }
}
