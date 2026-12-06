use aether_plugin_sdk::{PluginError, TableColumn, TableRow, TableUpdate};

use super::limited;

const BATCH_TEXT_BYTES: usize = 96 * 1024;
const TABLE_TEXT_BYTES: usize = 8 * 1024 * 1024;

pub(super) struct Table<F> {
    rows: Vec<TableRow>,
    offset: u64,
    batch_bytes: usize,
    total_bytes: usize,
    publish: F,
}

impl<F: FnMut(TableUpdate) -> Result<(), PluginError>> Table<F> {
    pub(super) fn new(publish: F) -> Self {
        Self {
            rows: Vec::new(),
            offset: 0,
            batch_bytes: 0,
            total_bytes: 0,
            publish,
        }
    }

    pub(super) fn push(&mut self, index: usize, cells: Vec<String>) -> Result<(), PluginError> {
        if cells.iter().any(|cell| cell.len() > 16 * 1024) {
            return Err(limited("image information cell exceeds 16384 UTF-8 bytes"));
        }
        let bytes = cells.iter().map(String::len).sum::<usize>();
        if self.total_bytes + bytes > TABLE_TEXT_BYTES {
            return Err(limited(
                "image information exceeds the 8 MiB table text limit",
            ));
        }
        if self.rows.len() == 128 || self.batch_bytes + bytes > BATCH_TEXT_BYTES {
            self.flush(false)?;
        }
        self.total_bytes += bytes;
        self.batch_bytes += bytes;
        self.rows.push(TableRow {
            id: format!("file-{index}"),
            cells,
        });
        Ok(())
    }

    fn flush(&mut self, complete: bool) -> Result<(), PluginError> {
        let rows = std::mem::take(&mut self.rows);
        let count = rows.len();
        (self.publish)(TableUpdate {
            title: "Image information".into(),
            columns: [
                ("file", "File"),
                ("format", "Format"),
                ("width", "Width"),
                ("height", "Height"),
                ("pixels", "Pixels"),
                ("bytes", "Bytes"),
                ("status", "Status"),
            ]
            .into_iter()
            .map(|(id, title)| TableColumn {
                id: id.into(),
                title: title.into(),
            })
            .collect(),
            offset: self.offset,
            rows,
            complete,
        })?;
        self.offset += count as u64;
        self.batch_bytes = 0;
        Ok(())
    }

    pub(super) fn finish(&mut self) -> Result<(), PluginError> {
        self.flush(true)
    }
}
