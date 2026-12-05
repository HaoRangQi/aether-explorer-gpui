mod csv;
mod json;
mod table;

use std::io::{self, Read};

use aether_plugin_sdk::{ErrorCode, PluginError, TableUpdate, failed, reader_error};

pub(crate) const MAX_ROWS: usize = 10_000;
pub(crate) const MAX_CELL_BYTES: usize = 16 * 1024;
const MAX_COLUMNS: usize = 64;

pub(crate) fn parse(
    format: &str,
    reader: impl Read,
    title: &str,
    publish: impl FnMut(TableUpdate) -> Result<(), PluginError>,
) -> Result<(), PluginError> {
    let mut reader = TrackedReader {
        inner: reader,
        error: None,
    };
    let mut table = table::Table::new(title, publish);
    let parsed = match format {
        "csv" => csv::parse(&mut reader, &mut table),
        "json" => json::parse(&mut reader, &mut table),
        _ => Err(failed("supported file types are .csv and .json")),
    };
    if let Err(error) = parsed {
        return Err(reader.error.or(table.error).unwrap_or(error));
    }
    table.finish()
}

fn limited(message: impl Into<String>) -> PluginError {
    PluginError {
        code: ErrorCode::ResourceLimit,
        message: message.into(),
    }
}

struct TrackedReader<R> {
    inner: R,
    error: Option<PluginError>,
}

impl<R: Read> Read for TrackedReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buffer).map_err(|error| {
            let error = reader_error(error);
            self.error = Some(error.clone());
            io::Error::other(error)
        })
    }
}

#[cfg(test)]
mod tests;
