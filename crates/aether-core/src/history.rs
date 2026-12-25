use crate::{
    platform::{AtomicFs, TrashService},
    storage::now_ms,
    *,
};
use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use std::path::Path;

mod deletion;
mod destinations;
pub use deletion::HistoryDeletion;
mod trash;
pub use destinations::RecentTransferDestination;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginProvenance {
    pub plugin_id: String,
    pub contribution_id: String,
    pub version: String,
    pub package_hash: String,
    pub slot: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistorySession {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub source: String,
    pub category: String,
    pub status: String,
    pub origin: String,
    pub timestamp_ms: i64,
    pub revision: u64,
    pub can_undo: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<OperationEffect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legacy_details: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin_provenance: Option<PluginProvenance>,
}
#[derive(Clone, Debug)]
pub struct HistoryQuery {
    pub search: String,
    pub source: Option<String>,
    pub status: Option<String>,
    pub category: Option<String>,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
    pub offset: usize,
    pub limit: usize,
}
impl Default for HistoryQuery {
    fn default() -> Self {
        Self {
            search: String::new(),
            source: None,
            status: None,
            category: None,
            from_ms: None,
            to_ms: None,
            offset: 0,
            limit: 20,
        }
    }
}

#[derive(Clone, Debug)]
pub struct HistoryPage {
    pub records: Vec<HistorySession>,
    pub total: usize,
    pub offset: usize,
}

const HISTORY_FILTER: &str = "(?1='' OR instr(lower(search_text),lower(?1))>0)
    AND (?2 IS NULL OR source=?2)
    AND (?3 IS NULL OR timestamp_ms>=?3)
    AND (?4 IS NULL OR timestamp_ms<=?4)
    AND (?5 IS NULL OR status=?5)
    AND (?6 IS NULL OR category=?6)";

impl Store {
    pub fn append_history(
        &self,
        result: &OperationResult,
        source: &str,
        title: &str,
    ) -> Result<HistorySession> {
        self.append_history_with_provenance(result, source, title, None)
    }

    pub fn append_history_with_provenance(
        &self,
        result: &OperationResult,
        source: &str,
        title: &str,
        plugin_provenance: Option<PluginProvenance>,
    ) -> Result<HistorySession> {
        if !matches!(source, "manual" | "ai") {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "History source must be manual or ai",
            ));
        }
        let category = if result
            .effects
            .iter()
            .map(|e| e.action)
            .collect::<std::collections::HashSet<_>>()
            .len()
            == 1
        {
            result
                .effects
                .first()
                .map(|e| category(e.action))
                .unwrap_or("other")
        } else {
            "batch"
        };
        let session = HistorySession {
            id: result.operation_id.clone(),
            title: title.into(),
            summary: format!(
                "{} succeeded, {} skipped, {} failed",
                result
                    .effects
                    .iter()
                    .filter(|e| e.outcome.succeeded())
                    .count(),
                result
                    .effects
                    .iter()
                    .filter(|e| e.outcome.skipped())
                    .count(),
                result
                    .effects
                    .iter()
                    .filter(|e| matches!(e.outcome, ItemOutcome::Failed | ItemOutcome::Cancelled))
                    .count()
            ),
            source: source.into(),
            category: category.into(),
            status: match result.state {
                TaskState::Succeeded => "success",
                TaskState::Partial => "partial",
                TaskState::Cancelled => "cancelled",
                _ => "failed",
            }
            .into(),
            origin: "Native".into(),
            timestamp_ms: now_ms(),
            revision: 1,
            can_undo: result
                .effects
                .iter()
                .any(|e| e.undo == UndoEligibility::Available),
            effects: result.effects.clone(),
            legacy_details: None,
            plugin_provenance,
        };
        self.with_transaction(|tx| {
            insert_history(tx, &session)?;
            tx.execute("DELETE FROM active_operations WHERE id=?1", [&session.id])?;
            Ok(())
        })?;
        Ok(session)
    }
    pub fn history(&self, query: &HistoryQuery) -> Result<Vec<HistorySession>> {
        self.with_connection(|connection| history_rows(connection, query, query.offset))
    }

    /// 同一次读取返回筛选后的总数和当前页；删除末页记录后回到有效页。
    pub fn history_page(&self, query: &HistoryQuery) -> Result<HistoryPage> {
        self.with_connection(|connection| {
            let transaction = connection.unchecked_transaction()?;
            let total: i64 = transaction.query_row(
                &format!("SELECT COUNT(*) FROM operation_sessions WHERE {HISTORY_FILTER}"),
                params![
                    query.search,
                    query.source,
                    query.from_ms,
                    query.to_ms,
                    query.status,
                    query.category
                ],
                |row| row.get(0),
            )?;
            let total = total as usize;
            let limit = query.limit.clamp(1, 100);
            let offset = query.offset.min(total.saturating_sub(1) / limit * limit);
            Ok(HistoryPage {
                records: history_rows(&transaction, query, offset)?,
                total,
                offset,
            })
        })
    }
    pub fn history_session(&self, id: &str) -> Result<Option<HistorySession>> {
        self.with_connection(|c| load_history(c, id))
    }

    /// 文件快捷键使用完整历史，遇到不可撤销的最近操作必须说明原因，不能跨过它。
    pub fn latest_file_operation_for_undo(&self) -> Result<Option<HistorySession>> {
        self.latest_undo_candidate(true)
    }

    pub fn latest_undoable_history(&self) -> Result<Option<HistorySession>> {
        self.latest_undo_candidate(false)
    }

    fn latest_undo_candidate(&self, include_barrier: bool) -> Result<Option<HistorySession>> {
        self.with_connection(|connection| {
            let id: Option<String> = connection
                .query_row(
                    "SELECT id FROM operation_sessions WHERE origin='Native' AND (can_undo=1 OR (?1=1 AND status IN ('success','partial')))
                 ORDER BY timestamp_ms DESC,rowid DESC LIMIT 1",
                    [include_barrier],
                    |row| row.get(0),
                )
                .optional()?;
            match id {
                Some(id) => load_history(connection, &id),
                None => Ok(None),
            }
        })
    }
    pub fn delete_history(&self, id: &str) -> Result<()> {
        // Keep this guard through the SQL transaction so an undo cannot begin
        // between the active-session check and deleting its checkpoint rows.
        let active_undos = self
            .undo_locks
            .lock()
            .map_err(|_| AppError::internal("Undo lock poisoned"))?;
        if active_undos.contains(id) {
            return Err(AppError::new(
                AppErrorKind::Busy,
                "This history record is being undone",
            ));
        }
        self.with_transaction(|tx| {
            tx.execute("DELETE FROM operation_sessions WHERE id=?1", [id])?;
            Ok(())
        })
    }
    pub fn purge_history(&self, retention_days: u32, max_sessions: usize) -> Result<usize> {
        let cutoff = now_ms() - (retention_days.clamp(1, 90) as i64) * 86400000;
        let active_undos = self
            .undo_locks
            .lock()
            .map_err(|_| AppError::internal("Undo lock poisoned"))?;
        self.with_transaction(|tx| {
            let mut query = tx.prepare(
                "SELECT id,timestamp_ms FROM operation_sessions ORDER BY timestamp_ms DESC,id",
            )?;
            let sessions = query
                .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            drop(query);
            let mut deleted = 0;
            for (position, (id, timestamp)) in sessions.into_iter().enumerate() {
                if active_undos.contains(&id) {
                    continue;
                }
                if timestamp < cutoff || position >= max_sessions.clamp(1, 1000) {
                    // An interrupted undo also needs its persisted facts for inspection.
                    deleted += tx.execute(
                        "DELETE FROM operation_sessions WHERE id=?1 AND NOT EXISTS
                         (SELECT 1 FROM operation_effects WHERE session_id=?1 AND undo_state='running')",
                        [&id],
                    )?;
                }
            }
            Ok(deleted)
        })
    }
}

