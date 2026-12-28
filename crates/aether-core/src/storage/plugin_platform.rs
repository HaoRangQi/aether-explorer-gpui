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
        self.with_connection(load_workbench_profiles)
    }

    pub fn workbench_revision(&self) -> Result<u64> {
        self.with_connection(workbench_revision)
    }

    /// 在同一快照复核入口、实际提供方和方案。禁用再启用也不能让旧建议重新生效。
    pub fn validate_rename_review(&self, review: &crate::plans::RenameReview) -> Result<()> {
        self.with_transaction(|tx| {
            let registry = load_code_plugins(tx)?;
            let valid = registry.revision == review.registry_revision
                && workbench_revision(tx)? == review.workbench_revision
                && review.requested.kind == aether_plugin_protocol::ContributionKind::Command
                && review.plan.plugin().is_some_and(|p| {
                    registry
                        .effective_contribution(&review.requested)
                        .is_ok_and(|actual| {
                            actual.contribution.plugin_id == p.plugin_id
                                && actual.contribution.contribution_id == p.contribution_id
                                && actual.package_hash == p.package_hash
                                && actual.plugin.manifest.version == p.version
                                && actual
                                    .plugin
                                    .granted
                                    .contains(&aether_plugin_protocol::Capability::RenamePropose)
                        })
                });
            if !valid {
                return Err(AppError::new(
                    AppErrorKind::SourceChanged,
                    "Plugin authorization or workbench changed. Run the rename command again.",
                )
                .with_code("plugins.rename_review_expired"));
            }
            Ok(())
        })
    }

    pub fn save_workbench_profiles(
        &self,
        profiles: &WorkbenchProfiles,
        expected_revision: u64,
    ) -> Result<WorkbenchProfiles> {
        let revision = checked_revision(expected_revision)?;
        self.with_transaction(|tx| write_workbench_profiles(tx, profiles, revision))?;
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
            let mut profiles = load_workbench_profiles(transaction)?;
            if profiles.revision != expected_profiles_revision {
                return Err(conflict());
            }
            profiles.activate(active)?;
            let settings = settings_io::load(transaction)?;
            if settings.revision != expected_settings_revision {
                return Err(conflict());
            }
            let mut applied = profiles.apply(&settings)?;
            if !applied.command_order.is_empty() {
                applied.resolve_commands(&load_code_plugins(transaction)?);
            }
            settings_io::write(transaction, &applied.settings, expected_settings_revision)?;
            write_workbench_profiles(transaction, &profiles, revision)?;
            applied.settings.revision = expected_settings_revision + 1;
            profiles.revision = expected_profiles_revision + 1;
            Ok((profiles, applied))
        })
    }
}

fn workbench_revision(db: &Connection) -> Result<u64> {
    let revision: i64 = db.query_row(
        "SELECT revision FROM workbench_profiles WHERE id=1",
        [],
        |row| row.get(0),
    )?;
    u64::try_from(revision).map_err(|_| conflict())
}

fn load_workbench_profiles(db: &Connection) -> Result<WorkbenchProfiles> {
    // 同一条查询取得旧版正文和扩展，避免合并两个窗口的不同版本。
    let (revision, payload, prefs): (i64, String, String) = db.query_row(
        "SELECT revision,payload_json,
            (SELECT json_group_object(profile_id,json(payload_json)) FROM workbench_preferences)
         FROM workbench_profiles WHERE id=1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let mut profiles: WorkbenchProfiles = serde_json::from_str(&payload)?;
    let mut preferences: std::collections::BTreeMap<
        String,
        crate::workbench::WorkbenchPreferences,
    > = serde_json::from_str(&prefs)?;
    for profile in &mut profiles.profiles {
        profile.preferences = preferences.remove(&profile.id).unwrap_or_default();
    }
    profiles.revision = u64::try_from(revision).map_err(|_| conflict())?;
    profiles.validate()?;
    Ok(profiles)
}

fn write_workbench_profiles(
    tx: &Transaction<'_>,
    profiles: &WorkbenchProfiles,
    revision: i64,
) -> Result<()> {
    profiles.validate()?;
    if tx.execute(
        "UPDATE workbench_profiles SET revision=revision+1,payload_json=?1,updated_at_ms=?2 WHERE id=1 AND revision=?3",
        params![serde_json::to_string(profiles)?, now_ms(), revision],
    )? != 1 {
        return Err(conflict());
    }
    tx.execute("DELETE FROM workbench_preferences", [])?;
    for profile in &profiles.profiles {
        if !profile.preferences.is_empty() {
            tx.execute(
                "INSERT INTO workbench_preferences(profile_id,payload_json) VALUES(?1,?2)",
                params![profile.id, serde_json::to_string(&profile.preferences)?],
            )?;
        }
    }
    Ok(())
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
