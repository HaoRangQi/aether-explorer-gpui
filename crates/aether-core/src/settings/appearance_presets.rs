//! 外观方案只记录组件选择与颜色快照，不携带插件包、授权、壁纸路径或工作台布局。
use super::{Settings, invalid};
use crate::{
    Result,
    icon_plugins::IconRegistry,
    material_plugins::{MaterialRegistry, MaterialSource},
    plugins::{CodePluginRegistry, validate_id},
    skin_plugins::SkinRegistry,
    theme_plugins::ThemeRegistry,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const LIMIT: usize = 16;
const KEYS: &[&str] = &[
    "mode",
    "themeLightTime",
    "themeDarkTime",
    "themeBindings",
    "enableMica",
    "enableLiquidGlass",
    "liquidGlassSource",
    "liquidGlassRange",
    "liquidGlassAutoContrast",
    "blurIntensity",
    "transparency",
    "enableGradient",
    "wallpaperEnabled",
    "wallpaperBlur",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppearancePreset {
    pub name: String,
    pub skin: String,
    pub follow_theme: bool,
    pub icons: Option<String>,
    pub material: Option<String>,
    preferences: Map<String, Value>,
}

pub fn saved(settings: &Settings) -> Vec<AppearancePreset> {
    settings
        .values
        .get("appearancePresets")
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .unwrap_or_default()
}

pub(super) fn parse(value: &Value) -> Result<()> {
    let rows: Vec<AppearancePreset> =
        serde_json::from_value(value.clone()).map_err(|_| invalid("Invalid appearance presets"))?;
    if rows.len() > LIMIT {
        return Err(invalid("Too many appearance presets"));
    }
    for (index, row) in rows.iter().enumerate() {
        if !super::worksets::Workset::valid_name(&row.name)
            || rows[..index].iter().any(|other| other.name == row.name)
            || row.preferences.len() != KEYS.len()
            || !KEYS.iter().all(|key| row.preferences.contains_key(*key))
        {
            return Err(invalid("Invalid appearance preset name or fields"));
        }
        validate_id(&row.skin)?;
        for id in row.icons.iter().chain(&row.material) {
            validate_id(id)?;
        }
        // 先核对完整白名单，再复用原有设置范围及主题校验，禁止嵌套方案。
        let mut sample = Settings::default();
        sample.values.extend(row.preferences.clone());
        sample.validate()?;
        if sample.bool("enableLiquidGlass") != row.material.is_some() {
            return Err(invalid("Invalid appearance material reference"));
        }
    }
    Ok(())
}

fn provider(settings: &Settings, code: &CodePluginRegistry) -> Option<String> {
    let source = if settings.liquid_glass_source() == "native" {
        MaterialSource::Native
    } else {
        MaterialSource::Wallpaper
    };
    MaterialRegistry::from_settings(settings)
        .effective(settings, code)
        .provider(source)
        .map(|package| package.id.clone())
}

fn unavailable(id: &str) -> crate::AppError {
    invalid(id).with_code("appearance.unavailable")
}

impl AppearancePreset {
    pub fn capture(name: &str, settings: &Settings, code: &CodePluginRegistry) -> Result<Self> {
        let skins = SkinRegistry::from_settings(settings);
        let mut base = Settings::default();
        for key in KEYS {
            if let Some(value) = settings.values.get(*key) {
                base.values.insert((*key).into(), value.clone());
            }
        }
        let material = if base.bool("enableLiquidGlass") {
            provider(settings, code)
        } else {
            None
        };
        // 旧配置可能仍开着总开关，但已停用来源；按当前实际无材质保存。
        if material.is_none() {
            base.values.insert("enableLiquidGlass".into(), false.into());
        }
        let row = Self {
            name: name.trim().into(),
            skin: skins.current().id.clone(),
            follow_theme: skins.follow_theme,
            icons: IconRegistry::from_settings(settings).active,
            material,
            preferences: KEYS
                .iter()
                .map(|key| ((*key).into(), base.values[*key].clone()))
                .collect(),
        };
        parse(&serde_json::json!([row]))?;
        Ok(row)
    }

    pub fn palette_names(&self) -> String {
        let bindings = &self.preferences["themeBindings"];
        let name = |slot: &str| bindings[slot]["name"].as_str().unwrap_or_default();
        format!("{} / {}", name("light"), name("dark"))
    }

    /// 只修改副本；缺失或禁用的依赖不能隐式启用，也不能部分应用。
    pub fn resolve(&self, settings: &Settings, code: &CodePluginRegistry) -> Result<Settings> {
        parse(&serde_json::json!([self]))?;
        let mut next = settings.clone();
        let mut skins = SkinRegistry::from_settings(settings);
        skins
            .select(&self.skin)
            .map_err(|_| unavailable(&self.skin))?;
        skins.follow_theme = self.follow_theme;
        let mut icons = IconRegistry::from_settings(settings);
        icons
            .select(self.icons.as_deref())
            .map_err(|_| unavailable(self.icons.as_deref().unwrap_or_default()))?;
        next.values.extend(self.preferences.clone());
        next.values
            .insert("skinPlugins".into(), serde_json::to_value(skins)?);
        next.values
            .insert("iconPlugins".into(), serde_json::to_value(icons)?);
        if let Some(id) = &self.material
            && provider(&next, code).as_ref() != Some(id)
        {
            return Err(unavailable(id));
        }
        let bindings = next.theme_bindings()?;
        let mut themes = ThemeRegistry::from_settings(&next);
        for theme in bindings.light.theme.iter().chain(&bindings.dark.theme) {
            themes
                .select(&theme.plugin_id, &theme.palette_id)
                .map_err(|_| unavailable(&format!("{} / {}", theme.plugin_id, theme.palette_id)))?;
        }
        next.validate()?;
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        icon_plugins::bundled_packages, material_plugins::MaterialPackage,
        skin_plugins::default_package,
    };
    use serde_json::json;

    #[test]
    fn round_trip_references_only_and_preserve_unrelated_settings() -> Result<()> {
        let mut s = Settings::default();
        let code = CodePluginRegistry::default();
        let mut skins = SkinRegistry::default();
        skins.install(include_bytes!("../../../../plugins/skins/yehang.json"))?;
        skins.select("new.yehang")?;
        skins.follow_theme = true;
        s.set("skinPlugins", json!(skins))?;
        let mut icons = IconRegistry::default();
        let icon = &bundled_packages()[0];
        icons.install(icon.clone(), true)?;
        icons.select(Some(&icon.id))?;
        s.set("iconPlugins", json!(icons))?;
        let mut materials = MaterialRegistry::default();
        let material = MaterialPackage::parse(include_bytes!(
            "../../../../plugins/materials/native-glass.json"
        ))?;
        materials.install(material.clone(), true)?;
        s.set("materialPlugins", json!(materials))?;
        s.set("liquidGlassSource", json!("native"))?;
        s.set("enableLiquidGlass", true.into())?;
        s.set("transparency", 75.into())?;
        s.set("mode", json!("dark"))?;
        s.set("accentColor", json!("#123456"))?;
        s.remember_theme_binding(true, None)?;
        s.set("wallpaperUrl", json!("/private/image"))?;
        let row = AppearancePreset::capture("  Transfer ", &s, &code)?;
        assert_eq!(row.name, "Transfer");
        assert!(row.palette_names().ends_with("#123456"));
        s.set("appearancePresets", json!([row]))?;
        let encoded = s.values["appearancePresets"].to_string();
        assert!(!encoded.contains("contributes") && !encoded.contains("/private/"));
        let row = saved(&s).remove(0);
        s.set("mode", json!("light"))?;
        s.set("showHiddenFiles", true.into())?;
        s.set("enableLiquidGlass", false.into())?;
        s.set("transparency", 98.into())?;
        skins.select(&default_package().id)?;
        icons.select(None)?;
        s.set("skinPlugins", json!(skins))?;
        s.set("iconPlugins", json!(icons))?;
        let mut restored = row.resolve(&s, &code)?;
        restored.activate_theme_binding(true)?;
        assert_eq!(restored.string("mode"), "dark");
        assert_eq!(restored.string("accentColor"), "#123456");
        assert_eq!(
            SkinRegistry::from_settings(&restored).current().id,
            "new.yehang"
        );
        assert_eq!(
            IconRegistry::from_settings(&restored).active.as_ref(),
            Some(&icon.id)
        );
        assert!(restored.bool("showHiddenFiles") && restored.bool("enableLiquidGlass"));
        assert_eq!(restored.number("transparency"), 75.);
        materials.set_enabled(&material.id, false)?;
        s.set("materialPlugins", json!(materials))?;
        assert_eq!(row.resolve(&s, &code).unwrap_err().detail, material.id);
        icons.set_enabled(&icon.id, false)?;
        s.set("iconPlugins", json!(icons))?;
        assert_eq!(row.resolve(&s, &code).unwrap_err().detail, icon.id);
        skins.change("new.yehang", None)?;
        s.set("skinPlugins", json!(skins))?;
        assert_eq!(row.resolve(&s, &code).unwrap_err().detail, "new.yehang");
        assert_eq!(s.string("mode"), "light");
        Ok(())
    }

    #[test]
    fn rejects_duplicates_unknown_preferences_bad_ranges_and_unavailable_palettes() -> Result<()> {
        let mut s = Settings::default();
        let code = CodePluginRegistry::default();
        assert!(saved(&s).is_empty());
        assert!(AppearancePreset::capture(" ", &s, &code).is_err());
        let row = AppearancePreset::capture("A", &s, &code)?;
        assert!(s.set("appearancePresets", json!([row, row])).is_err());
        for (key, value) in [
            ("wallpaperUrl", json!("path")),
            ("transparency", json!(101)),
            ("mode", json!("bad")),
            ("appearancePresets", json!([])),
        ] {
            let mut bad = json!([row]);
            bad[0]["preferences"][key] = value;
            assert!(s.set("appearancePresets", bad).is_err());
        }
        let mut bad = json!([row]);
        bad[0]["preferences"]["themeBindings"]["light"]["theme"] =
            json!({"pluginId":"missing","paletteId":"sky"});
        s.set("appearancePresets", bad)?;
        assert_eq!(
            saved(&s)[0].resolve(&s, &code).unwrap_err().detail,
            "missing / sky"
        );
        Ok(())
    }
}
