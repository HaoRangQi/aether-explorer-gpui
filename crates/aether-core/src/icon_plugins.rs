//! 静态文件图标插件；默认图标内置，选择和安装独立。
mod registry;
pub(crate) mod svg;
use crate::{
    Result,
    plugins::{invalid, validate_id, validate_text},
};
pub use registry::{IconRegistry, InstalledIconPackage};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::LazyLock};

pub const MAX_ICON_PACKAGE_BYTES: usize = 512 * 1024;
pub const ICON_ROLES: &[&str] = &[
    "folder",
    "document",
    "presentation",
    "spreadsheet",
    "apk",
    "installer",
    "disk-image",
    "ebook",
    "design",
    "pdf",
    "archive",
    "json",
    "image",
    "video",
    "audio",
    "application",
    "code",
    "text",
    "generic",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IconPackage {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub contributes: IconContributions,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IconContributions {
    pub file_icons: FileIcons,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FileIcons {
    pub icons: BTreeMap<String, FileIcon>,
    /// 原色 → 与白色混合比例；仅用于 folder，沿固定七色标签投影。
    #[serde(default)]
    pub folder_tints: BTreeMap<String, f32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FileIcon {
    pub svg: String,
    #[serde(default)]
    pub extension_badge: bool,
    #[serde(default, skip_serializing_if = "BadgePosition::is_bottom")]
    pub badge_position: BadgePosition,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BadgePosition {
    #[default]
    Bottom,
    Center,
}

impl BadgePosition {
    fn is_bottom(&self) -> bool {
        *self == Self::Bottom
    }
}

pub fn bundled_packages() -> &'static [IconPackage] {
    static PACKAGES: LazyLock<Vec<IconPackage>> = LazyLock::new(|| {
        [include_bytes!("../../../plugins/icons/soft-color.json").as_slice()]
            .into_iter()
            .map(|bytes| IconPackage::parse(bytes).expect("validated bundled icon package"))
            .collect()
    });
    &PACKAGES
}

pub fn original_package() -> &'static IconPackage {
    static ORIGINAL: LazyLock<IconPackage> = LazyLock::new(|| {
        IconPackage::parse(include_bytes!("icon_plugins/default.json"))
            .expect("validated built-in icons")
    });
    &ORIGINAL
}

impl IconPackage {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_ICON_PACKAGE_BYTES {
            return Err(invalid("Icon package exceeds 512 KiB"));
        }
        let value: serde_json::Value = serde_json::from_slice(bytes)?;
        validate_shape(&value)?;
        let package: Self = serde_json::from_value(value)?;
        package.validate()?;
        Ok(package)
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(invalid("Unsupported icon schemaVersion; expected 1"));
        }
        validate_id(&self.id)?;
        validate_text(&self.name, 120, "icon package name")?;
        if !self.description.is_empty() {
            validate_text(&self.description, 2048, "icon description")?;
        }
        let parts = self.version.split('.').collect::<Vec<_>>();
        if self.version.len() > 32
            || parts.len() != 3
            || parts
                .iter()
                .any(|p| p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit()))
        {
            return Err(invalid("Icon version must use major.minor.patch"));
        }
        let icons = &self.contributes.file_icons;
        if icons.icons.len() != ICON_ROLES.len()
            || ICON_ROLES
                .iter()
                .any(|role| !icons.icons.contains_key(*role))
        {
            return Err(invalid("Icon package must contain all 19 file roles"));
        }
        for icon in icons.icons.values() {
            svg::validate(&icon.svg)?;
        }
        if icons.folder_tints.len() > 8
            || icons.folder_tints.iter().any(|(hex, white)| {
                !svg::hex_color(hex)
                    || !white.is_finite()
                    || !(0. ..=1.).contains(white)
                    || !icons.icons["folder"].svg.contains(hex)
            })
        {
            return Err(invalid(
                "Folder tints require up to 8 existing hex colors and white mixes from 0 to 1",
            ));
        }
        if serde_json::to_vec(self)?.len() > MAX_ICON_PACKAGE_BYTES {
            return Err(invalid("Icon package exceeds 512 KiB"));
        }
        Ok(())
    }

    pub fn svg_for(&self, role: &str, folder_color: Option<u32>) -> String {
        let icons = &self.contributes.file_icons;
        let source = &icons.icons.get(role).unwrap_or(&icons.icons["generic"]).svg;
        let Some(color) = folder_color.filter(|_| role == "folder") else {
            return source.clone();
        };
        // 同时替换：新的色值与原换色表碰巧相同也不会被二次替换。
        let mut output = String::with_capacity(source.len());
        let mut rest = source.as_str();
        while let Some(index) = rest.find('#') {
            output.push_str(&rest[..index]);
            rest = &rest[index..];
            if let Some((hex, white)) = icons
                .folder_tints
                .iter()
                .find(|(hex, _)| rest.starts_with(hex.as_str()))
            {
                let channel = |shift| {
                    let value = ((color >> shift) & 0xff_u32) as f32;
                    (value + (255. - value) * white).round() as u8
                };
                output.push_str(&format!(
                    "#{:02x}{:02x}{:02x}",
                    channel(16),
                    channel(8),
                    channel(0)
                ));
                rest = &rest[hex.len()..];
            } else {
                output.push('#');
                rest = &rest[1..];
            }
        }
        output.push_str(rest);
        output
    }
}

fn validate_shape(value: &serde_json::Value) -> Result<()> {
    if !value.is_object()
        || !value["contributes"].is_object()
        || !value["contributes"]["fileIcons"].is_object()
        || !value["contributes"]["fileIcons"]["icons"]
            .as_object()
            .is_some_and(|icons| icons.values().all(serde_json::Value::is_object))
    {
        return Err(invalid(
            "Icon package, contributions and icons must be JSON objects",
        ));
    }
    Ok(())
}
