//! 用户确认绑定筛选结果快照；新记录不进入已经打开的删除确认。
use super::*;

#[derive(Clone, Debug)]
pub struct HistoryDeletion {
    records: Vec<(String, String)>,
}
impl HistoryDeletion {
    pub fn len(&self) -> usize {
        self.records.len()
    }
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

impl Store {
    pub fn prepare_history_deletion(&self, query: &HistoryQuery) -> Result<HistoryDeletion> {
        self.with_connection(|connection| {
            let mut statement = connection.prepare(&format!("SELECT id,payload_json FROM operation_sessions WHERE {HISTORY_FILTER} ORDER BY timestamp_ms DESC,id"))?;
            let records = statement.query_map(params![query.search, query.source, query.from_ms, query.to_ms, query.status, query.category],
                |row| Ok((row.get(0)?, row.get(1)?)))?.collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(HistoryDeletion { records })
        })
    }

    pub fn delete_history_confirmed(&self, deletion: &HistoryDeletion) -> Result<usize> {
        let active = self
            .undo_locks
            .lock()
            .map_err(|_| AppError::internal("Undo lock poisoned"))?;
        if deletion.records.iter().any(|(id, _)| active.contains(id)) {
            return Err(AppError::new(
                AppErrorKind::Busy,
                "选中的历史记录正在撤销，请等待完成后重试。 / A selected history record is being undone.",
            ));
        }
        self.with_transaction(|tx| {
            let mut deleted = 0;
            for (id, expected) in &deletion.records {
                let actual: Option<String> = tx.query_row("SELECT payload_json FROM operation_sessions WHERE id=?1", [id], |row| row.get(0)).optional()?;
                if actual.as_ref().is_some_and(|actual| actual != expected) {
                    return Err(AppError::new(AppErrorKind::Conflict, "历史记录已变化，请取消并重新选择删除范围。 / History changed; review the deletion again."));
                }
                deleted += tx.execute("DELETE FROM operation_sessions WHERE id=?1", [id])?;
            }
            Ok(deleted)
        })
    }
}
