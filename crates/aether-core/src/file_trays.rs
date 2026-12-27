use crate::{
    ActionKind, AppError, AppErrorKind, ItemOutcome, Location, ObjectIdentity, OperationEffect,
    Result, Store, UndoState,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

const MAX_TRAYS: i64 = 32;
const MAX_ITEMS: i64 = 500;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileTray {
    pub id: String,
    pub name: String,
    pub items: Vec<FileTrayItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileTrayItem {
    pub id: String,
    pub tray_id: String,
    pub location: Location,
    pub identity: ObjectIdentity,
}

pub fn transfer_sources(items: &[FileTrayItem]) -> Result<Vec<(PathBuf, ObjectIdentity)>> {
    checked_sources(
        items
            .iter()
            .map(|item| Ok((item.location.local_path()?, &item.identity))),
    )
}

fn checked_sources<'a>(
    sources: impl IntoIterator<Item = Result<(&'a Path, &'a ObjectIdentity)>>,
) -> Result<Vec<(PathBuf, ObjectIdentity)>> {
    let mut checked = Vec::new();
    let mut identities: HashMap<PathBuf, ObjectIdentity> = HashMap::new();
    for source in sources {
        let (path, identity) = source?;
        if !path.is_absolute() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "File tray sources must be absolute local paths",
            )
            .at(path));
        }
        let current = ObjectIdentity::read(path)?;
        if !identity.same_object(&current) {
            return Err(changed_source(path));
        }
        if let Some(previous) = identities.get(path) {
            if !previous.same_object(identity) {
                return Err(changed_source(path));
            }
        } else {
            identities.insert(path.to_path_buf(), current.clone());
            checked.push((path.to_path_buf(), current));
        }
    }
    Ok(checked)
}

fn changed_source(path: &Path) -> AppError {
    AppError::new(
        AppErrorKind::SourceChanged,
        "The file tray source was replaced; remove its reference before adding it again",
    )
    .at(path)
}

fn valid_name(name: &str) -> Result<&str> {
    let contains_control = name.chars().any(char::is_control);
    let name = name.trim();
    if name.is_empty() || contains_control || name.chars().count() > 128 || name.len() > 512 {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "File tray names must contain 1–128 characters (at most 512 bytes) and no control characters",
        ));
    }
    Ok(name)
}

fn require_tray(connection: &Connection, id: &str) -> Result<()> {
    if !connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM file_trays WHERE id=?1)",
        [id],
        |row| row.get::<_, bool>(0),
    )? {
        return Err(AppError::new(
            AppErrorKind::NotFound,
            "File tray no longer exists",
        ));
    }
    Ok(())
}

fn require_unique_name(connection: &Connection, name: &str, except: &str) -> Result<()> {
    if connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM file_trays WHERE name=?1 AND id!=?2)",
        params![name, except],
        |row| row.get::<_, bool>(0),
    )? {
        return Err(AppError::new(
            AppErrorKind::Conflict,
            "A file tray with this name already exists",
        ));
    }
    Ok(())
}

fn insert_tray(connection: &Connection, name: &str) -> Result<FileTray> {
    require_unique_name(connection, name, "")?;
    let count: i64 =
        connection.query_row("SELECT count(*) FROM file_trays", [], |row| row.get(0))?;
    if count >= MAX_TRAYS {
        return Err(AppError::new(
            AppErrorKind::ResourceLimit,
            "At most 32 file trays are allowed",
        ));
    }
    let tray = FileTray {
        id: uuid::Uuid::new_v4().to_string(),
        name: name.to_owned(),
        items: Vec::new(),
    };
    connection.execute("INSERT INTO file_trays(id,name,position) SELECT ?1,?2,COALESCE(MAX(position)+1,0) FROM file_trays", params![tray.id,tray.name])?;
    Ok(tray)
}

