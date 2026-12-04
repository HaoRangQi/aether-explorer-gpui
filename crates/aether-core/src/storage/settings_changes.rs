use super::{Store, clear_secret_references, now_ms};
use crate::{
    AppError, AppErrorKind, Result, Settings,
    ai::{ConfirmedSettingsPlan, SettingsDiff, SettingsPlan},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SettingsChange {
    pub id: String,
    pub created_at_ms: i64,
    pub summary: String,
    pub before_revision: u64,
    pub after_revision: u64,
    pub changes: Vec<SettingsDiff>,
    pub undo_of: Option<String>,
    pub undone_by: Option<String>,
}

fn load(connection: &Connection) -> Result<Settings> {
    let (revision, payload): (i64, String) = connection.query_row(
        "SELECT revision,payload_json FROM settings WHERE id=1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let mut settings = Settings {
        revision: u64::try_from(revision).map_err(|_| conflict("Invalid settings revision"))?,
        ..Settings::default()
    };
    settings
        .values
        .extend(serde_json::from_str::<serde_json::Map<String, Value>>(
            &payload,
        )?);
    settings.validate()?;
    Ok(settings)
}
fn record(connection: &Connection, id: &str) -> Result<SettingsChange> {
    let (text, undone_by): (String, Option<String>) = connection
        .query_row(
            "SELECT record_json,undone_by FROM settings_changes WHERE id=?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "Settings change was not found"))?;
    let mut record: SettingsChange = serde_json::from_str(&text)?;
    record.undone_by = undone_by;
    Ok(record)
}
fn conflict(message: impl Into<String>) -> AppError {
    AppError::new(AppErrorKind::Conflict, message)
}

impl Store {
    /// 配置、公开快照、差异及壁纸引用在同一事务中提交。
    pub fn apply_settings_plan(
        &self,
        confirmed: &ConfirmedSettingsPlan,
        wallpapers: &[(String, PathBuf)],
    ) -> Result<Settings> {
        let plan = &confirmed.0;
        self.with_transaction(|tx| {
            let current = load(tx)?;
            let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM settings_changes WHERE id=?1)", [&plan.id], |row| row.get(0))?;
            if exists { return Ok(current); }
            if current.revision != plan.before.revision { return Err(conflict("Settings changed after preview; generate and review a new plan")); }
            if let Some(id) = &plan.undo_of
                && record(tx, id)?.undone_by.is_some() {
                return Err(conflict("This settings change has already been undone"));
            }
            let mut next = current.clone();
            for diff in &plan.changes {
                if next.values.get(&diff.key) != Some(&diff.before) { return Err(conflict(format!("Setting changed after preview: {}", diff.key))); }
                next.set(&diff.key, diff.after.clone())?;
            }
            for (source, path) in wallpapers {
                if !plan.changes.iter().any(|diff| diff.key == "wallpaperUrl" && (diff.before.as_str() == Some(source) || diff.after.as_str() == Some(source))) || !path.is_absolute() || !path.is_file() {
                    return Err(AppError::new(AppErrorKind::InvalidPath,"Wallpaper asset does not match the reviewed change"));
                }
                tx.execute("INSERT OR IGNORE INTO settings_wallpapers(source,path_json) VALUES(?1,?2)", params![source,serde_json::to_string(path)?])?;
            }
            for diff in plan.changes.iter().filter(|diff| diff.key == "wallpaperUrl") {
                for value in [&diff.before, &diff.after] {
                    if let Some(source) = value.as_str().filter(|source| !source.is_empty()) {
                        let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM settings_wallpapers WHERE source=?1)", [source], |row| row.get(0))?;
                        if !exists { return Err(conflict("Prepare both wallpaper resources before confirming")); }
                    }
                }
            }
            next.revision += 1;
            let change = SettingsChange { id: plan.id.clone(), created_at_ms: now_ms(), summary: plan.summary.clone(), before_revision: current.revision, after_revision: next.revision, changes: plan.changes.clone(), undo_of: plan.undo_of.clone(), undone_by: None };
            let mut backup = json!(current.values);
            clear_secret_references(&mut backup);
            tx.execute("UPDATE settings SET revision=?1,payload_json=?2,updated_at_ms=?3 WHERE id=1", params![i64::try_from(next.revision).map_err(|_| conflict("Settings revision exhausted"))?,serde_json::to_string(&next.values)?,change.created_at_ms])?;
            tx.execute("INSERT INTO settings_changes(id,created_at_ms,undo_of,before_json,record_json) VALUES(?1,?2,?3,?4,?5)", params![change.id,change.created_at_ms,change.undo_of,serde_json::to_string(&backup)?,serde_json::to_string(&change)?])?;
            if let Some(id) = &plan.undo_of { tx.execute("UPDATE settings_changes SET undone_by=?1 WHERE id=?2 AND undone_by IS NULL", params![change.id,id])?; }
            Ok(next)
        })
    }

    pub fn settings_changes(&self, limit: usize) -> Result<Vec<SettingsChange>> {
        self.with_connection(|connection| {
            let mut query = connection.prepare(
                "SELECT id FROM settings_changes ORDER BY created_at_ms DESC,rowid DESC LIMIT ?1",
            )?;
            let ids = query
                .query_map([limit.min(1000) as i64], |row| row.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            ids.into_iter().map(|id| record(connection, &id)).collect()
        })
    }

    pub fn preview_settings_undo(&self, id: &str) -> Result<SettingsPlan> {
        self.with_transaction(|tx| {
            let change = record(tx, id)?;
            if change.undone_by.is_some() || change.undo_of.is_some() {
                return Err(conflict("This record cannot be undone again"));
            }
            let current = load(tx)?;
            let conflicts: Vec<_> = change
                .changes
                .iter()
                .filter(|diff| current.values.get(&diff.key) != Some(&diff.after))
                .map(|diff| {
                    format!(
                        "{}: applied {}, current {}",
                        diff.key, diff.after, current.values[&diff.key]
                    )
                })
                .collect();
            if !conflicts.is_empty() {
                return Err(conflict(format!(
                    "Settings changed since this operation: {}",
                    conflicts.join("; ")
                )));
            }
            Ok(SettingsPlan {
                id: uuid::Uuid::new_v4().to_string(),
                before: current,
                summary: format!("撤回 / Undo: {}", change.summary),
                changes: change
                    .changes
                    .into_iter()
                    .map(|diff| SettingsDiff {
                        key: diff.key,
                        before: diff.after,
                        after: diff.before,
                    })
                    .collect(),
                undo_of: Some(change.id),
            })
        })
    }

    pub fn settings_change_backup(&self, id: &str) -> Result<Value> {
        self.with_connection(|connection| {
            let text: String = connection.query_row("SELECT before_json FROM settings_changes WHERE id=?1", [id], |row| row.get(0))?;
            let settings: Value = serde_json::from_str(&text)?;
            Ok(json!({"format":"aether-gpui","schemaVersion":1,"appVersion":env!("CARGO_PKG_VERSION"),"exportedAtMs":now_ms(),"settings":settings}))
        })
    }

    pub fn settings_wallpaper(&self, source: &str) -> Result<Option<PathBuf>> {
        self.with_connection(|connection| {
            let text: Option<String> = connection
                .query_row(
                    "SELECT path_json FROM settings_wallpapers WHERE source=?1",
                    [source],
                    |row| row.get(0),
                )
                .optional()?;
            text.map(|text| serde_json::from_str(&text).map_err(Into::into))
                .transpose()
        })
    }
}
