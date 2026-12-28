use super::DATABASE_SCHEMA_VERSION;
use crate::{AppError, AppErrorKind, Result, plugins::PluginRegistry};
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior, params,
    types::{ToSqlOutput, ValueRef},
};
#[cfg(unix)]
use std::fs::File;
use std::path::Path;

const PLUGIN_SETTINGS_GUARD: &str = include_str!("settings-plugin-owner.sql");
const CODE_PLUGIN_GUARD: &str = include_str!("code-plugin-owner.sql");
const WORKBENCH_PREFERENCES: &str = include_str!("workbench-preferences.sql");

pub(super) fn initialize(connection: &mut Connection, path: Option<&Path>) -> Result<()> {
    connection.busy_timeout(std::time::Duration::from_secs(5))?;
    let version: u32 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > DATABASE_SCHEMA_VERSION {
        return Err(AppError::new(
            AppErrorKind::Unsupported,
            format!(
                "Database schema {version} is newer than supported schema {DATABASE_SCHEMA_VERSION}"
            ),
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
    if version < DATABASE_SCHEMA_VERSION {
        // 重建父表时不能级联清除 effects；提交前检查完整的外键关系。
        connection.pragma_update(None, "foreign_keys", false)?;
        // SQLite 写锁同时阻止不参与 Store 迁移锁的旧版进程写入。
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let locked_version: u32 =
            transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
        match locked_version {
            1..=8 => {
                if !fresh && let Some(path) = path {
                    backup_schema(path, locked_version)?;
                }
                if locked_version <= 3 {
                    if locked_version == 1 {
                        transaction.execute_batch(include_str!("schema-v2.sql"))?;
                    }
                    if locked_version < 3 {
                        transaction.execute_batch(include_str!("schema-v3.sql"))?;
                    }
                    transaction.execute_batch(include_str!("schema-v4.sql"))?;
                }
                if locked_version < 5 {
                    transaction.execute_batch(include_str!("schema-v5.sql"))?;
                    migrate_plugin_registry(&transaction)?;
                }
                if locked_version < 6 {
                    transaction.execute_batch(include_str!("schema-v6.sql"))?;
                }
                if locked_version < 7 {
                    transaction.execute_batch(include_str!("schema-v7.sql"))?;
                }
                if locked_version < 8 {
                    transaction.execute_batch(include_str!("schema-v8.sql"))?;
                }
                transaction.execute_batch(include_str!("schema-v9.sql"))?;
                let invalid: i64 = transaction.query_row(
                    "SELECT count(*) FROM pragma_foreign_key_check",
                    [],
                    |row| row.get(0),
                )?;
                if invalid != 0 {
                    return Err(AppError::internal(
                        "Database migration found invalid foreign keys",
                    ));
                }
            }
            DATABASE_SCHEMA_VERSION => {}
            _ => {
                return Err(AppError::new(
                    AppErrorKind::Unsupported,
                    format!(
                        "Database schema changed to unsupported schema {locked_version} while waiting for migration"
                    ),
                ));
            }
        }
        // 在提交前拦住仍持有 v4 连接的旧 writer，分表后不能再写回第二份插件事实。
        transaction.execute_batch(PLUGIN_SETTINGS_GUARD)?;
        transaction.execute_batch(CODE_PLUGIN_GUARD)?;
        transaction.execute_batch(WORKBENCH_PREFERENCES)?;
        transaction.commit()?;
    } else {
        // 为当前版本较早创建的 profile 补齐同一约束，不改变数据或版本号。
        connection.execute_batch(PLUGIN_SETTINGS_GUARD)?;
        connection.execute_batch(CODE_PLUGIN_GUARD)?;
        connection.execute_batch(WORKBENCH_PREFERENCES)?;
    }
    Ok(())
}

fn migrate_plugin_registry(transaction: &Transaction<'_>) -> Result<()> {
    let payload: Option<String> = transaction
        .query_row("SELECT payload_json FROM settings WHERE id=1", [], |row| {
            row.get(0)
        })
        .optional()?;
    let Some(payload) = payload else {
        return Ok(());
    };
    let mut settings: serde_json::Value = serde_json::from_str(&payload)?;
    let object = settings.as_object_mut().ok_or_else(|| {
        AppError::new(
            AppErrorKind::InvalidPath,
            "Stored settings are not an object",
        )
    })?;
    let plugins = object.remove("plugins").unwrap_or_else(|| {
        serde_json::to_value(PluginRegistry::default()).expect("default plugin registry serializes")
    });
    let registry: PluginRegistry = serde_json::from_value(plugins.clone()).map_err(|error| {
        AppError::new(
            AppErrorKind::InvalidPath,
            format!("Invalid stored plugin registry: {error}"),
        )
    })?;
    registry.validate()?;
    transaction.execute(
        "INSERT INTO plugin_registry(id,payload_json,updated_at_ms) VALUES(1,?1,?2)",
        params![serde_json::to_string(&plugins)?, super::now_ms()],
    )?;
    transaction.execute(
        "UPDATE settings SET payload_json=?1 WHERE id=1",
        [serde_json::to_string(&settings)?],
    )?;
    Ok(())
}

pub(super) fn backup_schema(path: &Path, version: u32) -> Result<std::path::PathBuf> {
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(
        ".v{version}-backup-{}.sqlite3",
        uuid::Uuid::new_v4()
    ));
    let backup = std::path::PathBuf::from(name);
    let file = crate::os::private_options()
        .write(true)
        .create_new(true)
        .open(&backup)
        .map_err(|error| AppError::from_io(&error, &backup))?;
    let result = (|| {
        // 独立连接读取已提交快照及 WAL；主连接的写锁冻结备份至迁移间的内容。
        let source = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        source.busy_timeout(std::time::Duration::from_secs(5))?;
        source.execute(
            "VACUUM main INTO ?1",
            [ToSqlOutput::Borrowed(ValueRef::Text(
                backup.as_os_str().as_encoded_bytes(),
            ))],
        )?;
        file.sync_all()
            .map_err(|error| AppError::from_io(&error, &backup))?;
        #[cfg(unix)]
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
    result.map(|()| backup)
}
