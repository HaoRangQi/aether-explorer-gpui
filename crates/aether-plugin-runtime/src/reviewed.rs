//! 确认对象持有已审阅的包字节；通用变更不能绕过包验证。
use crate::installation::PluginService;
use aether_core::{
    AppError, AppErrorKind, Result, Settings,
    plugins::{
        CodePluginRegistry, OfficialPluginChange, PluginChange, PluginChangePlan, PluginSource,
    },
};
use aether_plugin_protocol::package::PluginBundle;

pub struct PreparedPluginInstall {
    bytes: Vec<u8>,
    plan: PluginChangePlan,
}

impl PreparedPluginInstall {
    pub fn plan(&self) -> &PluginChangePlan {
        &self.plan
    }
}

impl PluginService {
    pub fn review_change(
        &self,
        actions: Vec<PluginChange>,
        disable_plugins: Vec<String>,
    ) -> Result<PluginChangePlan> {
        reject_install(&actions)?;
        self.store
            .load_code_plugins()?
            .plan_change(actions, disable_plugins)
    }

    pub fn apply_reviewed_change(&self, plan: &PluginChangePlan) -> Result<CodePluginRegistry> {
        reject_install(plan.actions())?;
        let _update = self
            .updates
            .lock()
            .map_err(|_| AppError::internal("Plugin update lock poisoned"))?;
        let current = self.store.load_code_plugins()?;
        let next = current.apply_change_plan(plan)?;
        for package in &next.installed {
            if plan.actions().iter().any(|action| matches!(action, PluginChange::Rollback { plugin_id } if plugin_id == &package.manifest.id)) {
                self.verify(&package.package_hash, &package.manifest)?;
            }
        }
        let saved = self.store.save_code_plugins(&next, current.revision)?;
        self.stop_disabled(&saved);
        self.collect_unused(&saved);
        Ok(saved)
    }

    pub fn review_install(
        &self,
        bytes: &[u8],
        source: PluginSource,
    ) -> Result<PreparedPluginInstall> {
        self.prepare_install(bytes, source, false)
    }

    /// 用户安装入口一次审阅安装、准确授权、启用及显式互斥影响。
    pub fn review_install_enabled(
        &self,
        bytes: &[u8],
        source: PluginSource,
    ) -> Result<PreparedPluginInstall> {
        self.prepare_install(bytes, source, true)
    }

    fn prepare_install(
        &self,
        bytes: &[u8],
        source: PluginSource,
        enabled: bool,
    ) -> Result<PreparedPluginInstall> {
        let bundle = PluginBundle::parse(bytes)
            .map_err(|error| AppError::new(AppErrorKind::InvalidPath, error.to_string()))?;
        let current = self.store.load_code_plugins()?;
        let id = bundle.manifest.id.clone();
        let capabilities = bundle.manifest.capabilities.clone();
        let disable = if enabled {
            current
                .installed
                .iter()
                .filter(|p| {
                    p.enabled
                        && p.manifest.id != id
                        && (bundle.manifest.conflicts.contains(&p.manifest.id)
                            || p.manifest.conflicts.contains(&id))
                })
                .map(|p| p.manifest.id.clone())
                .collect()
        } else {
            Vec::new()
        };
        let mut actions = vec![PluginChange::Install {
            manifest: bundle.manifest,
            package_hash: bundle.sha256,
            source,
        }];
        if enabled {
            actions.push(PluginChange::Grant {
                plugin_id: id.clone(),
                granted: capabilities,
            });
            actions.push(PluginChange::SetEnabled {
                plugin_id: id,
                enabled: true,
            });
        }
        let plan = current.plan_change(actions, disable)?;
        Ok(PreparedPluginInstall {
            bytes: bytes.to_vec(),
            plan,
        })
    }

    pub fn install_reviewed(&self, prepared: &PreparedPluginInstall) -> Result<CodePluginRegistry> {
        let _update = self
            .updates
            .lock()
            .map_err(|_| AppError::internal("Plugin update lock poisoned"))?;
        let current = self.store.load_code_plugins()?;
        let next = current.apply_change_plan(&prepared.plan)?;
        self.install_prepared_locked(&prepared.bytes, next, current.revision)
    }

    pub fn review_official_plugins(&self, enabled: bool) -> Result<PreparedOfficialPlugins> {
        OfficialPluginChange::review(
            &self.store.load_code_plugins()?,
            &self.store.load_settings()?,
            enabled,
        )
        .map(PreparedOfficialPlugins::existing)
    }

    pub fn apply_official_plugins(
        &self,
        plan: &PreparedOfficialPlugins,
    ) -> Result<(CodePluginRegistry, Settings)> {
        self.apply_official_installations(plan)
    }
}

mod official;
pub use official::PreparedOfficialPlugins;

fn reject_install(actions: &[PluginChange]) -> Result<()> {
    if actions
        .iter()
        .any(|action| matches!(action, PluginChange::Install { .. }))
    {
        return Err(AppError::new(
            AppErrorKind::PermissionDenied,
            "Use a prepared package install to review and validate package bytes",
        ));
    }
    Ok(())
}
