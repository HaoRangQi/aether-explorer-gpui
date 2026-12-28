use crate::{AppError, AppErrorKind, Result, TaskState};
use aether_plugin_protocol::ipc::TableUpdate;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, io, sync::Arc};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PluginTaskResult {
    pub state: TaskState,
    /// 聚合后的有界表，不受单条 IPC 更新的 128 行限制。
    pub table: Option<TableUpdate>,
    pub error: Option<AppError>,
}

/// 任务中心、订阅者和工作台共用同一份只读结果。传输格式仍由 PluginTaskResult 定义。
#[derive(Clone, Debug)]
pub struct PluginTaskSnapshot {
    pub state: TaskState,
    pub table: Option<Arc<TableUpdate>>,
    pub error: Option<AppError>,
}

impl From<PluginTaskResult> for PluginTaskSnapshot {
    fn from(result: PluginTaskResult) -> Self {
        Self {
            state: result.state,
            table: result.table.map(Arc::new),
            error: result.error,
        }
    }
}

// 按实际 JSON 转义后的字节计费，不为校验再分配整份结果。
struct ByteBudget(usize);

impl io::Write for ByteBudget {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 = self
            .0
            .checked_sub(bytes.len())
            .ok_or_else(|| io::Error::other("Result too large"))?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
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
        serde_json::to_writer(ByteBudget(16 * 1024 * 1024), self)
            .map_err(|_| invalid("Plugin task result exceeds 16 MiB"))
    }
}

fn invalid(message: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, message).with_code("plugin.invalid_result")
}
