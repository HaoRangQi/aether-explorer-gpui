//! 批量安装仍持有审阅过的包字节；预检完成后只有一次双 CAS 提交。
use super::*;
use aether_core::plugins::OfficialPluginCatalog;
use std::collections::BTreeSet;

pub struct PreparedOfficialPlugins {
    plan: OfficialPluginChange,
    packages: Vec<Vec<u8>>,
}

impl PreparedOfficialPlugins {
    pub(super) fn existing(plan: OfficialPluginChange) -> Self {
        Self {
            plan,
            packages: Vec::new(),
        }
    }

    pub fn plan(&self) -> &OfficialPluginChange {
        &self.plan
    }
}

impl PluginService {
    pub fn review_official_installations(
        &self,
        catalog: &OfficialPluginCatalog,
        packages: &[Vec<u8>],
    ) -> Result<PreparedOfficialPlugins> {
        self.review_installations_filtered(catalog, packages, None)
    }

    pub fn review_selected_installations(
        &self,
        catalog: &OfficialPluginCatalog,
        packages: &[Vec<u8>],
        selected: &BTreeSet<String>,
    ) -> Result<PreparedOfficialPlugins> {
        self.review_installations_filtered(catalog, packages, Some(selected))
    }

    pub fn review_selected_plugins(
        &self,
        enabled: bool,
        selected: &BTreeSet<String>,
    ) -> Result<PreparedOfficialPlugins> {
        OfficialPluginChange::review_selection(
            &self.store.load_code_plugins()?,
            &self.store.load_settings()?,
            enabled,
            selected,
        )
        .map(PreparedOfficialPlugins::existing)
    }

    fn review_installations_filtered(
        &self,
        catalog: &OfficialPluginCatalog,
        packages: &[Vec<u8>],
        selected: Option<&BTreeSet<String>>,
    ) -> Result<PreparedOfficialPlugins> {
        let current = self.store.load_code_plugins()?;
        let mut catalog = OfficialPluginCatalog {
            sidebar: catalog.sidebar.clone(),
            themes: catalog.themes.clone(),
            materials: catalog.materials.clone(),
            menus: catalog.menus.clone(),
            languages: catalog.languages.clone(),
            icons: catalog.icons.clone(),
            code: Vec::new(),
        };
        let mut missing = Vec::new();
        for bytes in packages {
            let bundle = PluginBundle::parse(bytes)
                .map_err(|error| AppError::new(AppErrorKind::InvalidPath, error.to_string()))?;
            if selected.is_some_and(|ids| !ids.contains(&bundle.manifest.id)) {
                continue;
            }
            if !current
                .installed
                .iter()
                .any(|p| p.manifest.id == bundle.manifest.id)
            {
                missing.push(bytes.clone());
            }
            catalog.code.push((bundle.manifest, bundle.sha256));
        }
        let settings = self.store.load_settings()?;
        let plan = match selected {
            Some(selected) => OfficialPluginChange::review_catalog_selection(
                &current, &settings, &catalog, selected,
            )?,
            None => OfficialPluginChange::review_catalog(&current, &settings, &catalog)?,
        };
        Ok(PreparedOfficialPlugins {
            plan,
            packages: missing,
        })
    }

    pub fn apply_official_installations(
        &self,
        prepared: &PreparedOfficialPlugins,
    ) -> Result<(CodePluginRegistry, Settings)> {
        let _update = self
            .updates
            .lock()
            .map_err(|_| AppError::internal("Plugin update lock poisoned"))?;
        // 在启动 helper 前先检查代码快照，最终事务还会检查两个 revision。
        self.store
            .load_code_plugins()?
            .apply_change_plan(prepared.plan.code_plan())?;
        let result = (|| {
            for bytes in &prepared.packages {
                self.stage_and_check(bytes)?;
            }
            self.store.apply_official_plugin_change(&prepared.plan)
        })();
        match result {
            Ok(saved) => {
                self.stop_disabled(&saved.0);
                self.collect_unused(&saved.0);
                Ok(saved)
            }
            Err(error) => {
                if let Ok(registry) = self.store.load_code_plugins() {
                    self.collect_unused(&registry);
                }
                Err(error)
            }
        }
    }
}