fn history_rows(
    connection: &rusqlite::Connection,
    query: &HistoryQuery,
    offset: usize,
) -> Result<Vec<HistorySession>> {
    let mut statement = connection.prepare(&format!(
        "SELECT id FROM operation_sessions WHERE {HISTORY_FILTER}
         ORDER BY timestamp_ms DESC,id LIMIT ?7 OFFSET ?8"
    ))?;
    let ids = statement
        .query_map(
            params![
                query.search,
                query.source,
                query.from_ms,
                query.to_ms,
                query.status,
                query.category,
                query.limit.clamp(1, 100) as i64,
                offset as i64
            ],
            |row| row.get::<_, String>(0),
        )?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    ids.into_iter()
        .map(|id| {
            load_history(connection, &id)?
                .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "History record disappeared"))
        })
        .collect()
}

fn load_history(c: &rusqlite::Connection, id: &str) -> Result<Option<HistorySession>> {
    let row: Option<String> = c
        .query_row(
            "SELECT payload_json FROM operation_sessions WHERE id=?1",
            [id],
            |r| r.get(0),
        )
        .optional()?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut session: HistorySession = serde_json::from_str(&row)?;
    let mut q = c.prepare(
        "SELECT payload_json FROM operation_effects WHERE session_id=?1 ORDER BY ordinal",
    )?;
    session.effects = q
        .query_map([id], |r| r.get::<_, String>(0))?
        .map(|row| Ok(serde_json::from_str(&row?)?))
        .collect::<Result<_>>()?;
    Ok(Some(session))
}
pub(crate) fn insert_history(tx: &Transaction<'_>, session: &HistorySession) -> Result<()> {
    let mut payload = session.clone();
    payload.effects.clear();
    if payload.origin == "LegacyImport" {
        payload.can_undo = false;
    }
    let search = format!(
        "{} {} {}",
        session.title,
        session.summary,
        session
            .effects
            .iter()
            .flat_map(|effect| [
                effect.source.as_ref(),
                effect.actual_destination.as_ref(),
                effect.requested_destination.as_ref()
            ])
            .flatten()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    let inserted=tx.execute("INSERT INTO operation_sessions(id,timestamp_ms,source,category,status,origin,can_undo,search_text,payload_json) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(id) DO NOTHING",params![session.id,session.timestamp_ms,session.source,session.category,session.status,session.origin,payload.can_undo,search,serde_json::to_string(&payload)?])?;
    if inserted == 0 {
        return Ok(());
    }
    for (ordinal, effect) in session.effects.iter().enumerate() {
        tx.execute("INSERT INTO operation_effects(session_id,ordinal,status,undo_state,payload_json) VALUES(?1,?2,?3,?4,?5)",params![session.id,ordinal as i64,effect.outcome.aggregate(),effect.undo_state.as_str(),serde_json::to_string(effect)?])?;
    }
    Ok(())
}
fn save_undo_checkpoint<'a>(
    store: &Store,
    header: &HistorySession,
    changes: impl IntoIterator<Item = (usize, &'a OperationEffect)>,
) -> Result<()> {
    debug_assert!(header.effects.is_empty());
    store.with_transaction(|tx| {
        if tx.execute(
            "UPDATE operation_sessions SET status=?1,can_undo=?2,payload_json=?3 WHERE id=?4",
            params![header.status, header.can_undo, serde_json::to_string(header)?, header.id],
        )? != 1 {
            return Err(AppError::new(AppErrorKind::NotFound, "History record disappeared"));
        }
        let mut update = tx.prepare_cached(
            "UPDATE operation_effects SET undo_state=?1,payload_json=?2 WHERE session_id=?3 AND ordinal=?4",
        )?;
        for (ordinal, effect) in changes {
            if update.execute(params![
                effect.undo_state.as_str(), serde_json::to_string(effect)?, header.id, ordinal as i64,
            ])? != 1 {
                return Err(AppError::new(AppErrorKind::NotFound, "History item disappeared"));
            }
        }
        Ok(())
    })
}
fn category(action: ActionKind) -> &'static str {
    match action {
        ActionKind::Copy => "copy",
        ActionKind::Move => "move",
        ActionKind::Rename => "rename",
        ActionKind::CreateFile => "create-file",
        ActionKind::CreateDirectory => "create-folder",
        ActionKind::Trash => "trash",
        ActionKind::Delete => "delete",
        ActionKind::Compress => "compress",
        ActionKind::Extract => "decompress",
    }
}

