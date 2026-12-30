//! 多包变更只投影现有 Registry，提交仍属于 Store 的双 CAS 事务。
mod collection;
use super::{
    CodePluginRegistry, PluginChange, PluginChangePlan, PluginKey, PluginKind, PluginPackage,
    PluginRegistry, PluginSelectionImpact, PluginSource, selection::Selection,
};
use crate::{
    AppError, AppErrorKind, Result, Settings,
    icon_plugins::{IconPackage, IconRegistry},
    language_plugins::{self, LanguagePackage},
    material_plugins::{MaterialPackage, MaterialRegistry},
    menu_plugins::{MenuPackage, MenuRegistry},
    theme_plugins::{ThemePackage, ThemeRegistry},
};
use std::collections::BTreeSet;

/// 仅由可信分发目录构造，代码包的真实字节仍由 runtime 的 prepared 对象持有。
#[derive(Default)]
pub struct OfficialPluginCatalog {
    pub sidebar: Vec<PluginPackage>,
    pub themes: Vec<ThemePackage>,
    pub materials: Vec<MaterialPackage>,
    pub menus: Vec<MenuPackage>,
    pub languages: Vec<LanguagePackage>,
    pub icons: Vec<IconPackage>,
    pub code: Vec<(aether_plugin_protocol::PluginManifest, String)>,
}

#[derive(Clone)]
pub struct OfficialPluginChange {
    code: PluginChangePlan,
    pub(crate) settings: Settings,
    impacts: Vec<PluginSelectionImpact>,
    // 保留旧调用方的只读切片。身份判断和 UI 审阅均使用 impacts。
    declarative: Vec<(String, bool, bool)>,
    installs: Vec<String>,
}

impl OfficialPluginChange {
    pub fn review_catalog(
        code: &CodePluginRegistry,
        settings: &Settings,
        catalog: &OfficialPluginCatalog,
    ) -> Result<Self> {
        Self::review_catalog_filtered(code, settings, catalog, Selection::Official)
    }

    pub fn review_catalog_selection(
        code: &CodePluginRegistry,
        settings: &Settings,
        catalog: &OfficialPluginCatalog,
        selected: &BTreeSet<String>,
    ) -> Result<Self> {
        Self::review_catalog_filtered(code, settings, catalog, Selection::Ids(selected))
    }

    pub fn review_catalog_keys(
        code: &CodePluginRegistry,
        settings: &Settings,
        catalog: &OfficialPluginCatalog,
        selected: &BTreeSet<PluginKey>,
    ) -> Result<Self> {
        Self::review_catalog_filtered(code, settings, catalog, Selection::Keys(selected))
    }

