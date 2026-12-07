//! 官方批量启停只投影现有 Registry，提交仍属于 Store 的双 CAS 事务。
use super::{
    CodePluginRegistry, PluginChange, PluginChangePlan, PluginPackage, PluginRegistry, PluginSource,
};
use crate::{
    AppError, AppErrorKind, Result, Settings,
    material_plugins::{MaterialPackage, MaterialRegistry},
    theme_plugins::{ThemePackage, ThemeRegistry},
};

/// 仅由可信分发目录构造，代码包的真实字节仍由 runtime 的 prepared 对象持有。
#[derive(Default)]
pub struct OfficialPluginCatalog {
    pub sidebar: Vec<PluginPackage>,
    pub themes: Vec<ThemePackage>,
    pub materials: Vec<MaterialPackage>,
    pub code: Vec<(aether_plugin_protocol::PluginManifest, String)>,
}

#[derive(Clone)]
pub struct OfficialPluginChange {
    code: PluginChangePlan,
    pub(crate) settings: Settings,
    declarative: Vec<(String, bool, bool)>,
    installs: Vec<String>,
}

impl OfficialPluginChange {
    pub fn review_catalog(
        code: &CodePluginRegistry,
        settings: &Settings,
        catalog: &OfficialPluginCatalog,
    ) -> Result<Self> {
        let mut next = settings.clone();
        let mut installs = Vec::new();
        let occupied = |id: &str| {
            AppError::new(
                AppErrorKind::Conflict,
                format!(
                    "Official plugin {id} is occupied by a local package; resolve its source before enabling all"
                ),
            )
        };
        let mut sidebar = PluginRegistry::from_settings(settings);
        for package in &catalog.sidebar {
            if sidebar.packages.iter().any(|p| p.id == package.id) {
                if !sidebar.is_bundled(&package.id) {
                    return Err(occupied(&package.id));
                }
            } else {
                // 安装布局默认会激活；批量流程必须先保留原活动布局以检测第三方冲突。
                let active = sidebar.active.clone();
                sidebar.install_bundled(package.clone())?;
                sidebar.active = active;
                installs.push(package.id.clone());
            }
        }
        next.set("plugins", serde_json::to_value(sidebar)?)?;
        let mut themes = ThemeRegistry::from_settings(settings);
        for package in &catalog.themes {
            if let Some(installed) = themes.packages.iter().find(|p| p.package.id == package.id) {
                if !installed.bundled {
                    return Err(occupied(&package.id));
                }
            } else {
                themes.install(package.clone(), true)?;
                installs.push(package.id.clone());
            }
        }
        next.set("themePlugins", serde_json::to_value(themes)?)?;
        let mut materials = MaterialRegistry::from_settings(settings);
        for package in &catalog.materials {
            if let Some(installed) = materials
                .packages
                .iter()
                .find(|p| p.package.id == package.id)
            {
                if !installed.bundled {
                    return Err(occupied(&package.id));
                }
            } else {
                materials.install(package.clone(), true)?;
                installs.push(package.id.clone());
            }
        }
        next.set("materialPlugins", serde_json::to_value(materials)?)?;
        let mut projected = code.clone();
        let mut actions = Vec::new();
        for (manifest, hash) in &catalog.code {
            if let Some(installed) = projected
                .installed
                .iter()
                .find(|p| p.manifest.id == manifest.id)
            {
                if installed.source != PluginSource::Official {
                    return Err(occupied(&manifest.id));
                }
            } else {
                projected.install(manifest.clone(), hash.clone(), PluginSource::Official)?;
                actions.push(PluginChange::Install {
                    manifest: manifest.clone(),
                    package_hash: hash.clone(),
                    source: PluginSource::Official,
                });
            }
        }
        let mut plan = Self::review(&projected, &next, true)?;
        actions.extend_from_slice(plan.code.actions());
        plan.code = code.plan_change(actions, vec![])?;
        for (id, before, _) in &mut plan.declarative {
            if installs.contains(id) {
                *before = false;
            }
        }
        plan.installs = installs;
        Ok(plan)
    }

    pub fn review(code: &CodePluginRegistry, settings: &Settings, enabled: bool) -> Result<Self> {
        settings.validate()?;
        let mut next = settings.clone();
        let mut declarative = Vec::new();
        let mut sidebar = PluginRegistry::from_settings(settings);
        let official = sidebar
            .packages
            .iter()
            .filter(|p| sidebar.is_bundled(&p.id))
            .map(|p| p.id.clone())
            .collect::<Vec<_>>();
        if enabled && !official.is_empty() {
            if official.len() != 1
                || sidebar
                    .active
                    .as_ref()
                    .is_some_and(|id| !sidebar.is_bundled(id))
            {
                return Err(AppError::new(
                    AppErrorKind::Conflict,
                    "Choose one sidebar layout before enabling official plugins; a different layout is active",
                ));
            }
            sidebar.activate(Some(&official[0]))?;
        } else if sidebar
            .active
            .as_ref()
            .is_some_and(|id| sidebar.is_bundled(id))
        {
            sidebar.activate(None)?;
        }
        let before = PluginRegistry::from_settings(settings);
        for id in official {
            declarative.push((id.clone(), before.active.as_ref() == Some(&id), enabled));
        }
        next.set("plugins", serde_json::to_value(sidebar)?)?;
        let mut themes = ThemeRegistry::from_settings(settings);
        for installed in themes.packages.clone().into_iter().filter(|p| p.bundled) {
            let id = installed.package.id;
            declarative.push((id.clone(), installed.enabled, enabled));
            themes.set_enabled(&id, enabled)?;
        }
        next.set("themePlugins", serde_json::to_value(themes)?)?;
        let mut materials = MaterialRegistry::from_settings(settings);
        for installed in materials.packages.clone().into_iter().filter(|p| p.bundled) {
            let id = installed.package.id;
            declarative.push((id.clone(), installed.enabled, enabled));
            materials.set_enabled(&id, enabled)?;
        }
        next.set("materialPlugins", serde_json::to_value(materials)?)?;
        let mut actions = Vec::new();
        for package in code
            .installed
            .iter()
            .filter(|p| p.source == PluginSource::Official)
        {
            let id = package.manifest.id.clone();
            if enabled
                && let Some(other) = code.installed.iter().find(|other| {
                    other.manifest.id != id
                        && (other.enabled || other.source == PluginSource::Official)
                        && (package.manifest.conflicts.contains(&other.manifest.id)
                            || other.manifest.conflicts.contains(&id))
                })
            {
                return Err(AppError::new(AppErrorKind::Conflict, format!(
                    "Official plugin {id} conflicts with {}; disable or resolve that plugin before enabling all",
                    other.manifest.id,
                )).with_code("plugin.package_conflict"));
            }
            actions.push(PluginChange::Grant {
                plugin_id: id.clone(),
                granted: if enabled {
                    package.manifest.capabilities.clone()
                } else {
                    vec![]
                },
            });
            actions.push(PluginChange::SetEnabled {
                plugin_id: id,
                enabled,
            });
        }
        Ok(Self {
            code: code.plan_change(actions, vec![])?,
            settings: next,
            declarative,
            installs: Vec::new(),
        })
    }

    pub fn code_plan(&self) -> &PluginChangePlan {
        &self.code
    }

    pub fn declarative_changes(&self) -> &[(String, bool, bool)] {
        &self.declarative
    }

    pub fn declarative_installs(&self) -> &[String] {
        &self.installs
    }
}
