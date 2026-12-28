use super::{Store, now_ms, settings_io};
use crate::{
    AppError, AppErrorKind, Result, Settings,
    plugins::{CodePluginRegistry, ContributionBinding, OfficialPluginChange},
    workbench::{WorkbenchApply, WorkbenchProfiles},
};
use rusqlite::{Connection, Transaction, params};

impl Store {
    /// 只允许最终文件提交闭包；闭包不能再次调用 Store 或执行编码／扫描。
    pub fn with_zip_provider_authorized(
        &self,
        binding: &ContributionBinding,
        commit: &mut dyn FnMut() -> Result<()>,
    ) -> Result<()> {
        self.with_transaction(|transaction| {
            let registry = load_code_plugins(transaction)?;
            let valid = registry.resolve_zip_provider().is_ok_and(|actual| {
                actual.contribution == binding.contribution
                    && actual.package_hash == binding.package_hash
            });
            if !valid {
                return Err(AppError::new(
                    AppErrorKind::PermissionDenied,
                    "Archive provider changed or its permission was revoked before commit",
                )
                .with_code("archive.provider_revoked"));
            }
            commit()
        })
    }

    pub fn load_code_plugins(&self) -> Result<CodePluginRegistry> {
        self.with_connection(load_code_plugins)
    }

    pub fn save_code_plugins(
        &self,
        registry: &CodePluginRegistry,
        expected_revision: u64,
    ) -> Result<CodePluginRegistry> {
        self.with_transaction(|transaction| {
            write_code_plugins(transaction, registry, expected_revision)
        })?;
        let mut saved = registry.clone();
        saved.revision = expected_revision + 1;
        Ok(saved)
    }

    pub fn apply_official_plugin_change(
        &self,
        plan: &OfficialPluginChange,
    ) -> Result<(CodePluginRegistry, Settings)> {
        self.with_transaction(|transaction| {
            // 即使结果不变也要复核两份审阅依据；代码版本还决定排队请求是否有效。
            let current = load_code_plugins(transaction)?;
            let mut code = current.apply_change_plan(plan.code_plan())?;
            let mut settings = settings_io::load(transaction)?;
            if settings.revision != plan.settings.revision {
                return Err(super::conflict());
            }
            if settings.values != plan.settings.values {
                settings_io::write(transaction, &plan.settings, settings.revision)?;
                settings = plan.settings.clone();
                settings.revision += 1;
            }
            if code != current {
                write_code_plugins(transaction, &code, current.revision)?;
                code.revision = current.revision + 1;
            }
            Ok((code, settings))
        })
    }

    pub fn load_workbench_profiles(&self) -> Result<WorkbenchProfiles> {
        self.with_connection(|connection| {
            let (revision, payload): (u64, String) = connection.query_row(
                "SELECT revision,payload_json FROM workbench_profiles WHERE id=1",
                [],
                |row| Ok((row.get::<_, i64>(0)? as u64, row.get(1)?)),
            )?;
            let mut profiles: WorkbenchProfiles = serde_json::from_str(&payload)?;
            profiles.revision = revision;
            profiles.validate()?;
            Ok(profiles)
        })
    }

    pub fn save_workbench_profiles(
        &self,
        profiles: &WorkbenchProfiles,
        expected_revision: u64,
    ) -> Result<WorkbenchProfiles> {
        profiles.validate()?;
        let payload = serde_json::to_string(profiles)?;
        let revision = checked_revision(expected_revision)?;
        self.with_transaction(|transaction| {
            if transaction.execute(
                "UPDATE workbench_profiles SET revision=revision+1,payload_json=?1,updated_at_ms=?2 WHERE id=1 AND revision=?3",
                params![payload, now_ms(), revision],
            )? != 1 {
                return Err(conflict());
            }
            Ok(())
        })?;
        let mut saved = profiles.clone();
        saved.revision = expected_revision + 1;
        Ok(saved)
    }

    pub fn apply_workbench_profile(
        &self,
        active: Option<&str>,
        expected_profiles_revision: u64,
        expected_settings_revision: u64,
    ) -> Result<(WorkbenchProfiles, WorkbenchApply)> {
        let revision = checked_revision(expected_profiles_revision)?;
        self.with_transaction(|transaction| {
            let (current_revision, payload): (i64, String) = transaction.query_row(
                "SELECT revision,payload_json FROM workbench_profiles WHERE id=1", [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            if current_revision != revision {
                return Err(conflict());
            }
            let mut profiles: WorkbenchProfiles = serde_json::from_str(&payload)?;
            profiles.activate(active)?;
            let settings = settings_io::load(transaction)?;
            if settings.revision != expected_settings_revision {
                return Err(conflict());
            }
            let mut applied = profiles.apply(&settings)?;
            if !applied.command_order.is_empty() {
                let code = load_code_plugins(transaction)?;
                for command in &applied.command_order {
                    if let Some((plugin_id, _)) = command.split_once(':')
                        && !code.installed.iter().any(|plugin| plugin.manifest.id == plugin_id)
                        && !applied.missing_plugins.iter().any(|id| id == plugin_id)
                    {
                        applied.missing_plugins.push(plugin_id.to_owned());
                    }
                }
            }
            settings_io::write(transaction, &applied.settings, expected_settings_revision)?;
            if transaction.execute(
                "UPDATE workbench_profiles SET revision=revision+1,payload_json=?1,updated_at_ms=?2 WHERE id=1 AND revision=?3",
                params![serde_json::to_string(&profiles)?, now_ms(), revision],
            )? != 1 {
                return Err(conflict());
            }
            applied.settings.revision = expected_settings_revision + 1;
            profiles.revision = expected_profiles_revision + 1;
            Ok((profiles, applied))
        })
    }
}

fn write_code_plugins(
    transaction: &Transaction<'_>,
    registry: &CodePluginRegistry,
    expected_revision: u64,
) -> Result<()> {
    registry.validate()?;
    let revision = checked_revision(expected_revision)?;
    if transaction.execute(
        "UPDATE code_plugin_registry SET revision=revision+1,payload_json=?1,updated_at_ms=?2 WHERE id=1 AND revision=?3",
        params![serde_json::to_string(registry)?, now_ms(), revision],
    )? != 1 {
        return Err(conflict());
    }
    Ok(())
}

fn load_code_plugins(connection: &Connection) -> Result<CodePluginRegistry> {
    let (revision, payload): (i64, String) = connection.query_row(
        "SELECT revision,payload_json FROM code_plugin_registry WHERE id=1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let mut registry: CodePluginRegistry = serde_json::from_str(&payload)?;
    registry.revision = u64::try_from(revision).map_err(|_| conflict())?;
    registry.validate()?;
    Ok(registry)
}

fn checked_revision(revision: u64) -> Result<i64> {
    i64::try_from(revision)
        .ok()
        .filter(|revision| *revision < i64::MAX)
        .ok_or_else(conflict)
}

fn conflict() -> AppError {
    AppError::new(
        AppErrorKind::Conflict,
        "Plugin configuration changed; reload before saving",
    )
}
