use super::{IconPackage, original_package};
use crate::{AppError, AppErrorKind, Result, Settings, plugins::invalid};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledIconPackage {
    pub package: IconPackage,
    pub enabled: bool,
    pub bundled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IconRegistry {
    pub packages: Vec<InstalledIconPackage>,
    pub active: Option<String>,
}

impl IconRegistry {
    pub fn from_settings(settings: &Settings) -> Self {
        settings
            .values
            .get("iconPlugins")
            .map(|value| Self::from_value(value).expect("validated icon settings"))
            .unwrap_or_default()
    }

    pub(crate) fn from_value(value: &serde_json::Value) -> Result<Self> {
        let entries = value
            .as_object()
            .and_then(|v| v.get("packages"))
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| invalid("Icon registry requires a packages array"))?;
        if entries.len() > 16 {
            return Err(invalid("At most 16 icon packages can be installed"));
        }
        for entry in entries {
            if !entry.is_object() {
                return Err(invalid("Installed icon entries must be objects"));
            }
            super::validate_shape(&entry["package"])?;
        }
        let mut registry: Self = serde_json::from_value(value.clone())?;
        registry.validate()?;
        // build 38 曾把默认图标列为插件；只投影旧数据，不在读取时写回设置。
        registry
            .packages
            .retain(|p| p.package.id != original_package().id);
        if registry.active.as_deref() == Some(original_package().id.as_str()) {
            registry.active = None;
        }
        Ok(registry)
    }

    pub fn validate(&self) -> Result<()> {
        if self.packages.len() > 16 {
            return Err(invalid("At most 16 icon packages can be installed"));
        }
        let mut ids = HashSet::new();
        for entry in &self.packages {
            entry.package.validate()?;
            if !ids.insert(&entry.package.id) {
                return Err(invalid("Duplicate installed icon package ID"));
            }
        }
        if let Some(id) = &self.active {
            self.require_enabled(id)?;
        }
        if serde_json::to_vec(self)?.len() > 2 * 1024 * 1024 {
            return Err(invalid("Icon registry exceeds 2 MiB"));
        }
        Ok(())
    }

    pub fn install(&mut self, package: IconPackage, bundled: bool) -> Result<()> {
        package.validate()?;
        if package.id == original_package().id {
            return Err(invalid(
                "Default icons are built in and cannot be installed",
            ));
        }
        let mut next = self.clone();
        if let Some(entry) = next
            .packages
            .iter_mut()
            .find(|p| p.package.id == package.id)
        {
            if entry.bundled != bundled {
                return Err(invalid(
                    "Icon package source conflicts with installed package",
                ));
            }
            entry.package = package;
        } else {
            next.packages.push(InstalledIconPackage {
                package,
                enabled: true,
                bundled,
            });
        }
        next.validate()?;
        *self = next;
        Ok(())
    }

    pub fn select(&mut self, id: Option<&str>) -> Result<()> {
        // 旧工作台的原版 ID 等价于默认项，不再要求安装插件。
        let id = id.filter(|id| *id != original_package().id);
        if let Some(id) = id {
            self.require_enabled(id)?;
        }
        self.active = id.map(str::to_owned);
        Ok(())
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        self.packages
            .iter_mut()
            .find(|p| p.package.id == id)
            .ok_or_else(not_found)?
            .enabled = enabled;
        if !enabled && self.active.as_deref() == Some(id) {
            self.active = None;
        }
        Ok(())
    }

    pub fn uninstall(&mut self, id: &str) -> Result<()> {
        let entry = self
            .packages
            .iter()
            .find(|p| p.package.id == id)
            .ok_or_else(not_found)?;
        if entry.bundled {
            return Err(invalid("Bundled icon packages can only be disabled"));
        }
        self.packages.retain(|p| p.package.id != id);
        if self.active.as_deref() == Some(id) {
            self.active = None;
        }
        Ok(())
    }

    pub fn active_package(&self) -> &IconPackage {
        self.active
            .as_deref()
            .and_then(|id| {
                self.packages
                    .iter()
                    .find(|p| p.package.id == id && p.enabled)
            })
            .map(|p| &p.package)
            .unwrap_or_else(|| original_package())
    }

    fn require_enabled(&self, id: &str) -> Result<()> {
        if self
            .packages
            .iter()
            .any(|p| p.package.id == id && p.enabled)
        {
            Ok(())
        } else {
            Err(not_found())
        }
    }
}

fn not_found() -> AppError {
    AppError::new(AppErrorKind::NotFound, "Icon package is unavailable")
}
