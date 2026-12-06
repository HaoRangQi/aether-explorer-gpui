use aether_plugin_sdk::{PluginError, TableColumn, TableRow, TableUpdate};

use super::{BATCH_TEXT_BYTES, MAX_CELL_BYTES, TABLE_TEXT_BYTES, limited};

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
        if cells.iter().any(|cell| cell.len() > MAX_CELL_BYTES) {
            return Err(limited("ZIP preview cell exceeds 16384 UTF-8 bytes"));
        }
        let bytes = cells.iter().map(String::len).sum::<usize>();
        if self.total_bytes + bytes > TABLE_TEXT_BYTES {
            return Err(limited("ZIP preview exceeds the 8 MiB table text limit"));
        }
        // JSON 控制字符最多放大 6 倍，96 KiB 原文为 IPC 结构预留足够空间。
        if self.rows.len() == 128 || self.batch_bytes + bytes > BATCH_TEXT_BYTES {
            self.flush(false)?;
        }
        self.total_bytes += bytes;
        self.batch_bytes += bytes;
        self.rows.push(TableRow {
            id: format!("entry-{index}"),
            cells,
        });
        Ok(())
    }

    fn flush(&mut self, complete: bool) -> Result<(), PluginError> {
        let rows = std::mem::take(&mut self.rows);
        let count = rows.len();
        (self.publish)(TableUpdate {
            title: "ZIP 目录预览".into(),
            columns: [
                ("name", "条目名称"),
                ("kind", "类型"),
                ("uncompressed-bytes", "压缩前大小（字节）"),
                ("compressed-bytes", "压缩后大小（字节）"),
                ("compression", "压缩方式"),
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
