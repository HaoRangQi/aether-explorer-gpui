//! 声明式插件包与配置；持久化仍由 Settings/Store 统一负责。
mod code;
mod official;
mod resolution;
mod reviewed;
mod selection;
pub mod sidebar;
pub(crate) use code::valid_extension;
pub use code::{CodePluginRegistry, CodePluginVersion, InstalledCodePlugin, PluginSource};
pub use official::{OfficialPluginCatalog, OfficialPluginChange};
pub use resolution::{
    ContributionBinding, ContributionOverride, DormantReason, PluginRelationDiagnostic,
    ResolvedContribution,
};
pub use reviewed::{
    PluginChange, PluginChangePlan, PluginOverrideChange, PluginPackageImpact, PluginPackageState,
    PluginZipProviderChange,
};
pub use selection::{PluginKey, PluginKind, PluginSelectionImpact};

use crate::{AppError, AppErrorKind, Result, Settings};
use serde::{Deserialize, Serialize};
use sidebar::SidebarLayout;
use std::collections::{BTreeMap, BTreeSet, HashSet};

pub const MAX_PACKAGE_BYTES: usize = 256 * 1024;
pub const MAX_PACKAGES: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PluginPackage {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub contributes: Contributions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contributions {
    pub sidebar: SidebarLayout,
}

impl PluginPackage {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_PACKAGE_BYTES {
            return Err(invalid("Plugin package exceeds 256 KiB"));
        }
        let package: Self = serde_json::from_slice(bytes)
            .map_err(|error| invalid(format!("Invalid plugin package: {error}")))?;
        package.validate()?;
        Ok(package)
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(invalid("Unsupported plugin schemaVersion; expected 1"));
        }
        validate_id(&self.id)?;
        validate_text(&self.name, 120, "name")?;
        if self.description.len() > 2048 {
            return Err(invalid("Plugin description exceeds 2048 bytes"));
        }
        let parts = self.version.split('.').collect::<Vec<_>>();
        if self.version.len() > 32
            || parts.len() != 3
            || parts
                .iter()
                .any(|p| p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit()))
        {
            return Err(invalid("Plugin version must use major.minor.patch"));
        }
        self.contributes.sidebar.validate()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PluginRegistry {
    pub packages: Vec<PluginPackage>,
    pub active: Option<String>,
    pub configurations: BTreeMap<String, SidebarLayout>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub bundled: BTreeSet<String>,
}

impl PluginRegistry {
    pub fn from_settings(settings: &Settings) -> Self {
        // 旧 Settings 没有此字段；已存在字段经过 Settings::validate 验证。
        settings
            .values
            .get("plugins")
            .map(|value| serde_json::from_value(value.clone()).expect("validated plugin settings"))
            .unwrap_or_default()
    }

    pub fn validate(&self) -> Result<()> {
        if self.packages.len() > MAX_PACKAGES {
            return Err(invalid("At most 16 layout plugins can be installed"));
        }
        let mut ids = HashSet::new();
        for package in &self.packages {
            package.validate()?;
            if !ids.insert(&package.id) {
                return Err(invalid("Duplicate installed plugin ID"));
            }
        }
        if self.active.as_ref().is_some_and(|id| !ids.contains(id)) {
            return Err(invalid("Active plugin is not installed"));
        }
        if self.bundled.iter().any(|id| !ids.contains(id)) {
            return Err(invalid("Bundled plugin is not installed"));
        }
        for (id, layout) in &self.configurations {
            validate_id(id)?;
            layout.validate()?;
        }
        if serde_json::to_vec(self)
            .map_err(|e| invalid(e.to_string()))?
            .len()
            > 1024 * 1024
        {
            return Err(invalid("Plugin settings exceed 1 MiB"));
        }
        Ok(())
    }

    pub fn install(&mut self, package: PluginPackage) -> Result<()> {
        self.install_from(package, false)
    }

    /// 来源由宿主的随包安装入口传入，不能由插件清单声明。
    pub fn install_bundled(&mut self, package: PluginPackage) -> Result<()> {
        self.install_from(package, true)
    }

    pub fn is_bundled(&self, id: &str) -> bool {
        self.bundled.contains(id)
    }

    fn install_from(&mut self, package: PluginPackage, bundled: bool) -> Result<()> {
        package.validate()?;
        let mut next = self.clone();
        next.active = Some(package.id.clone());
        next.bundled.remove(&package.id);
        if bundled {
            next.bundled.insert(package.id.clone());
        }
        if let Some(current) = next.packages.iter_mut().find(|p| p.id == package.id) {
            *current = package;
        } else {
            next.packages.push(package);
        }
        next.validate()?;
        *self = next;
        Ok(())
    }

    pub fn activate(&mut self, id: Option<&str>) -> Result<()> {
        if id.is_some_and(|id| !self.packages.iter().any(|p| p.id == id)) {
            return Err(invalid("Plugin is not installed"));
        }
        self.active = id.map(str::to_owned);
        Ok(())
    }

    pub fn uninstall(&mut self, id: &str) {
        self.packages.retain(|p| p.id != id);
        self.bundled.remove(id);
        if self.active.as_deref() == Some(id) {
            self.active = None;
        }
    }

    pub fn layout(&self, id: &str) -> Option<&SidebarLayout> {
        let package = self.packages.iter().find(|p| p.id == id)?;
        Some(
            self.configurations
                .get(id)
                .unwrap_or(&package.contributes.sidebar),
        )
    }

    pub fn active_layout(&self) -> Option<&SidebarLayout> {
        self.layout(self.active.as_deref()?)
    }

    pub fn configure(&mut self, id: &str, layout: SidebarLayout) -> Result<()> {
        if !self.packages.iter().any(|p| p.id == id) {
            return Err(invalid("Plugin is not installed"));
        }
        layout.validate()?;
        let mut next = self.clone();
        next.configurations.insert(id.to_owned(), layout);
        next.validate()?;
        *self = next;
        Ok(())
    }

    pub fn reset(&mut self, id: &str) {
        self.configurations.remove(id);
    }

    pub fn export(&self, id: &str) -> Result<Vec<u8>> {
        let mut package = self
            .packages
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .ok_or_else(|| invalid("Plugin is not installed"))?;
        package.contributes.sidebar = self.layout(id).unwrap().clone();
        let bytes = serde_json::to_vec_pretty(&package).map_err(|e| invalid(e.to_string()))?;
        PluginPackage::parse(&bytes)?;
        Ok(bytes)
    }
}

pub(crate) fn invalid(message: impl Into<String>) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, message).with_code("plugin.invalid")
}

pub(crate) fn validate_id(id: &str) -> Result<()> {
    if id.is_empty()
        || id.len() > 100
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".-_".contains(&c))
    {
        return Err(invalid(
            "Plugin/item ID must contain 1–100 ASCII letters, digits, dots, hyphens or underscores",
        ));
    }
    Ok(())
}

pub(crate) fn validate_text(text: &str, max: usize, field: &str) -> Result<()> {
    if text.trim().is_empty() || text.len() > max || text.chars().any(char::is_control) {
        return Err(invalid(format!(
            "Invalid {field}: expected nonempty text up to {max} bytes without control characters"
        )));
    }
    Ok(())
}
