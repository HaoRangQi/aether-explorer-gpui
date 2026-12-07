//! 声明式表面材质包；只选择宿主已有材质，不执行第三方代码。
use crate::{
    AppError, AppErrorKind, Result, Settings,
    plugins::{invalid, validate_id, validate_text},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_MATERIAL_PACKAGE_BYTES: usize = 16 * 1024;
const MAX_MATERIAL_PACKAGES: usize = 16;
const MAX_REGISTRY_BYTES: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MaterialSource {
    Native,
    Wallpaper,
}

impl MaterialSource {
    pub fn id(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Wallpaper => "wallpaper",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MaterialPackage {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub contributes: MaterialContributions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialContributions {
    pub material: MaterialContribution,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialContribution {
    pub source: MaterialSource,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledMaterialPackage {
    pub package: MaterialPackage,
    pub enabled: bool,
    pub bundled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialRegistry {
    pub packages: Vec<InstalledMaterialPackage>,
}

impl MaterialPackage {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_MATERIAL_PACKAGE_BYTES {
            return Err(invalid("Material package exceeds 16 KiB"));
        }
        let shape: serde_json::Value = serde_json::from_slice(bytes)
            .map_err(|error| invalid(format!("Invalid material package: {error}")))?;
        Self::validate_object(&shape)?;
        let package: Self = serde_json::from_slice(bytes)
            .map_err(|error| invalid(format!("Invalid material package: {error}")))?;
        package.validate()?;
        Ok(package)
    }

    fn validate_object(value: &serde_json::Value) -> Result<()> {
        if !value.is_object()
            || !value["contributes"].is_object()
            || !value["contributes"]["material"].is_object()
        {
            return Err(invalid(
                "Material package and contributions must be JSON objects",
            ));
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(invalid("Unsupported material schemaVersion; expected 1"));
        }
        validate_id(&self.id)?;
        validate_text(&self.name, 120, "material name")?;
        if !self.description.is_empty() {
            validate_text(&self.description, 2048, "material description")?;
        }
        let parts = self.version.split('.').collect::<Vec<_>>();
        if self.version.len() > 32
            || parts.len() != 3
            || parts
                .iter()
                .any(|part| part.is_empty() || !part.bytes().all(|c| c.is_ascii_digit()))
        {
            return Err(invalid("Material version must use major.minor.patch"));
        }
        if serde_json::to_vec(self)?.len() > MAX_MATERIAL_PACKAGE_BYTES {
            return Err(invalid("Material package exceeds 16 KiB"));
        }
        Ok(())
    }
}

impl MaterialRegistry {
    /// Settings 须先通过 validate；旧设置缺少字段时是空库，不隐式安装。
    pub fn from_settings(settings: &Settings) -> Self {
        settings
            .values
            .get("materialPlugins")
            .map(|value| {
                serde_json::from_value(value.clone()).expect("validated material settings")
            })
            .unwrap_or_default()
    }

    pub(crate) fn from_value(value: &serde_json::Value) -> Result<Self> {
        let packages = value
            .as_object()
            .and_then(|object| object.get("packages"))
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| {
                invalid("Material registry requires a packages array in a JSON object")
            })?;
        if packages.len() > MAX_MATERIAL_PACKAGES {
            return Err(invalid("At most 16 material plugins can be installed"));
        }
        for installed in packages {
            if !installed.is_object() {
                return Err(invalid("Installed material entries must be JSON objects"));
            }
            MaterialPackage::validate_object(&installed["package"])?;
        }
        let registry: Self = serde_json::from_value(value.clone())
            .map_err(|error| invalid(format!("Invalid materialPlugins settings: {error}")))?;
        registry.validate()?;
        Ok(registry)
    }

    pub fn validate(&self) -> Result<()> {
        if self.packages.len() > MAX_MATERIAL_PACKAGES {
            return Err(invalid("At most 16 material plugins can be installed"));
        }
        let mut ids = HashSet::new();
        let mut enabled = HashSet::new();
        for installed in &self.packages {
            installed.package.validate()?;
            if !ids.insert(&installed.package.id) {
                return Err(invalid("Duplicate installed material plugin ID"));
            }
            if installed.enabled && !enabled.insert(installed.package.contributes.material.source) {
                return Err(invalid(
                    "Only one material provider per source may be enabled",
                ));
            }
        }
        if serde_json::to_vec(self)?.len() > MAX_REGISTRY_BYTES {
            return Err(invalid("Material plugin settings exceed 256 KiB"));
        }
        Ok(())
    }

    /// 官方来源仅由宿主入口传入；安装默认启用，同来源冲突原子拒绝。
    pub fn install(&mut self, package: MaterialPackage, bundled: bool) -> Result<()> {
        package.validate()?;
        let mut next = self.clone();
        let id = package.id.clone();
        let index = next.packages.iter().position(|item| item.package.id == id);
        let installed = InstalledMaterialPackage {
            package,
            enabled: false,
            bundled,
        };
        if let Some(index) = index {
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
            .position(|item| item.package.id == id)
            .ok_or_else(material_not_found)?;
        let source = self.packages[index].package.contributes.material.source;
        if enabled
            && let Some(conflict) = self.packages.iter().find(|item| {
                item.enabled
                    && item.package.id != id
                    && item.package.contributes.material.source == source
            })
        {
            return Err(AppError::new(AppErrorKind::Conflict, format!(
                "Material source {} is provided by {}; disable that plugin before enabling {id}",
                source.id(), conflict.package.id,
            )).with_code("material.conflict"));
        }
        self.packages[index].enabled = enabled;
        Ok(())
    }

    pub fn uninstall(&mut self, id: &str) -> Result<()> {
        let index = self
            .packages
            .iter()
            .position(|item| item.package.id == id)
            .ok_or_else(material_not_found)?;
        self.packages.remove(index);
        Ok(())
    }

    pub fn has_installed(&self) -> bool {
        !self.packages.is_empty()
    }

    pub fn is_source_installed(&self, source: MaterialSource) -> bool {
        self.packages
            .iter()
            .any(|item| item.package.contributes.material.source == source)
    }

    pub fn is_source_enabled(&self, source: MaterialSource) -> bool {
        self.packages
            .iter()
            .any(|item| item.enabled && item.package.contributes.material.source == source)
    }
}

fn material_not_found() -> AppError {
    AppError::new(AppErrorKind::NotFound, "Material plugin is not installed")
}
