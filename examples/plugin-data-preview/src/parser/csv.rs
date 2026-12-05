use std::io::{self, Read};

use aether_plugin_sdk::{PluginError, TableUpdate, failed};

use super::table::Table;

pub(super) fn parse<F: FnMut(TableUpdate) -> Result<(), PluginError>>(
    reader: impl Read,
    table: &mut Table<F>,
) -> Result<(), PluginError> {
    let mut csv = ::csv::ReaderBuilder::new().from_reader(StrictQuotes {
        inner: reader,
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