    fn review_catalog_filtered(
        code: &CodePluginRegistry,
        settings: &Settings,
        catalog: &OfficialPluginCatalog,
        selected: Selection<'_>,
    ) -> Result<Self> {
        settings.validate()?;
        let includes = |kind, id: &str| selected.includes(&PluginKey::official(kind, id));
        let mut next = settings.clone();
        let mut installs = BTreeSet::new();
        let occupied = |id: &str| {
            AppError::new(
                AppErrorKind::Conflict,
                format!(
                    "Official plugin {id} is occupied by a local package; resolve its source before enabling all"
                ),
            )
        };
        let mut sidebar = PluginRegistry::from_settings(settings);
        for package in catalog
            .sidebar
            .iter()
            .filter(|p| includes(PluginKind::Sidebar, &p.id))
        {
            if sidebar.packages.iter().any(|p| p.id == package.id) {
                if !sidebar.is_bundled(&package.id) {
                    return Err(occupied(&package.id));
                }
            } else {
                // 安装布局默认会激活；批量流程必须先保留原活动布局以检测第三方冲突。
                let active = sidebar.active.clone();
                sidebar.install_bundled(package.clone())?;
                sidebar.active = active;
                installs.insert(PluginKey::official(PluginKind::Sidebar, &package.id));
            }
        }
        if sidebar != PluginRegistry::from_settings(settings) {
            next.set("plugins", serde_json::to_value(sidebar)?)?;
        }
        let mut themes = ThemeRegistry::from_settings(settings);
        for package in catalog
            .themes
            .iter()
            .filter(|p| includes(PluginKind::Theme, &p.id))
        {
            if let Some(installed) = themes.packages.iter().find(|p| p.package.id == package.id) {
                if !installed.bundled {
                    return Err(occupied(&package.id));
                }
            } else {
                themes.install(package.clone(), true)?;
                installs.insert(PluginKey::official(PluginKind::Theme, &package.id));
            }
        }
        if themes != ThemeRegistry::from_settings(settings) {
            next.set("themePlugins", serde_json::to_value(themes)?)?;
        }
        let mut materials = MaterialRegistry::from_settings(settings);
        for package in catalog
            .materials
            .iter()
            .filter(|p| includes(PluginKind::Material, &p.id))
        {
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
                installs.insert(PluginKey::official(PluginKind::Material, &package.id));
            }
        }
        if materials != MaterialRegistry::from_settings(settings) {
            next.set("materialPlugins", serde_json::to_value(materials)?)?;
        }
        let mut menus = MenuRegistry::from_settings(settings);
        for package in catalog
            .menus
            .iter()
            .filter(|p| includes(PluginKind::Menu, &p.id))
        {
            if let Some(installed) = menus.packages.iter().find(|p| p.package.id == package.id) {
                if !installed.bundled {
                    return Err(occupied(&package.id));
                }
            } else {
                menus.install(package.clone(), true)?;
                installs.insert(PluginKey::official(PluginKind::Menu, &package.id));
            }
        }
        if menus != MenuRegistry::from_settings(settings) {
            next.set("menuPlugins", serde_json::to_value(menus)?)?;
        }
        for package in catalog
            .languages
            .iter()
            .filter(|p| includes(PluginKind::Language, &p.id))
        {
            if let Some(installed) = language_plugins::options(&next)
                .iter()
                .find(|p| language_plugins::plugin_id(p) == package.id)
            {
                if installed["bundled"] != true {
                    return Err(occupied(&package.id));
                }
            } else {
                language_plugins::install(&mut next, package, true)?;
                installs.insert(PluginKey::official(PluginKind::Language, &package.id));
            }
        }
        let mut icons = IconRegistry::from_settings(settings);
        for package in catalog
            .icons
            .iter()
            .filter(|p| includes(PluginKind::Icon, &p.id))
        {
            if let Some(installed) = icons.packages.iter().find(|p| p.package.id == package.id) {
                if !installed.bundled {
                    return Err(occupied(&package.id));
                }
            } else {
                icons.install(package.clone(), true)?;
                installs.insert(PluginKey::official(PluginKind::Icon, &package.id));
            }
        }
        if icons != IconRegistry::from_settings(settings) {
            next.set("iconPlugins", serde_json::to_value(icons)?)?;
        }
        let mut projected = code.clone();
        let mut actions = Vec::new();
        for (manifest, hash) in catalog
            .code
            .iter()
            .filter(|(p, _)| includes(PluginKind::Code, &p.id))
        {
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
                installs.insert(PluginKey::official(PluginKind::Code, &manifest.id));
                actions.push(PluginChange::Install {
                    manifest: manifest.clone(),
                    package_hash: hash.clone(),
                    source: PluginSource::Official,
                });
            }
        }
        let mut plan = Self::review_filtered(&projected, &next, true, selected, &installs)?;
        actions.extend_from_slice(plan.code.actions());
        plan.code = code.plan_change(actions, vec![])?;
        Ok(plan)
    }

    pub fn review(code: &CodePluginRegistry, settings: &Settings, enabled: bool) -> Result<Self> {
        Self::review_filtered(
            code,
            settings,
            enabled,
            Selection::Official,
            &BTreeSet::new(),
        )
    }

    pub fn review_selection(
        code: &CodePluginRegistry,
        settings: &Settings,
        enabled: bool,
        selected: &BTreeSet<String>,
    ) -> Result<Self> {
        Self::review_filtered(
            code,
            settings,
            enabled,
            Selection::Ids(selected),
            &BTreeSet::new(),
        )
    }

    pub fn review_keys(
        code: &CodePluginRegistry,
        settings: &Settings,
        enabled: bool,
        selected: &BTreeSet<PluginKey>,
    ) -> Result<Self> {
        Self::review_filtered(
            code,
            settings,
            enabled,
            Selection::Keys(selected),
            &BTreeSet::new(),
        )
    }

    fn review_filtered(
        code: &CodePluginRegistry,
        settings: &Settings,
        enabled: bool,
        selected: Selection<'_>,
        installs: &BTreeSet<PluginKey>,
    ) -> Result<Self> {
        settings.validate()?;
        let mut next = settings.clone();
        let mut impacts = Vec::new();
        let mut include = |key: PluginKey, active| {
            if !selected.includes(&key) {
                return false;
            }
            impacts.push(PluginSelectionImpact {
                before: (!installs.contains(&key)).then_some(active),
                key,
                after: enabled,
            });
            true
        };
        let mut sidebar = PluginRegistry::from_settings(settings);
        let official = sidebar
            .packages
            .iter()
            .filter(|p| {
                include(
                    PluginKey::declarative(PluginKind::Sidebar, sidebar.is_bundled(&p.id), &p.id),
                    sidebar.active.as_ref() == Some(&p.id),
                )
            })
            .map(|p| p.id.clone())
            .collect::<Vec<_>>();
        if enabled && !official.is_empty() {
            if official.len() != 1
                || sidebar
                    .active
                    .as_ref()
                    .is_some_and(|id| !official.contains(id))
            {
                return Err(AppError::new(
                    AppErrorKind::Conflict,
                    "Choose one sidebar layout before enabling official plugins; a different layout is active",
                ));
            }
            sidebar.activate(Some(&official[0]))?;
        } else if !enabled
            && sidebar
                .active
                .as_ref()
                .is_some_and(|id| official.contains(id))
        {
            sidebar.activate(None)?;
        }
        if sidebar != PluginRegistry::from_settings(settings) {
            next.set("plugins", serde_json::to_value(sidebar)?)?;
        }
        let mut themes = ThemeRegistry::from_settings(settings);
        for installed in themes.packages.clone() {
            let id = &installed.package.id;
            if include(
                PluginKey::declarative(PluginKind::Theme, installed.bundled, id),
                installed.enabled,
            ) {
                themes.set_enabled(id, enabled)?;
            }
        }
        if themes != ThemeRegistry::from_settings(settings) {
            next.set("themePlugins", serde_json::to_value(themes)?)?;
        }
        let mut materials = MaterialRegistry::from_settings(settings);
        for installed in materials.packages.clone() {
            let id = &installed.package.id;
            if include(
                PluginKey::declarative(PluginKind::Material, installed.bundled, id),
                installed.enabled,
            ) {
                materials.set_enabled(id, enabled)?;
            }
        }
        if materials != MaterialRegistry::from_settings(settings) {
            next.set("materialPlugins", serde_json::to_value(materials)?)?;
        }
        let mut menus = MenuRegistry::from_settings(settings);
        for installed in menus.packages.clone() {
            let id = &installed.package.id;
            if include(
                PluginKey::declarative(PluginKind::Menu, installed.bundled, id),
                installed.enabled,
            ) {
                menus.set_enabled(id, enabled)?;
            }
        }
        if menus != MenuRegistry::from_settings(settings) {
            next.set("menuPlugins", serde_json::to_value(menus)?)?;
        }
        for installed in language_plugins::options(settings)
            .iter()
            .filter(|p| language_plugins::is_plugin(p))
        {
            let id = language_plugins::plugin_id(installed);
            if include(
                PluginKey::declarative(PluginKind::Language, installed["bundled"] == true, &id),
                installed["enabled"] == true,
            ) {
                language_plugins::set_enabled(&mut next, &id, enabled)?;
            }
        }
        let mut skins = crate::skin_plugins::SkinRegistry::from_settings(settings);
        for item in skins.packages.clone() {
            let id = &item.package.id;
            if include(
                PluginKey::declarative(PluginKind::Skin, skins.is_bundled(id), id),
                item.enabled,
            ) {
                skins.change(id, Some(enabled))?;
            }
        }
        if skins != crate::skin_plugins::SkinRegistry::from_settings(settings) {
            next.set("skinPlugins", serde_json::to_value(skins)?)?;
        }
        let mut icons = IconRegistry::from_settings(settings);
        for installed in icons.packages.clone() {
            let id = &installed.package.id;
            if include(
                PluginKey::declarative(PluginKind::Icon, installed.bundled, id),
                installed.enabled,
            ) {
                icons.set_enabled(id, enabled)?;
            }
        }
        if icons != IconRegistry::from_settings(settings) {
            next.set("iconPlugins", serde_json::to_value(icons)?)?;
        }
        let mut actions = Vec::new();
        for package in &code.installed {
            if !include(
                PluginKey::new(PluginKind::Code, package.source, &package.manifest.id),
                package.enabled,
            ) {
                continue;
            }
            let id = package.manifest.id.clone();
            if enabled
                && let Some(other) = code.installed.iter().find(|other| {
                    other.manifest.id != id
                        && (other.enabled
                            || selected.includes(&PluginKey::new(
                                PluginKind::Code,
                                other.source,
                                &other.manifest.id,
                            )))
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
        selected.validate(&impacts)?;
        let mut declarative = Vec::new();
        let mut installs = Vec::new();
        for impact in impacts.iter().filter(|i| i.key.kind != PluginKind::Code) {
            if impact.before.is_none() {
                installs.push(impact.key.id.clone());
            }
            declarative.push((
                impact.key.id.clone(),
                impact.before.unwrap_or(false),
                impact.after,
            ));
        }
        Ok(Self {
            code: code.plan_change(actions, vec![])?,
            settings: next,
            impacts,
            declarative,
            installs,
        })
    }

    pub fn impacts(&self) -> &[PluginSelectionImpact] {
        &self.impacts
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
