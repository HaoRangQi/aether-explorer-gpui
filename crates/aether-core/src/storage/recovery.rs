//! 启动只读预检。仅当重置单个插件域能恢复完整校验时才允许用户确认。
use super::{DATABASE_SCHEMA_VERSION, Store, conflict, migrations, now_ms, settings_io};
use crate::{AppError, AppErrorKind, Result, plugins::PluginRegistry};
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

#[derive(PartialEq)]
struct Snapshot {
    version: u32,
    revision: i64,
    payload: String,
    sidebar: Option<String>,
}

impl Snapshot {
    fn read(db: &Connection, version: u32) -> Result<Option<Self>> {
        let row: Option<(i64, String)> = db
            .query_row(
                "SELECT revision,payload_json FROM settings WHERE id=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let sidebar = if version >= 5 {
            db.query_row(
                "SELECT payload_json FROM plugin_registry WHERE id=1",
                [],
                |r| r.get(0),
            )
            .optional()?
        } else {
            None
        };
        // 旧版首启按迁移、默认设置、侧栏分次提交。只放行中断后尚待补齐的初始行。
        let Some((revision, payload)) = row else {
            if sidebar.is_some() {
                return Err(AppError::internal("Settings row is missing"));
            }
            return Ok(None);
        };
        if version >= 5 && sidebar.is_none() {
            let values: Map<String, Value> = serde_json::from_str(&payload)?;
            let defaults = super::initial_settings();
            if revision == 0 && values.iter().all(|(k, v)| defaults.get(k) == Some(v)) {
                return Ok(None);
            }
            return Err(AppError::internal("Plugin registry row is missing"));
        }
        Ok(Some(Self {
            version,
            revision,
            payload,
            sidebar,
        }))
    }

    fn validate(&self) -> Result<()> {
        settings_io::decode(self.revision, &self.payload, self.sidebar.as_deref()).map(|_| ())
    }

    fn reset(&self, field: &str) -> Result<Option<String>> {
        if field == "plugins" && self.sidebar.is_some() {
            return Ok(Some(self.payload.clone()));
        }
        let mut data: Map<String, Value> = serde_json::from_str(&self.payload)?;
        if data.remove(field).is_none() {
            return Ok(None);
        }
        // 旧版无 menuPlugins 且开关为 true 时会自动安装系统菜单，恢复必须显式关闭。
        if field == "menuPlugins" && data.get("useSystemContextMenu") == Some(&Value::Bool(true)) {
            data.insert("useSystemContextMenu".into(), false.into());
        }
        if field == "languageOptions"
            && data
                .get("language")
                .and_then(Value::as_str)
                .is_some_and(|s| {
                    !matches!(s, "zh" | "en")
                        && !s.trim().is_empty()
                        && s.len() <= 64
                        && !s.contains('\0')
                })
        {
            data.insert("language".into(), "en".into());
        }
        Ok(Some(serde_json::to_string(&data)?))
    }
}

/// 不持有连接或写锁。丢弃计划即取消；确认时复核两行原文而不只检查版本号。
pub struct PluginRepair {
    path: PathBuf,
    before: Snapshot,
    field: &'static str,
    payload: String,
    sidebar: Option<String>,
}

impl Store {
    pub fn inspect_startup(path: impl AsRef<Path>) -> Result<Option<PluginRepair>> {
        let path = path.as_ref();
        if !path.try_exists().map_err(|e| AppError::from_io(&e, path))? {
            return Ok(None);
        }
        let mut db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let tx = db.transaction()?;
        let version: u32 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version == 0 || version > DATABASE_SCHEMA_VERSION {
            if version == 0 && !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%')",
                [], |r| r.get::<_,bool>(0),
            )? {
                return Ok(None);
            }
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                format!("Unsupported database schema {version}"),
            ));
        }
        let Some(before) = Snapshot::read(&tx, version)? else {
            return Ok(None);
        };
        let Err(error) = before.validate() else {
            return Ok(None);
        };
        for field in [
            "menuPlugins",
            "iconPlugins",
            "skinPlugins",
            "materialPlugins",
            "themePlugins",
            "finderPlugins",
            "languageOptions",
            "plugins",
        ] {
            let Some(payload) = before.reset(field)? else {
                continue;
            };
            let sidebar = if field == "plugins" && before.sidebar.is_some() {
                Some(serde_json::to_string(&PluginRegistry::default())?)
            } else {
                None
            };
            if settings_io::decode(
                before.revision,
                &payload,
                sidebar.as_deref().or(before.sidebar.as_deref()),
            )
            .is_ok()
            {
                return Ok(Some(PluginRepair {
                    path: path.to_owned(),
                    before,
                    field,
                    payload,
                    sidebar,
                }));
            }
        }
        Err(error)
    }
}

impl PluginRepair {
    pub fn field(&self) -> &'static str {
        self.field
    }

    /// 在迁移之前备份原库；写入失败则回滚。仅改受影响的行，不触发凭据清理。
    pub fn confirm(self) -> Result<PathBuf> {
        let mut db = Connection::open_with_flags(&self.path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: u32 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version != self.before.version
            || Snapshot::read(&tx, version)?.as_ref() != Some(&self.before)
        {
            return Err(conflict());
        }
        let backup = migrations::backup_schema(&self.path, version)?;
        if let Some(sidebar) = self.sidebar
            && tx.execute(
                "UPDATE plugin_registry SET payload_json=?1, updated_at_ms=?2 WHERE id=1",
                params![sidebar, now_ms()],
            )? != 1
        {
            return Err(conflict());
        }
        if tx.execute(
            "UPDATE settings SET revision=revision+1,payload_json=?1,updated_at_ms=?2 WHERE id=1 AND revision=?3",
            params![self.payload, now_ms(), self.before.revision],
        )? != 1 {
            return Err(conflict());
        }
        Snapshot::read(&tx, version)?
            .ok_or_else(conflict)?
            .validate()?;
        tx.commit()?;
        Ok(backup)
    }
}
