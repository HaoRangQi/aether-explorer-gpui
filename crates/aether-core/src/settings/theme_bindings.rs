//! 明暗主题只调度完整配色快照；Settings 是绑定和活动颜色的唯一持久 owner。
use super::colors::COLOR_ROLES;
use super::{Settings, invalid, valid_color};
use crate::{
    Result,
    theme_plugins::{ThemeReference, ThemeRegistry},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemeBinding {
    pub name: String,
    pub accent_color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface_seed: Option<String>,
    #[serde(default)]
    pub exact_palette_colors: bool,
    #[serde(default)]
    pub colors: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ThemeReference>,
}

impl ThemeBinding {
    pub fn base(dark: bool) -> Self {
        Self {
            name: if dark { "黑色" } else { "白色" }.into(),
            accent_color: if dark { "#000000" } else { "#FFFFFF" }.into(),
            surface_seed: None,
            exact_palette_colors: false,
            colors: BTreeMap::new(),
            theme: None,
        }
    }

    fn validate(&self) -> Result<()> {
        let seed = |value: &str| value.len() == 7 && valid_color(value);
        if self.name.trim().is_empty()
            || self.name.chars().count() > 120
            || !seed(&self.accent_color)
            || self.surface_seed.as_deref().is_some_and(|s| !seed(s))
            || self
                .colors
                .iter()
                .any(|(key, value)| !COLOR_ROLES.contains(&key.as_str()) || !valid_color(value))
        {
            return Err(invalid("Invalid theme binding palette"));
        }
        if let Some(reference) = &self.theme {
            crate::plugins::validate_id(&reference.plugin_id)?;
            crate::plugins::validate_id(&reference.palette_id)?;
        }
        if self.exact_palette_colors
            && COLOR_ROLES
                .iter()
                .any(|key| !self.colors.contains_key(*key))
        {
            return Err(invalid("Exact theme bindings require every color role"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeBindings {
    pub light: ThemeBinding,
    pub dark: ThemeBinding,
}

impl Default for ThemeBindings {
    fn default() -> Self {
        Self {
            light: ThemeBinding::base(false),
            dark: ThemeBinding::base(true),
        }
    }
}

impl ThemeBindings {
    pub fn get(&self, dark: bool) -> &ThemeBinding {
        if dark { &self.dark } else { &self.light }
    }

    fn get_mut(&mut self, dark: bool) -> &mut ThemeBinding {
        if dark {
            &mut self.dark
        } else {
            &mut self.light
        }
    }
}

pub fn time_minutes(value: &str) -> Option<u32> {
    let bytes = value.as_bytes();
    if bytes.len() != 5
        || bytes[2] != b':'
        || ![bytes[0], bytes[1], bytes[3], bytes[4]]
            .iter()
            .all(u8::is_ascii_digit)
    {
        return None;
    }
    let hours = u32::from(bytes[0] - b'0') * 10 + u32::from(bytes[1] - b'0');
    let minutes = u32::from(bytes[3] - b'0') * 10 + u32::from(bytes[4] - b'0');
    (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
}

pub(super) fn validate(settings: &Settings) -> Result<()> {
    let light = time_minutes(settings.string("themeLightTime"))
        .ok_or_else(|| invalid("Light theme time must use HH:MM"))?;
    let dark = time_minutes(settings.string("themeDarkTime"))
        .ok_or_else(|| invalid("Dark theme time must use HH:MM"))?;
    if light == dark {
        return Err(invalid("Theme start times must be different"));
    }
    if let Some(value) = settings.values.get("themeBindings") {
        if serde_json::to_vec(value)?.len() > 16384 {
            return Err(invalid("Theme bindings exceed 16 KiB"));
        }
        let bindings: ThemeBindings =
            serde_json::from_value(value.clone()).map_err(|_| invalid("Invalid theme bindings"))?;
        bindings.light.validate()?;
        bindings.dark.validate()?;
    }
    Ok(())
}

impl Settings {
    pub fn theme_bindings(&self) -> Result<ThemeBindings> {
        self.values.get("themeBindings").map_or_else(
            || Ok(ThemeBindings::default()),
            |value| {
                serde_json::from_value(value.clone()).map_err(|_| invalid("Invalid theme bindings"))
            },
        )
    }

    pub fn resolved_theme_dark(&self, system_dark: bool, local_minute: u32) -> bool {
        match self.string("mode") {
            "light" => false,
            "dark" => true,
            "schedule" => {
                let light = time_minutes(self.string("themeLightTime")).unwrap_or(420);
                let dark = time_minutes(self.string("themeDarkTime")).unwrap_or(1140);
                let now = local_minute % 1440;
                if light < dark {
                    now < light || now >= dark
                } else {
                    now >= dark && now < light
                }
            }
            _ => system_dark,
        }
    }

    /// 缺字段表示旧配置；只将现有配色收进当前槽，不重置用户外观。
    pub fn ensure_theme_bindings(&mut self, dark: bool) -> Result<()> {
        if !self.values.contains_key("themeBindings") {
            self.remember_theme_binding(dark, Some("当前配色"))?;
        }
        Ok(())
    }

    pub fn remember_theme_binding(&mut self, dark: bool, name: Option<&str>) -> Result<()> {
        let mut bindings = self.theme_bindings()?;
        let registry = ThemeRegistry::from_settings(self);
        let previous = bindings.get(dark);
        let name = name
            .map(str::to_owned)
            .or_else(|| registry.active_palette().map(|p| p.name.clone()))
            .unwrap_or_else(|| {
                if previous.accent_color == self.string("accentColor") {
                    previous.name.clone()
                } else {
                    self.string("accentColor").to_owned()
                }
            });
        let palette = registry.active_palette();
        let mut colors: BTreeMap<String, String> = palette
            .and_then(|p| p.colors.as_ref())
            .map(|c| c.light.clone())
            .unwrap_or_default();
        colors.extend(COLOR_ROLES.iter().filter_map(|key| {
            self.values
                .get(*key)
                .and_then(Value::as_str)
                .map(|value| ((*key).into(), value.into()))
        }));
        let exact = palette
            .and_then(|p| p.colors.as_ref())
            .map_or(self.bool("exactPaletteColors"), |c| c.exact);
        if exact && let Some(source) = palette.and_then(|p| p.colors.as_ref()) {
            colors = source.light.clone();
        }
        *bindings.get_mut(dark) = ThemeBinding {
            name,
            accent_color: palette
                .map_or_else(|| self.string("accentColor").to_owned(), |p| p.seed.clone()),
            surface_seed: palette.and_then(|p| p.surface_seed.clone()).or_else(|| {
                self.values
                    .get("surfaceSeed")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            }),
            exact_palette_colors: exact,
            colors,
            theme: registry.active,
        };
        self.set("themeBindings", serde_json::to_value(bindings)?)
    }

    pub fn activate_theme_binding(&mut self, dark: bool) -> Result<()> {
        let binding = self.theme_bindings()?.get(dark).clone();
        let mut next = self.clone();
        next.set("accentColor", binding.accent_color.into())?;
        next.values.insert(
            "surfaceSeed".into(),
            binding.surface_seed.map_or(Value::Null, Value::String),
        );
        next.values.insert(
            "exactPaletteColors".into(),
            binding.exact_palette_colors.into(),
        );
        for (key, value) in binding.colors {
            next.values.insert(key, value.into());
        }
        if let Some(reference) = binding.theme {
            let mut registry = ThemeRegistry::from_settings(&next);
            if registry
                .select(&reference.plugin_id, &reference.palette_id)
                .is_ok()
            {
                next.values
                    .insert("themePlugins".into(), serde_json::to_value(registry)?);
            }
        }
        next.validate()?;
        *self = next;
        Ok(())
    }
}
