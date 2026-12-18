//! 声明式材质包。窗口来源复用平台能力，组件样式由包提供。
use crate::{
    AppError, AppErrorKind, Result, Settings,
    plugins::{invalid, validate_id, validate_text},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_MATERIAL_PACKAGE_BYTES: usize = 16 * 1024;
const MAX_MATERIAL_PACKAGES: usize = 16;
const MAX_REGISTRY_BYTES: usize = 256 * 1024;
pub const OFFICIAL_TOOLBAR_GLASS_ID: &str = "official.toolbar-glass";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MaterialSource {
    Native,
    Wallpaper,
    Toolbar,
    BackgroundPresets,
}

impl MaterialSource {
    pub fn id(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Wallpaper => "wallpaper",
            Self::Toolbar => "toolbar",
            Self::BackgroundPresets => "backgroundPresets",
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
    #[serde(
        default,
        rename = "surfaceField",
        skip_serializing_if = "Option::is_none"
    )]
    pub surface_field: Option<SurfaceField>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native: Option<NativeStyle>,
    #[serde(
        default,
        rename = "presetSlot",
        skip_serializing_if = "Option::is_none"
    )]
    pub preset_slot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extends: Option<PresetTarget>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Box<ToolbarStyle>>,
    #[serde(
        default,
        rename = "colorPresets",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub color_presets: Vec<ColorPreset>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PresetTarget {
    pub plugin_id: String,
    pub slot: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeEffect {
    Clear,
    Regular,
    Blur,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct NativeStyle {
    pub effect: NativeEffect,
    pub radius: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SurfaceGrade {
    pub saturation: u8,
    pub brightness: u8,
    pub rim_light: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SurfaceField {
    pub plugin_id: String,
    pub service_id: String,
    pub label: String,
    pub english: String,
    pub dispersion: u8,
    pub light: SurfaceGrade,
    pub dark: SurfaceGrade,
}

impl SurfaceField {
    pub fn provider<'a>(&self, code: &'a crate::plugins::CodePluginRegistry) -> Option<&'a str> {
        code.installed
            .iter()
            .find(|p| {
                p.enabled
                    && p.manifest.id == self.plugin_id
                    && p.manifest
                        .contributes
                        .surface_field
                        .as_ref()
                        .is_some_and(|s| s.id == self.service_id)
            })
            .map(|p| p.package_hash.as_str())
    }
}

/// 只能在用户点击后应用到当前正在编辑的背景。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ColorPreset {
    pub id: String,
    pub label: String,
    pub english: String,
    pub alpha: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface_opacity: Option<u8>,
}

fn valid_hex(value: &str) -> bool {
    value
        .strip_prefix('#')
        .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ToolbarStyle {
    pub light: ToolbarPalette,
    pub dark: ToolbarPalette,
    pub wrapped_radius: u8,
    #[serde(default)]
    pub backdrop_refraction: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolbarPalette {
    pub container: SurfaceStyle,
    pub selected: SurfaceStyle,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceStyle {
    pub radius: u8,
    pub top: SurfaceColor,
    pub bottom: SurfaceColor,
    #[serde(default)]
    pub shadows: Vec<SurfaceShadow>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceColor {
    pub color: String,
    #[serde(default)]
    pub lighten: u8,
    pub opacity: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceShadow {
    pub y: i8,
    pub blur: u8,
    pub spread: i8,
    pub inset: bool,
    pub paint: SurfaceColor,
}

impl SurfaceStyle {
    fn validate(&self) -> Result<()> {
        if self.radius > 64
            || self.shadows.len() > 3
            || self
                .shadows
                .iter()
                .any(|s| s.y.unsigned_abs() > 12 || s.blur > 24 || s.spread.unsigned_abs() > 8)
        {
            return Err(invalid(
                "Toolbar radius or shadow exceeds the drawing limits",
            ));
        }
        for paint in [&self.top, &self.bottom]
            .into_iter()
            .chain(self.shadows.iter().map(|s| &s.paint))
        {
            let valid_color = matches!(paint.color.as_str(), "block" | "primary" | "shadow")
                || valid_hex(&paint.color);
            if !valid_color || paint.lighten > 100 || paint.opacity > 100 {
                return Err(invalid("Invalid toolbar color or percentage"));
            }
        }
        Ok(())
    }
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
            || ["style", "surfaceField", "native", "extends"]
                .iter()
                .any(|key| {
                    value["contributes"]["material"]
                        .get(key)
                        .is_some_and(|v| !v.is_object())
                })
            || value["contributes"]["material"]
                .get("presetSlot")
                .is_some_and(|v| !v.is_string())
        {
            return Err(invalid(
                "Material package and contributions must be JSON objects",
            ));
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        validate_id(&self.id)?;
        let material = &self.contributes.material;
        let valid = match self.schema_version {
            1 => {
                material.native.is_none()
                    && material.surface_field.is_none()
                    && material.preset_slot.is_none()
                    && material.extends.is_none()
            }
            2 => {
                (material.native.is_some() == (material.source == MaterialSource::Native))
                    && (material.surface_field.is_some()
                        == (material.source == MaterialSource::Wallpaper))
                    && (material.extends.is_some()
                        == (material.source == MaterialSource::BackgroundPresets))
                    && material.source != MaterialSource::Toolbar
            }
            _ => false,
        };
        if !valid {
            return Err(invalid(
                "Material declarations do not match the schema or source",
            ));
        }
        if let Some(slot) = &material.preset_slot {
            validate_id(slot)?;
        }
        if let Some(parent) = &material.extends {
            validate_id(&parent.plugin_id)?;
            validate_id(&parent.slot)?;
            if parent.plugin_id == self.id {
                return Err(invalid("Material cannot extend itself"));
            }
        }
        if let Some(native) = material.native
            && (native.radius > 64 || (native.effect == NativeEffect::Blur && native.radius != 0))
        {
            return Err(invalid("Invalid native material radius"));
        }
        if let Some(field) = &material.surface_field {
            validate_text(&field.label, 48, "strength label")?;
            validate_text(&field.english, 48, "English strength label")?;
            if !aether_plugin_protocol::valid_plugin_id(&field.plugin_id)
                || aether_plugin_protocol::validate_local_id(&field.service_id).is_err()
                || field.dispersion > 15
                || [field.light, field.dark]
                    .iter()
                    .any(|g| g.saturation > 200 || g.brightness > 200 || g.rim_light > 100)
            {
                return Err(invalid("Invalid surface service or grade"));
            }
        }
        let mut ids = HashSet::new();
        if material.color_presets.len() > 6 {
            return Err(invalid(
                "At most six background presets per material package",
            ));
        }
        for preset in &material.color_presets {
            validate_id(&preset.id)?;
            validate_text(&preset.label, 48, "preset label")?;
            validate_text(&preset.english, 48, "English preset label")?;
            if !ids.insert(&preset.id)
                || preset.alpha > 100
                || preset.surface_opacity.is_some_and(|value| value > 100)
                || preset
                    .color
                    .as_deref()
                    .is_some_and(|color| !valid_hex(color))
            {
                return Err(invalid("Invalid background preset or duplicate preset ID"));
            }
        }
        match (material.source, material.style.as_deref()) {
            (MaterialSource::Toolbar, Some(style))
                if style.wrapped_radius <= 64 && material.color_presets.is_empty() =>
            {
                for palette in [&style.light, &style.dark] {
                    palette.container.validate()?;
                    palette.selected.validate()?;
                }
            }
            (MaterialSource::Native | MaterialSource::Wallpaper, None) => {}
            (MaterialSource::BackgroundPresets, None) if !material.color_presets.is_empty() => {}
            _ => return Err(invalid("Material contributions do not match the source")),
        }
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
    /// 仅投影，不写回偏好。以已选择的来源为根，缺失父级和循环均不可达。
    pub fn effective(
        &self,
        settings: &Settings,
        code: &crate::plugins::CodePluginRegistry,
    ) -> Self {
        let mut result = self.clone();
        for entry in &mut result.packages {
            let material = &entry.package.contributes.material;
            if material.source == MaterialSource::Wallpaper {
                entry.enabled &= material
                    .surface_field
                    .as_ref()
                    .and_then(|f| f.provider(code))
                    .is_some();
            }
        }
        let active = result.preset_owners(settings);
        for entry in &mut result.packages {
            if entry.package.contributes.material.source == MaterialSource::BackgroundPresets {
                entry.enabled &= active.contains(&entry.package.id);
            }
        }
        result
    }

    fn preset_owners(&self, settings: &Settings) -> HashSet<String> {
        let mut active = HashSet::new();
        let Some(root) = self.selected_window(settings) else {
            return active;
        };
        active.insert(root.id.clone());
        loop {
            let before = active.len();
            for entry in self.packages.iter().filter(|e| e.enabled) {
                let material = &entry.package.contributes.material;
                if material.source != MaterialSource::BackgroundPresets {
                    continue;
                }
                if material.extends.as_ref().is_none_or(|target| {
                    active.contains(&target.plugin_id)
                        && self.packages.iter().any(|parent| {
                            parent.package.id == target.plugin_id
                                && parent.package.contributes.material.preset_slot.as_ref()
                                    == Some(&target.slot)
                        })
                }) {
                    active.insert(entry.package.id.clone());
                }
            }
            if before == active.len() {
                return active;
            }
        }
    }

    pub fn provider(&self, source: MaterialSource) -> Option<&MaterialPackage> {
        self.packages
            .iter()
            .find(|item| item.enabled && item.package.contributes.material.source == source)
            .map(|item| &item.package)
    }

    pub fn surface_field(&self) -> Option<&SurfaceField> {
        self.provider(MaterialSource::Wallpaper)?
            .contributes
            .material
            .surface_field
            .as_ref()
    }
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
            let source = installed.package.contributes.material.source;
            if installed.enabled
                && source != MaterialSource::BackgroundPresets
                && !enabled.insert(source)
            {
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
            && source != MaterialSource::BackgroundPresets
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

    /// 只有启用中的窗口材质提供来源选项，组件材质独立生效。
    pub fn has_window_material(&self) -> bool {
        self.is_source_enabled(MaterialSource::Native)
            || self.is_source_enabled(MaterialSource::Wallpaper)
    }

    fn selected_window(&self, settings: &Settings) -> Option<&MaterialPackage> {
        self.packages
            .iter()
            .filter(|item| item.enabled)
            .map(|item| &item.package)
            .find(|package| {
                let source = package.contributes.material.source;
                matches!(source, MaterialSource::Native | MaterialSource::Wallpaper)
                    && source.id() == settings.liquid_glass_source()
            })
    }

    pub fn selected_window_enabled(&self, settings: &Settings) -> bool {
        self.selected_window(settings).is_some()
    }

    /// 父来源提供列表槽位。按当前快照解析，停用父项时子贡献随之消失。
    pub fn selected_color_presets(&self, settings: &Settings) -> Option<Vec<(&str, &ColorPreset)>> {
        let owner = self.selected_window(settings)?;
        let active = self.preset_owners(settings);
        let mut extensions: Vec<_> = self
            .packages
            .iter()
            .filter(|entry| {
                active.contains(&entry.package.id)
                    && entry.package.contributes.material.source
                        == MaterialSource::BackgroundPresets
            })
            .map(|entry| &entry.package)
            .collect();
        extensions.sort_unstable_by_key(|package| &package.id);
        Some(
            std::iter::once(owner)
                .chain(extensions)
                .flat_map(|package| {
                    package
                        .contributes
                        .material
                        .color_presets
                        .iter()
                        .map(move |preset| (package.id.as_str(), preset))
                })
                .collect(),
        )
    }

    pub fn toolbar_style(&self) -> Option<&ToolbarStyle> {
        self.packages
            .iter()
            .filter(|item| item.enabled)
            .find_map(|item| item.package.contributes.material.style.as_deref())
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

/// Installs the bundled toolbar surface for a brand-new profile only.
/// Existing profiles remain user-controlled and are never silently re-enabled.
pub fn install_default_toolbar(settings: &mut Settings) -> Result<bool> {
    let mut registry = MaterialRegistry::from_settings(settings);
    if !registry.packages.is_empty() {
        return Ok(false);
    }
    let package = MaterialPackage::parse(include_bytes!(
        "../../../plugins/materials/toolbar-glass.json"
    ))?;
    debug_assert_eq!(package.id, OFFICIAL_TOOLBAR_GLASS_ID);
    registry.install(package, true)?;
    settings.set("materialPlugins", serde_json::to_value(registry)?)?;
    Ok(true)
}

fn material_not_found() -> AppError {
    AppError::new(AppErrorKind::NotFound, "Material plugin is not installed")
}