pub fn undo_session<A: AtomicFs>(
    store: &Store,
    id: &str,
    expected_revision: u64,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
) -> Result<HistorySession> {
    {
        let mut locks = store
            .undo_locks
            .lock()
            .map_err(|_| AppError::internal("Undo lock poisoned"))?;
        if !locks.insert(id.to_owned()) {
            return Err(AppError::new(
                AppErrorKind::Busy,
                "This session is already being undone",
            ));
        }
    }
    struct Guard<'a> {
        store: &'a Store,
        id: &'a str,
    }
    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            if let Ok(mut locks) = self.store.undo_locks.lock() {
                locks.remove(self.id);
            }
        }
    }
    let _guard = Guard { store, id };
    let mut session = store
        .history_session(id)?
        .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "History session does not exist"))?;
    if session.revision != expected_revision {
        return Err(AppError::new(
            AppErrorKind::Conflict,
            "History changed; reload before undo",
        ));
    }
    if session.origin != "Native" || !session.can_undo {
        return Err(AppError::new(
            AppErrorKind::Unsupported,
            "This session has no verified reversible effects",
        ));
    }
    session.revision += 1;
    let mut succeeded = 0;
    let mut failed = 0;
    // 会话头和明细在数据库中分开保存。检查点只写变动行，避免每撤销一项都重写整批。
    let mut effects = std::mem::take(&mut session.effects);
    let mut deferred = Vec::new();
    for index in (0..effects.len()).rev() {
        let effect = &mut effects[index];
        if effect.undo_state == UndoState::Running || effect.undo_pending.is_some() {
            effect.undo_state = UndoState::Unavailable;
            effect.undo = UndoEligibility::Unavailable(
                "A previous undo was interrupted; inspect the recorded pending item before proceeding".into(),
            );
            deferred.push(index);
            failed += 1;
            continue;
        }
        if effect.undo != UndoEligibility::Available
            || matches!(
                effect.undo_state,
                UndoState::Succeeded | UndoState::Unavailable
            )
        {
            continue;
        }
        if context.cancel.is_cancelled() {
            effect.undo_state = UndoState::Cancelled;
            deferred.push(index);
            failed += 1;
            continue;
        }
        effect.undo_state = UndoState::Running;
        // 未操作文件的中断、取消状态跟随下一次事务落盘，文件变更前后的检查点不合并。
        deferred.push(index);
        save_undo_checkpoint(
            store,
            &session,
            deferred.drain(..).map(|i| (i, &effects[i])),
        )?;
        let effect = &mut effects[index];
        let result = undo_effect(effect, atomic, trash, context, |updated| {
            save_undo_checkpoint(store, &session, [(index, updated)])
        });
        match result {
            Ok(()) => {
                effect.undo_state = UndoState::Succeeded;
                succeeded += 1;
            }
            Err(error) => {
                effect.undo_state = UndoState::Failed;
                effect.warnings.push(error);
                failed += 1;
            }
        }
        save_undo_checkpoint(store, &session, [(index, &*effect)])?;
    }
    let some_outputs_undone = effects
        .iter()
        .any(|e| !e.undo_completed.is_empty() || e.undo_state == UndoState::Succeeded);
    session.status = if failed > 0 {
        if succeeded > 0 || some_outputs_undone {
            "undo_partial"
        } else {
            "undo_failed"
        }
    } else {
        "undone"
    }
    .into();
    session.can_undo = effects.iter().any(|e| {
        e.undo == UndoEligibility::Available
            && matches!(
                e.undo_state,
                UndoState::NotRequested | UndoState::Failed | UndoState::Cancelled
            )
    });
    save_undo_checkpoint(
        store,
        &session,
        deferred.into_iter().map(|i| (i, &effects[i])),
    )?;
    session.effects = effects;
    Ok(session)
}
fn undo_effect<A: AtomicFs>(
    effect: &mut OperationEffect,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
    mut checkpoint: impl FnMut(&OperationEffect) -> Result<()>,
) -> Result<()> {
    context.cancel.check()?;
    if effect.outcome == ItemOutcome::Trashed {
        return trash::restore(effect, atomic, checkpoint);
    }
    let destination = effect
        .actual_destination
        .as_ref()
        .ok_or_else(|| AppError::new(AppErrorKind::Unsupported, "Missing actual output path"))?;
    let expected = effect
        .destination_after
        .as_ref()
        .ok_or_else(|| AppError::new(AppErrorKind::Unsupported, "Missing output identity"))?;
    let destination_root = if effect.action == ActionKind::Extract {
        destination.as_path()
    } else {
        destination
            .parent()
            .ok_or_else(|| AppError::new(AppErrorKind::InvalidPath, "Output has no parent"))?
    }
    .to_owned();
    let destination_parent_identity = effect
        .destination_parent_identity
        .as_ref()
        .ok_or_else(|| {
            AppError::new(
                AppErrorKind::Unsupported,
                "This history record has no verified parent directory identity",
            )
        })?
        .clone();
    let output_root = checked_parent(atomic, &destination_root, &destination_parent_identity)?;
    if matches!(effect.outcome, ItemOutcome::Renamed | ItemOutcome::Moved) {
        let original = effect
            .source
            .as_ref()
            .ok_or_else(|| AppError::new(AppErrorKind::Unsupported, "Missing original path"))?;
        let source_parent_identity = effect.source_parent_identity.as_ref().ok_or_else(|| {
            AppError::new(
                AppErrorKind::Unsupported,
                "This history record has no original parent identity",
            )
        })?;
        let original_parent = original
            .parent()
            .ok_or_else(|| AppError::new(AppErrorKind::InvalidPath, "Source has no parent"))?;
        let to = checked_parent(atomic, original_parent, source_parent_identity)?;
        match atomic.identity_at(&to, original.file_name().expect("original name")) {
            Ok(_) => {
                return Err(
                    AppError::new(AppErrorKind::Conflict, "The original path is occupied")
                        .with_code("undo.destination_exists")
                        .at(original),
                );
            }
            Err(error) if error.kind == AppErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let stage = crate::operations::staging::PrivateStage::new(atomic, &output_root)?;
        let moved = stage.capture(
            &output_root,
            destination.file_name().expect("output name"),
            expected,
        )?;
        if let Err(mut error) = atomic.rename_no_replace(
            &stage.dir,
            std::ffi::OsStr::new("item"),
            &to,
            original.file_name().expect("original name"),
        ) {
            stage.restore(
                std::ffi::OsStr::new("item"),
                &moved,
                &output_root,
                destination.file_name().expect("output name"),
                &mut error,
            );
            if let Ok(current) =
                atomic.identity_at(&output_root, destination.file_name().expect("output name"))
                && crate::fs::anchored::after_rename(&current, expected)
            {
                effect.destination_after = Some(current);
            }
            return Err(error);
        }
        let actual = atomic.identity_at(&to, original.file_name().expect("original name"))?;
        if !crate::fs::anchored::after_rename(&actual, &moved) {
            return Err(crate::fs::anchored::changed(original));
        }
        return Ok(());
    }
    if effect.outputs.is_empty() {
        effect.outputs.push(OutputIdentity {
            path: destination.clone(),
            identity: expected.clone(),
        });
    }
    let outputs: Vec<_> = effect
        .outputs
        .iter()
        .filter(|o| {
            !effect
                .undo_completed
                .contains(&Location::Local(o.path.clone()))
        })
        .cloned()
        .collect();
    for output in &outputs {
        let parent = output_parent(
            atomic,
            &destination_root,
            &destination_parent_identity,
            &output.path,
        )?;
        if atomic.identity_at(&parent, output.path.file_name().expect("output name"))?
            != output.identity
        {
            return Err(crate::fs::anchored::changed(&output.path));
        }
    }
    // Inspect children through the same no-follow directory chain used by the mutation.
    let owned: std::collections::HashSet<_> =
        outputs.iter().map(|output| output.path.clone()).collect();
    for output in &outputs {
        if output.identity.kind == FileKind::Directory {
            let parent = output_parent(
                atomic,
                &destination_root,
                &destination_parent_identity,
                &output.path,
            )?;
            let directory = atomic
                .open_child_no_follow(&parent, output.path.file_name().expect("directory name"))?;
            let anchored = crate::fs::anchored::AnchoredDir(atomic.clone_dir_file(&directory)?);
            if !anchored.identity()?.same_object(&output.identity) {
                return Err(crate::fs::anchored::changed(&output.path));
            }
            for name in anchored.entries()? {
                if !owned.contains(&output.path.join(&name)) {
                    return Err(AppError::new(
                        AppErrorKind::SourceChanged,
                        "Output directory contains an item created after this operation",
                    )
                    .at(output.path.join(name)));
                }
            }
        }
    }
    for output in outputs.iter().rev() {
        context.cancel.check()?;
        let parent = output_parent(
            atomic,
            &destination_root,
            &destination_parent_identity,
            &output.path,
        )?;
        let name = output.path.file_name().expect("output name");
        let current = atomic.identity_at(&parent, name)?;
        if if output.identity.kind == FileKind::Directory {
            !current.same_object(&output.identity)
        } else {
            current != output.identity
        } {
            return Err(crate::fs::anchored::changed(&output.path));
        }
        effect.undo_pending = Some(Location::Local(output.path.clone()));
        checkpoint(effect)?;
        let result = crate::operations::staging::trash_verified(
            &parent, name, &current, true, atomic, trash,
        );
        if result.is_ok() {
            effect
                .undo_completed
                .push(Location::Local(output.path.clone()));
        }
        // Our rename/restore changes ctime; child removal changes the parent revision.
        // Advance only the identities of objects known to have participated in this step.
        for owned in &mut effect.outputs {
            if effect
                .undo_completed
                .contains(&Location::Local(owned.path.clone()))
            {
                continue;
            }
            if (owned.path == output.path || Some(owned.path.as_path()) == output.path.parent())
                && let Ok(current) = ObjectIdentity::read(&owned.path)
                && current.same_object(&owned.identity)
                && (current.kind == FileKind::Directory
                    || (current.modified == owned.identity.modified
                        && current.size_bytes == owned.identity.size_bytes))
            {
                owned.identity = current;
            }
        }
        effect.undo_pending = None;
        checkpoint(effect)?;
        result?;
    }
    Ok(())
}
fn checked_parent<A: AtomicFs>(
    atomic: &A,
    path: &Path,
    expected: &ObjectIdentity,
) -> Result<A::Dir> {
    let parent = atomic.open_root(path)?;
    let actual = crate::fs::anchored::AnchoredDir(atomic.clone_dir_file(&parent)?).identity()?;
    if !actual.same_object(expected) {
        return Err(crate::fs::anchored::changed(path));
    }
    Ok(parent)
}
fn output_parent<A: AtomicFs>(
    atomic: &A,
    root: &Path,
    expected: &ObjectIdentity,
    output: &Path,
) -> Result<A::Dir> {
    let parent_path = output
        .parent()
        .ok_or_else(|| crate::fs::anchored::changed(output))?;
    let relative = parent_path.strip_prefix(root).map_err(|_| {
        AppError::new(
            AppErrorKind::InvalidPath,
            "Output is outside its recorded destination",
        )
    })?;
    let mut parent = checked_parent(atomic, root, expected)?;
    for component in relative.components() {
        let std::path::Component::Normal(name) = component else {
            return Err(crate::fs::anchored::changed(output));
        };
        parent = atomic.open_child_no_follow(&parent, name)?;
    }
    Ok(parent)
}
