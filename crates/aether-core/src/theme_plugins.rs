//! 独立声明式主题包；持久化沿用 Settings CAS，不执行任何插件代码。
use crate::{
    AppError, AppErrorKind, Result, Settings,
    plugins::{invalid, validate_id, validate_text},
    settings::valid_color,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
mod colors;
pub use colors::ThemeColors;

pub const MAX_THEME_PACKAGE_BYTES: usize = 256 * 1024;
const MAX_THEME_PACKAGES: usize = 16;
const MAX_PALETTES: usize = 128;
const MAX_REGISTRY_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemePackage {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub contributes: ThemeContributions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeContributions {
    pub palettes: Vec<ThemePalette>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemePalette {
    pub id: String,
    pub name: String,
    pub seed: String,
    #[serde(default)]
    pub category: ThemeCategory,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface_seed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colors: Option<ThemeColors>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThemeCategory {
    #[default]
    Traditional,
    Contrast,
    Inspiration,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemeReference {
    pub plugin_id: String,
    pub palette_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemeSelection {
    pub plugin_id: String,
    pub palette_id: String,
    pub seed: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledThemePackage {
    pub package: ThemePackage,
    pub enabled: bool,
    pub bundled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeRegistry {
    pub packages: Vec<InstalledThemePackage>,
    pub active: Option<ThemeReference>,
}

impl ThemePackage {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_THEME_PACKAGE_BYTES {
            return Err(invalid("Theme package exceeds 256 KiB"));
        }
        let package: Self = serde_json::from_slice(bytes)
            .map_err(|error| invalid(format!("Invalid theme package: {error}")))?;
        package.validate()?;
        Ok(package)
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(invalid("Unsupported theme schemaVersion; expected 1"));
        }
        validate_id(&self.id)?;
        validate_text(&self.name, 120, "theme name")?;
        if !self.description.is_empty() {
            validate_text(&self.description, 2048, "theme description")?;
        }
        let parts = self.version.split('.').collect::<Vec<_>>();
        if self.version.len() > 32
            || parts.len() != 3
            || parts
                .iter()
                .any(|part| part.is_empty() || !part.bytes().all(|c| c.is_ascii_digit()))
        {
            return Err(invalid("Theme version must use major.minor.patch"));
        }
        if self.contributes.palettes.is_empty() || self.contributes.palettes.len() > MAX_PALETTES {
            return Err(invalid("Theme package requires 1..=128 palettes"));
        }
        let mut ids = HashSet::new();
        for palette in &self.contributes.palettes {
            validate_id(&palette.id)?;
            validate_text(&palette.name, 120, "palette name")?;
            validate_seed(&palette.seed)?;
            if let Some(surface) = &palette.surface_seed {
                validate_seed(surface)?;
            }
            match palette.category {
                ThemeCategory::Contrast | ThemeCategory::Inspiration
                    if palette
                        .surface_seed
                        .as_ref()
                        .is_none_or(|surface| surface.eq_ignore_ascii_case(&palette.seed)) =>
                {
                    return Err(invalid(
                        "Contrast and inspiration themes require a different surfaceSeed",
                    ));
                }
                ThemeCategory::Traditional if palette.surface_seed.is_some() => {
                    return Err(invalid(
                        "surfaceSeed requires the contrast or inspiration category",
                    ));
                }
                _ => {}
            }
            match (&palette.colors, palette.category) {
                (Some(colors), ThemeCategory::Inspiration) => colors.validate()?,
                (None, ThemeCategory::Inspiration) => {
                    return Err(invalid("Inspiration theme requires colors"));
                }
                (Some(_), _) => return Err(invalid("colors requires the inspiration category")),
                (None, _) => {}
            }
            if !ids.insert(&palette.id) {
                return Err(invalid("Duplicate theme palette ID"));
            }
        }
        if serde_json::to_vec(self)?.len() > MAX_THEME_PACKAGE_BYTES {
            return Err(invalid("Theme package exceeds 256 KiB"));
        }
        Ok(())
    }
}

impl ThemeSelection {
    pub(crate) fn validate(&self) -> Result<()> {
        validate_id(&self.plugin_id)?;
        validate_id(&self.palette_id)?;
        validate_seed(&self.seed)
    }
}

impl ThemeRegistry {
    /// settings 须先通过 Settings::validate；旧设置缺少此字段时返回空库。
    pub fn from_settings(settings: &Settings) -> Self {
        settings
            .values
            .get("themePlugins")
            .map(|value| serde_json::from_value(value.clone()).expect("validated theme settings"))
            .unwrap_or_default()
    }

    pub fn validate(&self) -> Result<()> {
        if self.packages.len() > MAX_THEME_PACKAGES {
            return Err(invalid("At most 16 theme plugins can be installed"));
        }
        let mut ids = HashSet::new();
        for installed in &self.packages {
            installed.package.validate()?;
            if !ids.insert(&installed.package.id) {
                return Err(invalid("Duplicate installed theme plugin ID"));
            }
        }
        if let Some(active) = &self.active {
            validate_id(&active.plugin_id)?;
            validate_id(&active.palette_id)?;
            if self.active_palette().is_none() {
                return Err(invalid(
                    "Active theme palette must belong to an enabled installed theme",
                ));
            }
        }
        if serde_json::to_vec(self)?.len() > MAX_REGISTRY_BYTES {
            return Err(invalid("Theme plugin settings exceed 1 MiB"));
        }
        Ok(())
    }

    /// bundled 只由宿主安装入口传入；主题内容不能声明安装来源。
    pub fn install(&mut self, package: ThemePackage, bundled: bool) -> Result<()> {
        package.validate()?;
        let mut next = self.clone();
        if let Some(current) = next
            .packages
            .iter_mut()
            .find(|p| p.package.id == package.id)
        {
            current.package = package;
            current.bundled = bundled;
            current.enabled = true;
        } else {
            next.packages.push(InstalledThemePackage {
                package,
                enabled: true,
                bundled,
            });
        }
        if next.active.is_some() && next.active_palette().is_none() {
            next.clear();
        }
        next.validate()?;
        *self = next;
        Ok(())
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        let installed = self
            .packages
            .iter_mut()
            .find(|p| p.package.id == id)
            .ok_or_else(theme_not_found)?;
        installed.enabled = enabled;
        if !enabled
            && self
                .active
                .as_ref()
                .is_some_and(|active| active.plugin_id == id)
        {
            self.clear();
        }
        Ok(())
    }

    pub fn select(&mut self, id: &str, palette_id: &str) -> Result<()> {
        self.activate(Some(ThemeReference {
            plugin_id: id.into(),
            palette_id: palette_id.into(),
        }))
    }

    pub fn activate(&mut self, selection: Option<ThemeReference>) -> Result<()> {
        if let Some(selection) = &selection {
            validate_id(&selection.plugin_id)?;
            validate_id(&selection.palette_id)?;
            if self.palette(selection).is_none() {
                return Err(invalid("Theme palette is not installed or enabled"));
            }
        }
        self.active = selection;
        Ok(())
    }

    pub fn clear(&mut self) {
        self.active = None;
    }

    pub fn uninstall(&mut self, id: &str) -> Result<()> {
        let index = self
            .packages
            .iter()
            .position(|p| p.package.id == id)
            .ok_or_else(theme_not_found)?;
        self.packages.remove(index);
        if self
            .active
            .as_ref()
            .is_some_and(|active| active.plugin_id == id)
        {
            self.clear();
        }
        Ok(())
    }

    pub fn active_palette(&self) -> Option<&ThemePalette> {
        self.palette(self.active.as_ref()?)
    }

    fn palette(&self, selection: &ThemeReference) -> Option<&ThemePalette> {
        self.packages
            .iter()
            .find(|installed| installed.enabled && installed.package.id == selection.plugin_id)?
            .package
            .contributes
            .palettes
            .iter()
            .find(|palette| palette.id == selection.palette_id)
    }
}

fn validate_seed(seed: &str) -> Result<()> {
    if seed.len() != 7 || !valid_color(seed) {
        return Err(invalid("Theme seed must use #RRGGBB"));
    }
    Ok(())
}

fn theme_not_found() -> AppError {
    AppError::new(AppErrorKind::NotFound, "Theme plugin is not installed")
}
