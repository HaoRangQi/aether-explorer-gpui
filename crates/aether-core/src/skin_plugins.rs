//! 皮肤声明结构合同、样式和静态图形，不接管文件行为。
mod composition;
use crate::{
    Result, Settings,
    icon_plugins::svg,
    plugins::{invalid, validate_id, validate_text},
};
pub use composition::{Composition, Edge, Region, Regions};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::LazyLock};

pub const MAX_BYTES: usize = 64 * 1024;
const MAX_PACKAGES: usize = 16;
pub const BUNDLED_SKINS: [(&str, &str); 4] = [
    ("new.mulan", "mulan.json"),
    ("new.qingyu", "qingyu.json"),
    ("new.yehang", "yehang.json"),
    ("new.zhuxu", "zhuxu.json"),
];

fn is_bundled_id(id: &str) -> bool {
    BUNDLED_SKINS.iter().any(|&(known, _)| known == id)
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SkinPackage {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    pub contributes: Contribution,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Contribution {
    pub skin: Skin,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Skin {
    pub layout: Layout,
    pub geometry: Geometry,
    pub light: Option<Palette>,
    pub dark: Option<Palette>,
    pub banner: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Palette {
    pub seed: String,
    pub selected: String,
    pub ink: String,
    pub navigation: Option<Surface>,
    pub inspector: Option<Surface>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Surface {
    pub background: String,
    pub ink: String,
    pub muted: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Copy)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Geometry {
    pub panel_radius: u8,
    pub row_radius: u8,
    pub toolbar_radius: u8,
    pub preview_radius: u8,
    pub sidebar_width: u16,
    pub gap: u8,
    pub selection_mark: u8,
    #[serde(default)]
    pub preview_inset: u8,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Copy)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Layout {
    #[serde(default)]
    pub shell: Shell,
    pub navigation: [Slot; 2],
    pub stack: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_side: Option<MainSide>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub composition: Option<Composition>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MainSide {
    Left,
    Right,
}

impl Layout {
    /// 正文与两种缩略图使用同一列序；只改变展示位置，不重排逻辑栏或路径历史。
    pub fn workset_columns<T>(self, main: T, auxiliary: T) -> [T; 2] {
        match self.main_side {
            Some(MainSide::Right) => [auxiliary, main],
            _ => [main, auxiliary],
        }
    }
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Shell {
    #[default]
    Classic,
    Sidebar,
    Panorama,
    Transfer,
    Workset,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Installed {
    pub package: SkinPackage,
    pub enabled: bool,
    #[serde(default)]
    pub vertical: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SkinRegistry {
    pub packages: Vec<Installed>,
    pub active: Option<String>,
    #[serde(default)]
    pub follow_theme: bool,
    // 有记录且在列表中：随应用升级；有记录但已移除：尊重卸载，不再预装。
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    bundled: BTreeSet<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Slot {
    Tabs,
    Sidebar,
}
pub fn default_package() -> &'static SkinPackage {
    static DEFAULT: LazyLock<SkinPackage> = LazyLock::new(|| {
        SkinPackage::parse(include_bytes!("../../../plugins/skins/default.json"))
            .expect("validated default skin")
    });
    &DEFAULT
}
impl SkinPackage {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_BYTES {
            return Err(invalid("Skin exceeds 64 KiB"));
        }
        let package: Self = serde_json::from_slice(bytes)?;
        package.validate()?;
        Ok(package)
    }
    fn validate(&self) -> Result<()> {
        validate_id(&self.id)?;
        validate_text(&self.name, 100, "skin name")?;
        if self.schema_version != 1
            || self.version.len() > 32
            || self.version.split('.').count() != 3
            || self
                .version
                .split('.')
                .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(invalid(
                "Expected skin schemaVersion 1 and major.minor.patch",
            ));
        }
        let s = &self.contributes.skin;
        if s.layout.main_side.is_some() && s.layout.shell != Shell::Workset {
            return Err(invalid("mainSide requires the workset shell"));
        }
        if let Some(plan) = &s.layout.composition {
            plan.validate()?;
        }
        let g = s.geometry;
        if s.layout.navigation[0] == s.layout.navigation[1]
            || !(196..=300).contains(&g.sidebar_width)
            || !(4..=20).contains(&g.gap)
            || g.selection_mark > 4
            || g.preview_inset > 16
            || [
                g.panel_radius,
                g.row_radius,
                g.toolbar_radius,
                g.preview_radius,
            ]
            .into_iter()
            .any(|r| r > 32)
        {
            return Err(invalid("Invalid navigation slots or skin dimensions"));
        }
        if let Some(banner) = &s.banner {
            svg::validate(banner)?;
        }
        if s.light.is_some() != s.dark.is_some() {
            return Err(invalid(
                "Skin requires both light and dark palettes or neither",
            ));
        }
        for p in s.light.iter().chain(&s.dark) {
            if ![&p.seed, &p.selected, &p.ink]
                .into_iter()
                .all(|s| svg::hex_color(s))
            {
                return Err(invalid("Expected #RRGGBB skin colors"));
            }
            if contrast(&p.selected, &p.ink) < 4.5 {
                return Err(invalid("Skin selection contrast must reach 4.5:1"));
            }
            for surface in p.navigation.iter().chain(&p.inspector) {
                if ![&surface.background, &surface.ink, &surface.muted]
                    .into_iter()
                    .all(|color| svg::hex_color(color))
                {
                    return Err(invalid("Expected #RRGGBB skin surface colors"));
                }
                if contrast(&surface.background, &surface.ink) < 4.5
                    || contrast(&surface.background, &surface.muted) < 4.5
                {
                    return Err(invalid("Skin surface text contrast must reach 4.5:1"));
                }
            }
        }
        if serde_json::to_vec(self)?.len() > MAX_BYTES {
            return Err(invalid("Skin exceeds 64 KiB"));
        }
        Ok(())
    }
}
fn contrast(a: &str, b: &str) -> f64 {
    let luminance = |s: &str| {
        let linear = |i| {
            let x = f64::from(u8::from_str_radix(&s[i..i + 2], 16).expect("validated hex")) / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(1) + 0.7152 * linear(3) + 0.0722 * linear(5) + 0.05
    };
    let (a, b) = (luminance(a), luminance(b));
    a.max(b) / a.min(b)
}
impl SkinRegistry {
    pub fn from_settings(settings: &Settings) -> Self {
        settings
            .values
            .get("skinPlugins")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default()
    }
    pub(crate) fn from_value(value: &serde_json::Value) -> Result<Self> {
        let registry: Self = serde_json::from_value(value.clone())?;
        if registry.bundled.iter().any(|id| !is_bundled_id(id)) {
            return Err(invalid("Unknown bundled skin ID"));
        }
        if registry.packages.len() > MAX_PACKAGES {
            return Err(invalid("At most 16 skins can be installed"));
        }
        for (i, item) in registry.packages.iter().enumerate() {
            item.package.validate()?;
            let id = &item.package.id;
            if id == &default_package().id
                || registry.packages[..i].iter().any(|v| v.package.id == *id)
            {
                return Err(invalid("Reserved or duplicate skin ID"));
            }
        }
        if registry.active.is_some() && registry.current().id == default_package().id {
            return Err(invalid("Active skin missing or disabled"));
        }
        Ok(registry)
    }
    pub fn current(&self) -> &SkinPackage {
        self.packages
            .iter()
            .find(|e| e.enabled && Some(&e.package.id) == self.active.as_ref())
            .map(|e| &e.package)
            .unwrap_or_else(|| default_package())
    }
    pub fn install(&mut self, bytes: &[u8]) -> Result<()> {
        self.install_for(bytes, None)
    }

    /// 从指定行更新时，文件必须匹配当前仍已安装的包。
    pub fn install_for(&mut self, bytes: &[u8], expected: Option<&str>) -> Result<()> {
        let package = SkinPackage::parse(bytes)?;
        if let Some(id) = expected
            && (package.id != id || !self.packages.iter().any(|p| p.package.id == id))
        {
            return Err(invalid(format!(
                "Expected installed skin {id}, got {}",
                package.id
            )));
        }
        if package.id == default_package().id {
            return Err(invalid("Reserved default skin ID"));
        }
        if self.packages.len() >= MAX_PACKAGES
            && !self
                .packages
                .iter()
                .any(|item| item.package.id == package.id)
        {
            return Err(invalid("At most 16 skins can be installed"));
        }
        self.bundled.remove(&package.id);
        self.upsert(package);
        Ok(())
    }

    pub fn is_bundled(&self, id: &str) -> bool {
        self.bundled.contains(id) && self.packages.iter().any(|p| p.package.id == id)
    }

    pub(crate) fn clear_imported_sources(&mut self) -> bool {
        // 保留已卸载的记录，导入的实际包一律视为手动安装。
        let before = self.bundled.len();
        self.bundled
            .retain(|id| !self.packages.iter().any(|p| &p.package.id == id));
        self.bundled.len() != before
    }

    pub fn restore_bundled(&mut self, package: &SkinPackage) -> Result<()> {
        if !is_bundled_id(&package.id) || self.packages.iter().any(|p| p.package.id == package.id) {
            return Err(invalid("Expected uninstalled bundled skin"));
        }
        self.install(&serde_json::to_vec(package)?)?;
        self.bundled.insert(package.id.clone());
        Ok(())
    }

    /// 只有随包安装的皮肤可自动升级。同 ID 的旧版手动安装始终由用户管理。
    pub fn sync_bundled(&mut self, id: &str, bytes: &[u8]) -> Result<bool> {
        let package = SkinPackage::parse(bytes)?;
        if !is_bundled_id(id) || package.id != id {
            return Err(invalid("Unexpected bundled skin ID"));
        }
        let managed = self.bundled.contains(id);
        if let Some(item) = self.packages.iter().find(|item| item.package.id == id) {
            if !managed || version(&package.version) <= version(&item.package.version) {
                return Ok(false);
            }
        } else if managed || self.packages.len() >= MAX_PACKAGES {
            return Ok(false);
        }
        self.bundled.insert(id.into());
        self.upsert(package);
        Ok(true)
    }

    fn upsert(&mut self, package: SkinPackage) {
        if let Some(existing) = self
            .packages
            .iter_mut()
            .find(|e| e.package.id == package.id)
        {
            existing.package = package;
        } else {
            self.packages.push(Installed {
                package,
                enabled: true,
                vertical: None,
            });
        }
    }

    pub fn select(&mut self, id: &str) -> Result<()> {
        if id == default_package().id {
            self.active = None;
        } else if self
            .packages
            .iter()
            .any(|p| p.enabled && p.package.id == id)
        {
            self.active = Some(id.into())
        } else {
            return Err(invalid("Unavailable skin"));
        }
        Ok(())
    }
    pub fn change(&mut self, id: &str, enabled: Option<bool>) -> Result<()> {
        let i = self
            .packages
            .iter()
            .position(|p| p.package.id == id)
            .ok_or_else(|| invalid("Unknown skin"))?;
        if let Some(on) = enabled {
            self.packages[i].enabled = on;
        } else {
            self.packages.remove(i);
            if is_bundled_id(id) {
                self.bundled.insert(id.into());
            }
        }
        if enabled != Some(true) && self.active.as_deref() == Some(id) {
            self.active = None;
        }
        Ok(())
    }
}
// 已校验为三段数字且总长度不超过 32；按数值比较，避免 1.10 小于 1.9。
fn version(value: &str) -> [u128; 3] {
    let mut segments = value.split('.');
    std::array::from_fn(|_| segments.next().unwrap().parse().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &[u8] = include_bytes!("../../../plugins/skins/mulan.json");
    #[test]
    fn lifecycle_and_external_default() -> Result<()> {
        let mut r = SkinRegistry::default();
        let mut clone = default_package().clone();
        clone.id = "new.clone".into();
        r.install(&serde_json::to_vec(&clone)?)?;
        r.install(SAMPLE)?;
        r.install(include_bytes!("../tests/fixtures/legacy-skin-v1.json"))?;
        assert_eq!(r.current(), default_package());
        r.select("new.clone")?;
        assert_eq!(r.current().contributes, default_package().contributes);
        r.select("new.mulan")?;
        r.install(SAMPLE)?;
        assert!(r.current().contributes.skin.layout.stack);
        let mut s = Settings::default();
        s.set("skinPlugins", serde_json::to_value(&r)?)?;
        assert_eq!(SkinRegistry::from_settings(&s), r);
        r.change("new.mulan", Some(false))?;
        assert_eq!(r.current(), default_package());
        assert!(r.select("new.mulan").is_err());
        r.change("new.mulan", Some(true))?;
        r.select("new.mulan")?;
        r.change("new.mulan", None)?;
        assert_eq!(r.current(), default_package());
        Ok(())
    }
    #[test]
    fn targeted_update_and_explicit_restore_preserve_source_boundaries() -> Result<()> {
        let mut registry = SkinRegistry::default();
        let p = SkinPackage::parse(SAMPLE)?;
        registry.restore_bundled(&p)?;
        assert!(registry.is_bundled(&p.id));
        let original = registry.clone();
        let mut other = p.clone();
        other.id = "other.theme".into();
        assert!(
            registry
                .install_for(&serde_json::to_vec(&other)?, Some(&p.id))
                .is_err()
        );
        assert!(registry.restore_bundled(&p).is_err());
        assert_eq!(registry, original);
        let (imported, warnings) =
            Settings::from_legacy(&serde_json::json!({"skinPlugins": registry}))?;
        assert!(!warnings.is_empty());
        assert!(!SkinRegistry::from_settings(&imported).is_bundled(&p.id));
        registry.install_for(SAMPLE, Some(&p.id))?;
        assert!(!registry.is_bundled(&p.id));
        registry.change(&p.id, None)?;
        assert!(registry.install_for(SAMPLE, Some(&p.id)).is_err());
        assert!(!registry.sync_bundled(&p.id, SAMPLE)?);
        registry.restore_bundled(&p)?;
        assert!(registry.is_bundled(&p.id));
        assert_eq!(registry.current(), default_package());
        Ok(())
    }

    #[test]
    fn bundled_upgrade_preserves_preferences_and_manual_replacement() -> Result<()> {
        let mut registry = SkinRegistry::default();
        let mut package = SkinPackage::parse(SAMPLE)?;
        let id = "new.mulan";
        assert!(registry.sync_bundled(id, SAMPLE)?);
        registry.select(id)?;
        registry.packages[0].vertical = Some(true);
        registry.follow_theme = true;
        for revision in ["1.9.0", "1.10.0"] {
            package.version = revision.into();
            assert!(registry.sync_bundled(id, &serde_json::to_vec(&package)?)?);
            assert_eq!(*registry.current(), package);
            assert!(registry.follow_theme);
            assert_eq!(registry.packages[0].vertical, Some(true));
        }
        assert!(!registry.sync_bundled(id, SAMPLE)?);
        registry.change(id, Some(false))?;
        package.version = "2.0.0".into();
        assert!(registry.sync_bundled(id, &serde_json::to_vec(&package)?)?);
        assert!(!registry.packages[0].enabled);
        registry.install(SAMPLE)?;
        assert!(!registry.sync_bundled(id, &serde_json::to_vec(&package)?)?);
        assert_eq!(registry.packages[0].package, SkinPackage::parse(SAMPLE)?);
        registry.change(id, None)?;
        assert!(!registry.sync_bundled(id, SAMPLE)?);
        registry.install(SAMPLE)?;
        assert_eq!(registry.packages.len(), 1);
        Ok(())
    }

    #[test]
    fn invalid_or_over_capacity_bundle_leaves_registry_unchanged() -> Result<()> {
        let mut registry = SkinRegistry::default();
        assert!(registry.sync_bundled("new.qingyu", SAMPLE).is_err());
        let mut package = SkinPackage::parse(SAMPLE)?;
        for i in 0..MAX_PACKAGES {
            package.id = format!("user.skin{i}");
            registry.install(&serde_json::to_vec(&package)?)?;
        }
        let saved = registry.clone();
        assert!(
            registry
                .sync_bundled(&package.id, &serde_json::to_vec(&package)?)
                .is_err()
        );
        assert!(!registry.sync_bundled("new.mulan", SAMPLE)?);
        assert_eq!(registry, saved);
        registry.change(&package.id, None)?;
        assert!(registry.sync_bundled("new.mulan", SAMPLE)?);
        Ok(())
    }

    #[test]
    fn invalid_update_is_atomic() -> Result<()> {
        let mut r = SkinRegistry::default();
        r.install(SAMPLE)?;
        r.select("new.mulan")?;
        let saved = r.clone();
        for (path, value) in [
            ("/geometry/gap", serde_json::json!(255)),
            ("/layout/navigation/1", serde_json::json!("tabs")),
            ("/banner", serde_json::json!("<script/>")),
            ("/light/ink", serde_json::json!("#E7DFFF")),
            ("/dark", serde_json::Value::Null),
        ] {
            let mut v: serde_json::Value = serde_json::from_slice(SAMPLE)?;
            *v["contributes"]["skin"].pointer_mut(path).unwrap() = value;
            assert!(r.install(&serde_json::to_vec(&v)?).is_err());
            assert_eq!(r, saved);
        }
        assert!(r.install(&vec![0; MAX_BYTES + 1]).is_err());
        assert!(r.install(&serde_json::to_vec(default_package())?).is_err());
        let mut v = serde_json::to_value(&r)?;
        v["packages"][0]["enabled"] = false.into();
        assert!(Settings::default().set("skinPlugins", v).is_err());
        Ok(())
    }
}
