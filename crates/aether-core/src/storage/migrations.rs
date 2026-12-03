use crate::{AppError, AppErrorKind, Result};
use rusqlite::{
    Connection, OpenFlags, TransactionBehavior,
    types::{ToSqlOutput, ValueRef},
};
use std::{
    fs::File,
    os::unix::{ffi::OsStrExt, fs::OpenOptionsExt},
    path::Path,
};

pub(super) fn initialize(connection: &mut Connection, path: Option<&Path>) -> Result<()> {
    connection.busy_timeout(std::time::Duration::from_secs(5))?;
    let version: u32 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > 2 {
        return Err(AppError::new(
            AppErrorKind::Unsupported,
            format!("Database schema {version} is newer than supported schema 2"),
        ));
    }
    let fresh = version == 0;
    if fresh {
        let tables: i64 = connection.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'",
            [],
            |row| row.get(0),
        )?;
        if tables != 0 {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "Database is not an empty Aether GPUI store",
            ));
        }
        connection.execute_batch(include_str!("schema-v1.sql"))?;
    }
    if version < 2 {
        // SQLite 写锁同时阻止不参与 Store 迁移锁的旧版进程写入。
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let locked_version: u32 =
            transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
        match locked_version {
            1 => {
                if !fresh && let Some(path) = path {
                    backup_v1(path)?;
                }
                transaction.execute_batch(include_str!("schema-v2.sql"))?;
            }
            2 => {}
            _ => {
                return Err(AppError::new(
                    AppErrorKind::Unsupported,
                    format!(
                        "Database schema changed to unsupported schema {locked_version} while waiting for migration"
                    ),
                ));
            }
        }
        transaction.commit()?;
    }
    Ok(())
}

fn backup_v1(path: &Path) -> Result<()> {
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(".v1-backup-{}.sqlite3", uuid::Uuid::new_v4()));
    let backup = std::path::PathBuf::from(name);
    let file = File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&backup)
        .map_err(|error| AppError::from_io(&error, &backup))?;
    let result = (|| {
        // 独立连接读取已提交快照及 WAL；主连接的写锁冻结备份至迁移间的内容。
        let source = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        source.busy_timeout(std::time::Duration::from_secs(5))?;
        source.execute(
            "VACUUM main INTO ?1",
            [ToSqlOutput::Borrowed(ValueRef::Text(
                backup.as_os_str().as_bytes(),
            ))],
        )?;
        file.sync_all()
            .map_err(|error| AppError::from_io(&error, &backup))?;
        if let Some(parent) = backup
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            File::open(parent)
                .and_then(|directory| directory.sync_all())
                .map_err(|error| AppError::from_io(&error, parent))?;
        }
        Ok(())
    })();
    if result.is_err() {
        drop(file);
        let _ = std::fs::remove_file(&backup);
    }
    result
}
