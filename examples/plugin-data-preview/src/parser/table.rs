use aether_plugin_sdk::{PluginError, TableColumn, TableRow, TableUpdate, failed};

use super::{MAX_CELL_BYTES, MAX_COLUMNS, MAX_ROWS, limited};

const BATCH_ROWS: usize = 128;
// JSON 转义至多放大 6 倍，保守预算保证整个 IPC frame 小于 1 MiB。
const BATCH_TEXT_BYTES: usize = 96 * 1024;
const TABLE_TEXT_BYTES: usize = 8 * 1024 * 1024;

pub(super) struct Table<F> {
    title: String,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    offset: u64,
    batch_bytes: usize,
    total_bytes: usize,
    publish: F,
    pub(super) error: Option<PluginError>,
}

impl<F: FnMut(TableUpdate) -> Result<(), PluginError>> Table<F> {
    pub(super) fn new(title: &str, publish: F) -> Self {
        let mut title = title.to_owned();
        while title.len() > 256 {
            title.pop();
        }
        if title.is_empty() {
            title = "Data preview".into();
        }
        Self {
            title,
            columns: Vec::new(),
            rows: Vec::new(),
            offset: 0,
            batch_bytes: 0,
            total_bytes: 0,
            publish,
            error: None,
        }
    }

    pub(super) fn columns(&mut self, names: Vec<String>) -> Result<(), PluginError> {
        if names.is_empty() || names.len() > MAX_COLUMNS {
            return Err(limited("preview requires 1..=64 columns"));
        }
        if names.iter().any(|name| name.len() > 128) {
            return Err(limited("column names must not exceed 128 UTF-8 bytes"));
        }
        self.columns = names
            .into_iter()
            .enumerate()
            .map(|(index, title)| TableColumn {
                id: format!("column-{index}"),
                title: if title.is_empty() {
                    format!("Column {}", index + 1)
                } else {
                    title
                },
            })
            .collect();
        Ok(())
    }

    pub(super) fn push(&mut self, cells: Vec<String>) -> Result<(), PluginError> {
        if self.offset as usize + self.rows.len() >= MAX_ROWS {
            return Err(limited("preview exceeds the 10000-row limit"));
        }
        if cells.len() != self.columns.len() {
            return Err(failed("row has inconsistent column count"));
        }
        if cells.iter().any(|cell| cell.len() > MAX_CELL_BYTES) {
            return Err(limited("preview cell exceeds 16384 UTF-8 bytes"));
        }
        let bytes = cells.iter().map(String::len).sum::<usize>();
        if bytes > BATCH_TEXT_BYTES {
            return Err(limited("preview row exceeds 98304 UTF-8 bytes"));
        }
        if self.total_bytes + bytes > TABLE_TEXT_BYTES {
            return Err(limited("preview table exceeds the 8 MiB text limit"));
        }
        if self.rows.len() == BATCH_ROWS || self.batch_bytes + bytes > BATCH_TEXT_BYTES {
            self.flush(false)?;
        }
        self.total_bytes += bytes;
        self.batch_bytes += bytes;
        self.rows.push(TableRow {
            id: format!("row-{}", self.offset as usize + self.rows.len()),
            cells,
        });
        Ok(())
    }

    fn flush(&mut self, complete: bool) -> Result<(), PluginError> {
        let rows = std::mem::take(&mut self.rows);
        let count = rows.len();
        let result = (self.publish)(TableUpdate {
            title: self.title.clone(),
            columns: self.columns.clone(),
            offset: self.offset,
            rows,
            complete,
        });
        if let Err(error) = &result {
            self.error = Some(error.clone());
        }
        result?;
        self.offset += count as u64;
        self.batch_bytes = 0;
        Ok(())
    }

    pub(super) fn finish(&mut self) -> Result<(), PluginError> {
        self.flush(true)
    }
}
