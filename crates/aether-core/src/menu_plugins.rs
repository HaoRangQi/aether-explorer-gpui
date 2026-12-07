//! 声明式菜单提供方；复用宿主系统菜单动作，不执行包内代码。
use crate::{
    AppError, AppErrorKind, Result, Settings,
    plugins::{invalid, validate_id, validate_text},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_MENU_PACKAGE_BYTES: usize = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MenuSource {
    System,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MenuPackage {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub contributes: MenuContributions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MenuContributions {
    pub context_menu: MenuContribution,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MenuContribution {
    pub source: MenuSource,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledMenuPackage {
    pub package: MenuPackage,
    pub enabled: bool,
    pub bundled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MenuRegistry {
    pub packages: Vec<InstalledMenuPackage>,
}

pub fn bundled_package() -> MenuPackage {
    MenuPackage::parse(include_bytes!(
        "../../../plugins/menus/system-context-menu.json"
    ))
    .expect("validated bundled menu package")
}

impl MenuPackage {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_MENU_PACKAGE_BYTES {
            return Err(invalid("Menu package exceeds 16 KiB"));
        }
        let value: serde_json::Value = serde_json::from_slice(bytes)?;
        validate_object(&value)?;
        let package: Self = serde_json::from_value(value)?;
        package.validate()?;
        Ok(package)
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(invalid("Unsupported menu schemaVersion; expected 1"));
        }
        validate_id(&self.id)?;
        validate_text(&self.name, 120, "menu name")?;
        if !self.description.is_empty() {
            validate_text(&self.description, 2048, "menu description")?;
        }
        let parts = self.version.split('.').collect::<Vec<_>>();
        if self.version.len() > 32
            || parts.len() != 3
            || parts
                .iter()
                .any(|p| p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit()))
        {
            return Err(invalid("Menu version must use major.minor.patch"));
        }
        if serde_json::to_vec(self)?.len() > MAX_MENU_PACKAGE_BYTES {
            return Err(invalid("Menu package exceeds 16 KiB"));
        }
        Ok(())
    }
}

fn validate_object(value: &serde_json::Value) -> Result<()> {
    if !value.is_object()
        || !value["contributes"].is_object()
        || !value["contributes"]["contextMenu"].is_object()
    {
        return Err(invalid(
            "Menu package and contributions must be JSON objects",
        ));
    }
    Ok(())
}

impl MenuRegistry {
    /// 旧设置的 true 表示已选择系统菜单；首次读取保留该选择，后续写入归一化。
    pub fn from_settings(settings: &Settings) -> Self {
        if let Some(value) = settings.values.get("menuPlugins") {
            return Self::from_value(value).expect("validated menu settings");
        }
        if settings.bool("useSystemContextMenu") {
            Self {
                packages: vec![InstalledMenuPackage {
                    package: bundled_package(),
                    enabled: true,
                    bundled: true,
                }],
            }
        } else {
            Self::default()
        }
    }

    pub(crate) fn from_value(value: &serde_json::Value) -> Result<Self> {
        let entries = value
            .as_object()
            .and_then(|o| o.get("packages"))
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| invalid("Menu registry requires a packages array"))?;
        if entries.len() > 16 {
            return Err(invalid("At most 16 menu plugins can be installed"));
        }
        for entry in entries {
            if !entry.is_object() {
                return Err(invalid("Installed menu entries must be objects"));
            }
            validate_object(&entry["package"])?;
        }
        let registry: Self = serde_json::from_value(value.clone())?;
        registry.validate()?;
        Ok(registry)
    }

    pub fn validate(&self) -> Result<()> {
        if self.packages.len() > 16 {
            return Err(invalid("At most 16 menu plugins can be installed"));
        }
        let mut ids = HashSet::new();
        for p in &self.packages {
            p.package.validate()?;
            if !ids.insert(&p.package.id) {
                return Err(invalid("Duplicate installed menu plugin ID"));
            }
        }
        if self.packages.iter().filter(|p| p.enabled).count() > 1 {
            return Err(invalid("Only one menu provider may be enabled"));
        }
        if serde_json::to_vec(self)?.len() > 256 * 1024 {
            return Err(invalid("Menu plugin settings exceed 256 KiB"));
        }
        Ok(())
    }

    pub fn install(&mut self, package: MenuPackage, bundled: bool) -> Result<()> {
        package.validate()?;
        let mut next = self.clone();
        let id = package.id.clone();
        let installed = InstalledMenuPackage {
            package,
            enabled: false,
            bundled,
        };
        if let Some(index) = next.packages.iter().position(|p| p.package.id == id) {
            next.packages[index] = installed;
        } else {
            next.packages.push(installed);
        }
        next.set_enabled(&id, true)?;
        next.validate()?;
        *self = next;
        Ok(())
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        let index = self
            .packages
            .iter()
            .position(|p| p.package.id == id)
            .ok_or_else(not_found)?;
        if enabled
            && let Some(other) = self
                .packages
                .iter()
                .find(|p| p.enabled && p.package.id != id)
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                format!(
                    "Menu is provided by {}; disable it before enabling {id}",
                    other.package.id
                ),
            )
            .with_code("menu.conflict"));
        }
        self.packages[index].enabled = enabled;
        Ok(())
    }

    pub fn uninstall(&mut self, id: &str) -> Result<()> {
        let index = self
            .packages
            .iter()
            .position(|p| p.package.id == id)
            .ok_or_else(not_found)?;
        self.packages.remove(index);
        Ok(())
    }

    pub fn uses_system_menu(&self) -> bool {
        self.packages.iter().any(|p| p.enabled)
    }

    pub(crate) fn set_legacy_enabled(&mut self, enabled: bool) -> Result<()> {
        if enabled && !self.uses_system_menu() {
            if let Some(first) = self.packages.first() {
                let id = first.package.id.clone();
                self.set_enabled(&id, true)?;
            } else {
                self.install(bundled_package(), true)?;
            }
        } else if !enabled {
            for p in &mut self.packages {
                p.enabled = false;
            }
        }
        Ok(())
    }
}

fn not_found() -> AppError {
    AppError::new(AppErrorKind::NotFound, "Menu plugin is not installed")
}
