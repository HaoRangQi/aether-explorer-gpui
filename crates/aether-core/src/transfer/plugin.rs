use crate::{AppError, AppErrorKind, Result, TaskState};
use aether_plugin_protocol::ipc::TableUpdate;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PluginTaskResult {
    pub state: TaskState,
    /// 聚合后的有界表，不受单条 IPC 更新的 128 行限制。
    pub table: Option<TableUpdate>,
    pub error: Option<AppError>,
}

impl PluginTaskResult {
    pub fn validate(&self) -> Result<()> {
        if !self.state.is_terminal() || (self.state == TaskState::Succeeded && self.error.is_some())
        {
            return Err(invalid(
                "Plugin task result must contain a consistent terminal state",
            ));
        }
        if self
            .error
            .as_ref()
            .is_some_and(|error| error.detail.len() > 4096)
        {
            return Err(invalid("Plugin task error exceeds 4096 bytes"));
        }
        if let Some(table) = &self.table {
            let mut columns = HashSet::new();
            let mut rows = HashSet::new();
            if table.title.is_empty()
                || table.title.len() > 256
                || table.offset != 0
                || table.columns.is_empty()
                || table.columns.len() > 64
                || table.rows.len() > 10_000
                || table.columns.iter().any(|column| {
                    column.id.is_empty()
                        || column.id.len() > 64
                        || !columns.insert(&column.id)
                        || column.title.is_empty()
                        || column.title.len() > 128
                })
                || table.rows.iter().any(|row| {
                    row.id.is_empty()
                        || row.id.len() > 128
                        || !rows.insert(&row.id)
                        || row.cells.len() != table.columns.len()
                        || row.cells.iter().any(|cell| cell.len() > 16 * 1024)
                })
            {
                return Err(invalid(
                    "Plugin task table exceeds its row, column or cell bounds",
                ));
            }
        }
        if serde_json::to_vec(self)?.len() > 16 * 1024 * 1024 {
            return Err(invalid("Plugin task result exceeds 16 MiB"));
        }
        Ok(())
    }
}

fn invalid(message: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, message).with_code("plugin.invalid_result")
}