fn insert_items(
    connection: &Connection,
    id: &str,
    sources: Vec<(PathBuf, ObjectIdentity)>,
) -> Result<()> {
    for (path, identity) in sources {
        let location = Location::Local(path.clone());
        let previous: Option<String> = connection
            .query_row(
                "SELECT identity_json FROM file_tray_items WHERE tray_id=?1 AND location_key=?2",
                params![id, location.stable_key()],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(previous) = previous {
            if !serde_json::from_str::<ObjectIdentity>(&previous)?.same_object(&identity) {
                return Err(changed_source(&path));
            }
            continue;
        }
        connection.execute(
            "INSERT INTO file_tray_items(id,tray_id,location_key,location_json,identity_json,position)
             SELECT ?1,?2,?3,?4,?5,COALESCE(MAX(position)+1,0) FROM file_tray_items WHERE tray_id=?2",
            params![uuid::Uuid::new_v4().to_string(),id,location.stable_key(),serde_json::to_string(&location)?,serde_json::to_string(&identity)?],
        )?;
    }
    let count: i64 =
        connection.query_row("SELECT count(*) FROM file_tray_items", [], |row| row.get(0))?;
    if count > MAX_ITEMS {
        return Err(AppError::new(
            AppErrorKind::ResourceLimit,
            "At most 500 file tray references are allowed per profile",
        ));
    }
    Ok(())
}

impl Store {
    pub fn list_file_trays(&self) -> Result<Vec<FileTray>> {
        self.with_connection(|connection| {
            let mut query = connection.prepare(
                "SELECT t.id,t.name,i.id,i.location_json,i.identity_json FROM file_trays t
                 LEFT JOIN file_tray_items i ON i.tray_id=t.id
                 ORDER BY t.position,t.id,i.position,i.id",
            )?;
            let mut rows = query.query([])?;
            let mut trays: Vec<FileTray> = Vec::new();
            while let Some(row) = rows.next()? {
                let id: String = row.get(0)?;
                if trays.last().is_none_or(|tray| tray.id != id) {
                    trays.push(FileTray {
                        id: id.clone(),
                        name: row.get(1)?,
                        items: Vec::new(),
                    });
                }
                if let Some(item_id) = row.get::<_, Option<String>>(2)? {
                    let location: String = row.get(3)?;
                    let identity: String = row.get(4)?;
                    trays
                        .last_mut()
                        .expect("tray was inserted")
                        .items
                        .push(FileTrayItem {
                            id: item_id,
                            tray_id: id,
                            location: serde_json::from_str(&location)?,
                            identity: serde_json::from_str(&identity)?,
                        });
                }
            }
            Ok(trays)
        })
    }

    pub fn create_file_tray(&self, name: &str) -> Result<FileTray> {
        let name = valid_name(name)?;
        self.with_transaction(|tx| insert_tray(tx, name))
    }

    /// 首次收集时同时保存暂存区和引用，任何一项失败都不留下空区。
    pub fn create_file_tray_with_items(
        &self,
        name: &str,
        sources: &[(PathBuf, ObjectIdentity)],
    ) -> Result<String> {
        let name = valid_name(name)?;
        if sources.is_empty() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Select at least one item",
            ));
        }
        let sources = checked_sources(
            sources
                .iter()
                .map(|(path, identity)| Ok((path.as_path(), identity))),
        )?;
        self.with_transaction(|tx| {
            let tray = insert_tray(tx, name)?;
            insert_items(tx, &tray.id, sources)?;
            Ok(tray.id)
        })
    }

    pub fn rename_file_tray(&self, id: &str, name: &str) -> Result<()> {
        let name = valid_name(name)?;
        self.with_transaction(|transaction| {
            require_tray(transaction, id)?;
            require_unique_name(transaction, name, id)?;
            transaction.execute(
                "UPDATE file_trays SET name=?1 WHERE id=?2",
                params![name, id],
            )?;
            Ok(())
        })
    }

    pub fn delete_file_tray(&self, id: &str) -> Result<()> {
        self.with_transaction(|transaction| {
            require_tray(transaction, id)?;
            transaction.execute("DELETE FROM file_trays WHERE id=?1", [id])?;
            Ok(())
        })
    }

    pub fn clear_file_tray(&self, id: &str) -> Result<()> {
        self.with_transaction(|transaction| {
            require_tray(transaction, id)?;
            transaction.execute("DELETE FROM file_tray_items WHERE tray_id=?1", [id])?;
            Ok(())
        })
    }

    pub fn remove_file_tray_item(&self, id: &str) -> Result<()> {
        self.with_transaction(|transaction| {
            transaction.execute("DELETE FROM file_tray_items WHERE id=?1", [id])?;
            Ok(())
        })
    }

    pub fn add_file_tray_items(
        &self,
        id: &str,
        sources: &[(PathBuf, ObjectIdentity)],
    ) -> Result<()> {
        // 文件系统校验在共享数据库锁外完成。
        let sources = checked_sources(
            sources
                .iter()
                .map(|(path, identity)| Ok((path.as_path(), identity))),
        )?;
        self.with_transaction(|transaction| {
            require_tray(transaction, id)?;
            insert_items(transaction, id, sources)
        })
    }

    pub fn reconcile_file_tray_move(
        &self,
        operation_id: &str,
        submitted: &[FileTrayItem],
    ) -> Result<usize> {
        self.with_transaction(|transaction| {
            let session: Option<(String,String)> = transaction.query_row(
                "SELECT origin,status FROM operation_sessions WHERE id=?1", [operation_id],
                |row|Ok((row.get(0)?,row.get(1)?)),
            ).optional()?;
            let Some((origin,status)) = session else {
                return Err(AppError::new(AppErrorKind::NotFound, "The file tray operation has not been recorded in history"));
            };
            if origin != "Native" || status.starts_with("undo") {
                return Ok(0);
            }
            let mut query = transaction.prepare("SELECT payload_json FROM operation_effects WHERE session_id=?1 ORDER BY ordinal")?;
            let effects = query.query_map([operation_id], |row|row.get::<_,String>(0))?
                .map(|row|Ok(serde_json::from_str::<OperationEffect>(&row?)?)).collect::<Result<Vec<_>>>()?;
            let mut removed = 0;
            for item in submitted {
                let moved = effects.iter().any(|effect| {
                    effect.operation_id == operation_id && effect.action == ActionKind::Move
                        && effect.outcome == ItemOutcome::Moved && !effect.source_retained
                        && effect.source_after.is_none() && effect.error.is_none()
                        && matches!(effect.undo_state, UndoState::NotRequested | UndoState::Unavailable)
                        && effect.source.as_deref().is_some_and(|source| item.location == Location::Local(source.to_owned()))
                        && effect.source_before.as_ref().is_some_and(|identity|identity.same_object(&item.identity))
                });
                if !moved { continue; }
                let current: Option<(String,String,String)> = transaction.query_row(
                    "SELECT tray_id,location_json,identity_json FROM file_tray_items WHERE id=?1", [&item.id],
                    |row|Ok((row.get(0)?,row.get(1)?,row.get(2)?)),
                ).optional()?;
                if let Some((tray_id,location,identity)) = current
                    && tray_id == item.tray_id
                    && serde_json::from_str::<Location>(&location)? == item.location
                    && serde_json::from_str::<ObjectIdentity>(&identity)? == item.identity
                {
                    removed += transaction.execute("DELETE FROM file_tray_items WHERE id=?1", [&item.id])?;
                }
            }
            Ok(removed)
        })
    }
}
