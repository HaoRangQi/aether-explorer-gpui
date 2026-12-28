//! 可分享的工作台组合；不携带执行权限、代码包或窗口导航状态。
use crate::{
    AppError, AppErrorKind, Result, Settings,
    plugins::{
        CodePluginRegistry, PluginRegistry, invalid, sidebar::SidebarLayout, validate_id,
        validate_text,
    },
    theme_plugins::{ThemeRegistry, ThemeSelection},
};
use aether_plugin_protocol::{ContributionKind, ContributionRef};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};

const MAX_PROFILES: usize = 16;
const MAX_PROFILE_BYTES: usize = 256 * 1024;
const MAX_REGISTRY_BYTES: usize = 1024 * 1024;

/// 已存在的偏好字段；新增区域字段时须先在 Settings 定义并验证。
pub const WORKBENCH_SETTING_KEYS: &[&str] = &[
    "mode",
    "accentColor",
    "showMorePalettes",
    "surfaceSeed",
    "exactPaletteColors",
    "fontFamily",
    "fontSize",
    "fontWeight",
    "transparency",
    "enableMica",
    "enableLiquidGlass",
    "liquidGlassSource",
    "liquidGlassRange",
    "liquidGlassAutoContrast",
    "blurIntensity",
    "enableGradient",
    "wallpaperEnabled",
    "wallpaperUrl",
    "wallpaperBlur",
    "listZoom",
    "themeBindings",
    "themeLightTime",
    "themeDarkTime",
    "gridZoom",
    "columnZoom",
    "gridSize",
    "gridWidth",
    "gridHeight",
    "gridGap",
    "mediaGridWidth",
    "mediaGridHeight",
    "mediaGridLinked",
    "wheelZoomEnabled",
    "columnWidth",
    "columnHeight",
    "alternatingFileRows",
    "showPreviewPanel",
    "listDensity",
    "listColumns",
    "listColumnWidths",
    "listCheckboxes",
    "verticalTabs",
    "verticalTabsCollapsed",
    "verticalTabsWidth",
    "shortcutOverrides",
    "toolbarLayout",
    "colorIcon",
    "colorSelectedFg",
    "colorSelectedBg",
    "colorHoverFg",
    "colorHoverBg",
    "colorPanelBg",
    "colorTextPrimary",
    "colorTextSecondary",
    "colorBorder",
    "colorDivider",
    "colorShadow",
    "colorActiveIconBg",
    "colorTagSelected",
    "colorSearchBg",
    "colorAppBg",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkbenchProfile {
    pub id: String,
    pub name: String,
    pub settings: Map<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ThemeSelection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icons: Option<String>,
    pub sidebar: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sidebar_layout: Option<SidebarLayout>,
    pub command_order: Vec<String>,
    /// 旧版严格校验方案 JSON；扩展由 Store 同事务读写，分享时置于 v2 文档外层。
    #[serde(skip)]
    pub preferences: WorkbenchPreferences,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkbenchPreferences {
    pub hidden_commands: BTreeSet<String>,
    /// 缺键继承全局，null 固定内置，字符串只记录用户希望使用的预览入口。
    pub previews: BTreeMap<String, Option<String>>,
}

impl WorkbenchPreferences {
    pub(crate) fn is_empty(&self) -> bool {
        self.hidden_commands.is_empty() && self.previews.is_empty()
    }

    fn validate(&self) -> Result<()> {
        use aether_plugin_protocol::{valid_plugin_id, validate_local_id};
        let valid = |id: &String| {
            id.split_once(':').is_some_and(|(plugin, local)| {
                valid_plugin_id(plugin) && validate_local_id(local).is_ok()
            })
        };
        if self.hidden_commands.len() > 256
            || !self.hidden_commands.iter().all(valid)
            || self.previews.len() > 128
            || self.previews.iter().any(|(ext, id)| {
                !crate::plugins::valid_extension(ext) || id.as_ref().is_some_and(|id| !valid(id))
            })
        {
            return Err(invalid("Invalid workbench menu or preview preferences"));
        }
        Ok(())
    }

    fn stored_bytes(&self) -> Result<usize> {
        if self.is_empty() {
            return Ok(0);
        }
        Ok(serde_json::to_vec(self)?.len())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkbenchProfiles {
    #[serde(skip)]
    pub revision: u64,
    pub profiles: Vec<WorkbenchProfile>,
    /// None 是不可删除的内置默认工作台。
    pub active: Option<String>,
}

#[derive(Clone, Debug)]
pub struct WorkbenchApply {
    pub settings: Settings,
    pub missing_plugins: Vec<String>,
    pub command_order: Vec<String>,
    /// 仅由 Store 用同一事务的代码注册表填充；纯设置投影没有代码快照。
    pub command_diagnostics: Vec<WorkbenchCommandDiagnostic>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkbenchCommandDiagnostic {
    pub command_id: String,
    pub status: WorkbenchCommandStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkbenchCommandStatus {
    MissingPlugin { plugin_id: String },
    Disabled,
    MissingCommand,
    Ready { effective_id: String },
}

/// 保存的顺序是用户意图。诊断按相同顺序投影，不替换入口、不携带执行授权。
pub fn command_diagnostics(
    order: &[String],
    registry: &CodePluginRegistry,
) -> Vec<WorkbenchCommandDiagnostic> {
    order
        .iter()
        .map(|command_id| WorkbenchCommandDiagnostic {
            command_id: command_id.clone(),
            status: command_status(command_id, registry),
        })
        .collect()
}

fn command_status(id: &str, registry: &CodePluginRegistry) -> WorkbenchCommandStatus {
    use WorkbenchCommandStatus::*;
    // 旧方案允许不带包名的标识；保留原值，不按标题或 handler 猜测。
    let Some((plugin_id, contribution_id)) = id.split_once(':') else {
        return MissingCommand;
    };
    let Some(plugin) = registry
        .installed
        .iter()
        .find(|p| p.manifest.id == plugin_id)
    else {
        return MissingPlugin {
            plugin_id: plugin_id.to_owned(),
        };
    };
    if !plugin.enabled {
        return Disabled;
    }
    let requested = ContributionRef {
        kind: ContributionKind::Command,
        plugin_id: plugin_id.to_owned(),
        contribution_id: contribution_id.to_owned(),
    };
    match registry.effective_contribution(&requested) {
        Ok(actual) => Ready {
            effective_id: actual
                .plugin
                .manifest
                .qualified_command_id(&actual.contribution.contribution_id),
        },
        Err(_) => MissingCommand,
    }
}

impl WorkbenchApply {
    pub(crate) fn resolve_commands(&mut self, registry: &CodePluginRegistry) {
        self.command_diagnostics = command_diagnostics(&self.command_order, registry);
        for diagnostic in &self.command_diagnostics {
            if let WorkbenchCommandStatus::MissingPlugin { plugin_id } = &diagnostic.status
                && !self.missing_plugins.contains(plugin_id)
            {
                self.missing_plugins.push(plugin_id.clone());
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProfileDocument {
    schema_version: u32,
    profile: WorkbenchProfile,
    #[serde(
        default,
        deserialize_with = "present_preferences",
        skip_serializing_if = "Option::is_none"
    )]
    preferences: Option<WorkbenchPreferences>,
}

fn present_preferences<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<WorkbenchPreferences>, D::Error> {
    WorkbenchPreferences::deserialize(d).map(Some)
}

impl WorkbenchProfile {
    pub fn capture(
        id: String,
        name: String,
        current: &Settings,
        command_order: Vec<String>,
    ) -> Result<Self> {
        current.validate()?;
        let sidebar = PluginRegistry::from_settings(current);
        let themes = ThemeRegistry::from_settings(current);
        let theme = themes
            .active
            .as_ref()
            .zip(themes.active_palette())
            .map(|(active, palette)| ThemeSelection {
                plugin_id: active.plugin_id.clone(),
                palette_id: active.palette_id.clone(),
                seed: palette.seed.clone(),
            });
        let profile = Self {
            id,
            name,
            settings: current
                .values
                .iter()
                .filter(|(key, _)| WORKBENCH_SETTING_KEYS.contains(&key.as_str()))
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
            theme,
            icons: crate::icon_plugins::IconRegistry::from_settings(current).active,
            sidebar_layout: sidebar.active_layout().cloned(),
            sidebar: sidebar.active,
            command_order,
            preferences: WorkbenchPreferences::default(),
        };
        profile.validate()?;
        Ok(profile)
    }

    pub fn validate(&self) -> Result<()> {
        validate_id(&self.id)?;
        validate_text(&self.name, 120, "workbench name")?;
        if let Some(theme) = &self.theme {
            theme.validate()?;
        }
        if let Some(sidebar) = &self.sidebar {
            validate_id(sidebar)?;
        }
        if let Some(icons) = &self.icons {
            validate_id(icons)?;
        }
        if let Some(layout) = &self.sidebar_layout {
            if self.sidebar.is_none() {
                return Err(invalid("Workbench sidebar layout requires a plugin ID"));
            }
            layout.validate()?;
        }
        if self.command_order.len() > 256 {
            return Err(invalid("At most 256 workbench command IDs are supported"));
        }
        let mut commands = HashSet::new();
        for id in &self.command_order {
            if id.is_empty()
                || id.len() > 256
                || !commands.insert(id)
                || !id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b".:_-".contains(&c))
            {
                return Err(invalid(
                    "Workbench command IDs must be stable, unique identifiers",
                ));
            }
        }
        let mut settings = Settings::default();
        for (key, value) in &self.settings {
            if !WORKBENCH_SETTING_KEYS.contains(&key.as_str()) {
                return Err(invalid(format!(
                    "Preference {key} cannot be included in a workbench"
                )));
            }
            settings.values.insert(key.clone(), value.clone());
        }
        settings.validate()?;
        self.preferences.validate()?;
        if serde_json::to_vec(self)?.len() + self.preferences.stored_bytes()? > MAX_PROFILE_BYTES {
            return Err(invalid("Workbench profile exceeds 256 KiB"));
        }
        Ok(())
    }
}

impl WorkbenchProfiles {
    pub fn active_profile(&self) -> Option<&WorkbenchProfile> {
        let id = self.active.as_deref()?;
        self.profiles.iter().find(|profile| profile.id == id)
    }

    pub fn validate(&self) -> Result<()> {
        if self.profiles.len() > MAX_PROFILES {
            return Err(invalid("At most 16 workbench profiles can be saved"));
        }
        let mut ids = HashSet::new();
        let mut extra_bytes = 0;
        for profile in &self.profiles {
            profile.validate()?;
            extra_bytes += profile.preferences.stored_bytes()?;
            if !ids.insert(&profile.id) {
                return Err(invalid("Duplicate workbench profile ID"));
            }
        }
        if self.active.as_ref().is_some_and(|id| !ids.contains(id)) {
            return Err(invalid("Active workbench profile does not exist"));
        }
        if serde_json::to_vec(self)?.len() + extra_bytes > MAX_REGISTRY_BYTES {
            return Err(invalid("Workbench profiles exceed 1 MiB"));
        }
        Ok(())
    }

    pub fn upsert(&mut self, profile: WorkbenchProfile) -> Result<()> {
        profile.validate()?;
        let mut next = self.clone();
        if let Some(current) = next.profiles.iter_mut().find(|p| p.id == profile.id) {
            *current = profile;
        } else {
            next.profiles.push(profile);
        }
        next.validate()?;
        *self = next;
        Ok(())
    }

    pub fn activate(&mut self, id: Option<&str>) -> Result<()> {
        if let Some(id) = id {
            self.require(id)?;
        }
        self.active = id.map(str::to_owned);
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> Result<()> {
        self.require(id)?;
        self.profiles.retain(|p| p.id != id);
        if self.active.as_deref() == Some(id) {
            self.active = None;
        }
        Ok(())
    }

    pub fn export(&self, id: &str) -> Result<Vec<u8>> {
        let mut profile = self.require(id)?.clone();
        profile.validate()?;
        let preferences =
            (!profile.preferences.is_empty()).then(|| std::mem::take(&mut profile.preferences));
        let bytes = serde_json::to_vec_pretty(&ProfileDocument {
            schema_version: if preferences.is_some() { 2 } else { 1 },
            profile,
            preferences,
        })?;
        if bytes.len() > MAX_PROFILE_BYTES {
            return Err(invalid("Workbench export exceeds 256 KiB"));
        }
        Ok(bytes)
    }

    pub fn import(&mut self, bytes: &[u8]) -> Result<String> {
        if bytes.len() > MAX_PROFILE_BYTES {
            return Err(invalid("Workbench import exceeds 256 KiB"));
        }
        let mut document: ProfileDocument = serde_json::from_slice(bytes)?;
        match (document.schema_version, document.preferences) {
            (1, None) => {}
            (2, Some(preferences)) => document.profile.preferences = preferences,
            _ => {
                return Err(invalid(
                    "Invalid workbench document; expected v1 or v2 with preferences",
                ));
            }
        }
        let id = document.profile.id.clone();
        self.upsert(document.profile)?;
        Ok(id)
    }

    /// 返回可沿原 Settings CAS 保存的配置；不授予权限，不安装任何依赖。
    pub fn apply(&self, current: &Settings) -> Result<WorkbenchApply> {
        self.validate()?;
        current.validate()?;
        let profile = self
            .active
            .as_deref()
            .map(|id| self.require(id))
            .transpose()?;
        let defaults = Settings::default();
        let mut settings = current.clone();
        for key in WORKBENCH_SETTING_KEYS {
            match defaults.values.get(*key) {
                Some(value) => {
                    settings.values.insert((*key).into(), value.clone());
                }
                None => {
                    settings.values.remove(*key);
                }
            }
        }
        if let Some(profile) = profile {
            settings.values.extend(profile.settings.clone());
        }
        let mut sidebar = PluginRegistry::from_settings(current);
        let requested_sidebar = profile.and_then(|profile| profile.sidebar.as_deref());
        let mut missing_plugins = Vec::new();
        if let Some(id) = requested_sidebar
            && !sidebar.packages.iter().any(|package| package.id == id)
        {
            missing_plugins.push(id.to_owned());
            sidebar.activate(None)?;
        } else {
            if let Some(id) = requested_sidebar
                && let Some(layout) = profile.and_then(|profile| profile.sidebar_layout.as_ref())
            {
                sidebar.configure(id, layout.clone())?;
            }
            sidebar.activate(requested_sidebar)?;
        }
        settings.set("plugins", serde_json::to_value(sidebar)?)?;
        apply_theme(current, profile, &mut settings, &mut missing_plugins)?;
        let mut icons = crate::icon_plugins::IconRegistry::from_settings(current);
        let requested = profile.and_then(|p| p.icons.as_deref());
        if icons.select(requested).is_err() {
            if let Some(id) = requested {
                missing_plugins.push(id.to_owned());
            }
            icons.select(None)?;
        }
        settings.set("iconPlugins", serde_json::to_value(icons)?)?;
        Ok(WorkbenchApply {
            settings,
            missing_plugins,
            command_order: profile.map(|p| p.command_order.clone()).unwrap_or_default(),
            command_diagnostics: Vec::new(),
        })
    }

    fn require(&self, id: &str) -> Result<&WorkbenchProfile> {
        self.profiles.iter().find(|p| p.id == id).ok_or_else(|| {
            AppError::new(AppErrorKind::NotFound, "Workbench profile does not exist")
        })
    }
}

fn apply_theme(
    current: &Settings,
    profile: Option<&WorkbenchProfile>,
    settings: &mut Settings,
    missing_plugins: &mut Vec<String>,
) -> Result<()> {
    let mut themes = ThemeRegistry::from_settings(current);
    themes.clear();
    if let Some(theme) = profile.and_then(|profile| profile.theme.as_ref())
        && themes.select(&theme.plugin_id, &theme.palette_id).is_err()
    {
        if !missing_plugins.contains(&theme.plugin_id) {
            missing_plugins.push(theme.plugin_id.clone());
        }
        settings.set("accentColor", Value::String(theme.seed.clone()))?;
    }
    settings.set("themePlugins", serde_json::to_value(themes)?)
}
