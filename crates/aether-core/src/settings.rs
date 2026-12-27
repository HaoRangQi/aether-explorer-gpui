use crate::{AppError, AppErrorKind, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
pub mod colors;
mod languages;
pub mod shortcuts;
pub mod terminals;
pub mod theme_bindings;
pub mod toolbar;

pub const FILE_ZOOM_MIN: i32 = 70;
pub const FILE_LIST_ZOOM_MIN: i32 = 50;
pub const FILE_GRID_ZOOM_MIN: i32 = 50;
pub const FILE_ZOOM_MAX: i32 = 200;
pub const FILE_ZOOM_STEP: i32 = 10;

/// Public preferences use the established field names so every existing preference has one owner.
/// Credentials are never part of this model; providers store only a SecretId reference.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub revision: u64,
    pub values: Map<String, Value>,
}

const FIELDS: &[&str] = &[
    "mode",
    "themeBindings",
    "themeLightTime",
    "themeDarkTime",
    "accentColor",
    "surfaceSeed",
    "exactPaletteColors",
    "blurIntensity",
    "transparency",
    "enableMica",
    "enableLiquidGlass",
    "liquidGlassSource",
    "liquidGlassRange",
    "liquidGlassAutoContrast",
    "fontFamily",
    "fontSize",
    "fontWeight",
    "listZoom",
    "gridZoom",
    "columnZoom",
    "gridSize",
    "gridWidth",
    "gridHeight",
    "gridGap",
    "mediaGridWidth",
    "mediaGridHeight",
    "mediaGridLinked",
    "wheelZoomEnabled",
    "columnWidth",
    "columnHeight",
    "showHiddenFiles",
    "alternatingFileRows",
    "showPreviewPanel",
    "enableSpacePreview",
    "enableDevTools",
    "enableMultiWindow",
    "verticalTabs",
    "verticalTabsCollapsed",
    "verticalTabsWidth",
    "useSystemContextMenu",
    "enablePermanentDelete",
    "wallpaperEnabled",
    "wallpaperUrl",
    "wallpaperBlur",
    "enableGradient",
    "listDensity",
    "listColumns",
    "listColumnWidths",
    "listCheckboxes",
    "contextMenuExtensions",
    "plugins",
    "themePlugins",
    "showMorePalettes",
    "materialPlugins",
    "menuPlugins",
    "finderPlugins",
    "iconPlugins",
    "terminalApp",
    "terminalOptions",
    "shortcutOverrides",
    "toolbarLayout",
    "terminalArgs",
    "terminalScripts",
    "customTerminalCommand",
    "defaultHomePath",
    "crossWindowDropDefault",
    "aiOpsHistoryRetentionDays",
    "showFolderSizeInList",
    "language",
    "followSystemLanguage",
    "languageOptions",
    "customColorPalettes",
    "colorIcon",
    "colorSelectedFg",
    "colorSelectedBg",
    "colorHoverFg",
    "colorHoverBg",
    "colorPanelBg",
    "colorTextPrimary",
    "colorTextSecondary",
    "colorBorder",
    "colorDivider",
    "colorShadow",
    "colorActiveIconBg",
    "colorTagSelected",
    "colorSearchBg",
    "colorAppBg",
    "aiProviders",
    "aiActiveProvider",
    "windowBounds",
    "maxHistorySessions",
    "terminalCommandsEnabled",
    "permissionOnboardingShown",
];
const BOOLS: &[&str] = &[
    "exactPaletteColors",
    "enableMica",
    "enableLiquidGlass",
    "liquidGlassAutoContrast",
    "mediaGridLinked",
    "wheelZoomEnabled",
    "showHiddenFiles",
    "alternatingFileRows",
    "listCheckboxes",
    "showPreviewPanel",
    "enableSpacePreview",
    "enableDevTools",
    "enableMultiWindow",
    "verticalTabs",
    "verticalTabsCollapsed",
    "useSystemContextMenu",
    "enablePermanentDelete",
    "wallpaperEnabled",
    "enableGradient",
    "showMorePalettes",
    "showFolderSizeInList",
    "followSystemLanguage",
    "terminalCommandsEnabled",
    "permissionOnboardingShown",
];
const RANGES: &[(&str, f64, f64)] = &[
    ("fontSize", 12., 20.),
    ("fontWeight", 300., 700.),
    ("blurIntensity", 0., 64.),
    ("transparency", 0., 100.),
    ("liquidGlassRange", 0., 100.),
    ("wallpaperBlur", 0., 100.),
    ("listZoom", FILE_LIST_ZOOM_MIN as f64, FILE_ZOOM_MAX as f64),
    ("gridZoom", FILE_GRID_ZOOM_MIN as f64, FILE_ZOOM_MAX as f64),
    ("columnZoom", FILE_ZOOM_MIN as f64, FILE_ZOOM_MAX as f64),
    ("gridSize", 100., 400.),
    ("gridWidth", 100., 400.),
    ("gridHeight", 100., 400.),
    ("gridGap", 4., 64.),
    ("mediaGridWidth", 100., 800.),
    ("mediaGridHeight", 100., 800.),
    ("columnWidth", 200., 600.),
    ("columnHeight", 40., 120.),
    ("verticalTabsWidth", 120., 300.),
    ("aiOpsHistoryRetentionDays", 1., 90.),
    ("maxHistorySessions", 1., 1000.),
];
fn default_liquid_glass_source() -> &'static str {
    if cfg!(windows) { "wallpaper" } else { "native" }
}

impl Default for Settings {
    fn default() -> Self {
        let Value::Object(mut values) = json!({"mode":"auto","accentColor":"#FFFFFF","themeLightTime":"07:00","themeDarkTime":"19:00","blurIntensity":0,"transparency":100,
            "enableMica":false,"enableLiquidGlass":false,"liquidGlassSource":default_liquid_glass_source(),"liquidGlassRange":60,"liquidGlassAutoContrast":false,"fontFamily":"system","fontSize":14,"fontWeight":400,"listZoom":100,"gridZoom":100,"columnZoom":100,"gridSize":144,"gridWidth":144,"gridHeight":152,
            "gridGap":12,"mediaGridWidth":144,"mediaGridHeight":152,"mediaGridLinked":true,"wheelZoomEnabled":true,"columnWidth":260,"columnHeight":44,
            "showHiddenFiles":false,"alternatingFileRows":true,"showPreviewPanel":false,"enableSpacePreview":true,"enableDevTools":false,"enableMultiWindow":true,"verticalTabs":false,"verticalTabsCollapsed":false,"verticalTabsWidth":180,
            "useSystemContextMenu":false,"wallpaperEnabled":true,"wallpaperUrl":"","wallpaperBlur":0,"enableGradient":false,"showMorePalettes":true,"listDensity":"normal",
            "listColumns":["name","modified","size","kind"],"listColumnWidths":{"name":280,"modified":280,"size":100,"kind":120,"created":280,"extension":100,"directory":320,"tags":180,"lastOpened":220},"listCheckboxes":true,"enablePermanentDelete":false,
            "contextMenuExtensions":[],"plugins":{"packages":[],"active":null,"configurations":{}},"themePlugins":{"packages":[],"active":null},"materialPlugins":{"packages":[]},"terminalApp":"Terminal","terminalOptions":null,"shortcutOverrides":{},"terminalArgs":"","terminalScripts":[],"customTerminalCommand":"",
            "toolbarLayout":toolbar::ToolbarLayout::essentials(),"terminalCommandsEnabled":true,"defaultHomePath":"aether://home","crossWindowDropDefault":"copy",
            "aiOpsHistoryRetentionDays":7,"maxHistorySessions":500,"showFolderSizeInList":true,"permissionOnboardingShown":false,"language":"zh",
            "followSystemLanguage":false,"languageOptions":[],"customColorPalettes":[],"aiProviders":[],"aiActiveProvider":""})
        else {
            unreachable!()
        };
        values.insert(
            "themeBindings".into(),
            serde_json::to_value(theme_bindings::ThemeBindings::default())
                .expect("default bindings serialize"),
        );
        Self {
            revision: 0,
            values,
        }
    }
}
impl Settings {
    /// Existing UTF-8 paths stay readable; file URLs retain arbitrary Unix bytes.
    pub fn local_path_value(path: &std::path::Path) -> Result<Value> {
        if !path.is_absolute() || crate::os::has_nul(path.as_os_str()) {
            return Err(invalid(
                "A preference path must be absolute and contain no NUL",
            ));
        }
        if let Some(text) = path.to_str() {
            Ok(json!(text))
        } else {
            url::Url::from_file_path(path)
                .map(|url| json!(url.as_str()))
                .map_err(|_| invalid("Cannot encode local preference path"))
        }
    }
    pub fn local_path(&self, key: &str) -> Option<std::path::PathBuf> {
        preference_path(self.string(key))
    }
    pub fn window_bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let value = self.values.get("windowBounds")?;
        Some((
            value["x"].as_f64()? as f32,
            value["y"].as_f64()? as f32,
            value["width"].as_f64()? as f32,
            value["height"].as_f64()? as f32,
        ))
    }
    pub fn bool(&self, key: &str) -> bool {
        self.values
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    pub fn string(&self, key: &str) -> &str {
        self.values.get(key).and_then(Value::as_str).unwrap_or("")
    }
    pub fn number(&self, key: &str) -> f64 {
        self.values.get(key).and_then(Value::as_f64).unwrap_or(0.)
    }
    pub fn liquid_glass_source(&self) -> &str {
        match self.values.get("liquidGlassSource") {
            None => default_liquid_glass_source(),
            Some(value) => value.as_str().unwrap_or(""),
        }
    }
    pub fn liquid_glass_range(&self) -> u32 {
        self.values
            .get("liquidGlassRange")
            .and_then(Value::as_f64)
            .filter(|value| {
                value.is_finite() && value.fract() == 0. && (0. ..=100.).contains(value)
            })
            .map(|value| value as u32)
            .unwrap_or(60)
    }
    pub fn set(&mut self, key: &str, value: Value) -> Result<()> {
        let mut next = self.clone();
        next.values.insert(key.into(), value);
        if key == "languageOptions"
            && !matches!(next.string("language"), "zh" | "en")
            && !crate::language_plugins::options(&next)
                .iter()
                .any(|p| p["code"] == next.string("language") && p["enabled"] == true)
        {
            next.values.insert("language".into(), "en".into());
        }
        if key == "menuPlugins" {
            let menus = crate::menu_plugins::MenuRegistry::from_value(&next.values[key])?;
            if !menus.uses_system_menu() {
                next.values
                    .insert("useSystemContextMenu".into(), false.into());
            }
        } else if key == "useSystemContextMenu" {
            let mut menus = crate::menu_plugins::MenuRegistry::from_settings(self);
            let enabled = next.values[key]
                .as_bool()
                .ok_or_else(|| invalid("useSystemContextMenu must be a boolean"))?;
            if enabled {
                menus.enable_for_selection()?;
            }
            next.values
                .insert("menuPlugins".into(), serde_json::to_value(menus)?);
        }
        next.validate()?;
        if key == "accentColor" {
            next.clear_color_overrides();
            next.values.remove("surfaceSeed");
            let mut themes = crate::theme_plugins::ThemeRegistry::from_settings(&next);
            themes.clear();
            next.values
                .insert("themePlugins".into(), serde_json::to_value(themes)?);
        }
        *self = next;
        Ok(())
    }
    pub fn validate(&self) -> Result<()> {
        reject_secrets(&Value::Object(self.values.clone()))?;
        for (key, value) in &self.values {
            if !FIELDS.contains(&key.as_str()) {
                return Err(invalid(format!("Unknown preference {key}")));
            }
            if BOOLS.contains(&key.as_str()) && !value.is_boolean() {
                return Err(invalid(format!("{key} must be boolean")));
            }
            if let Some((_, min, max)) = RANGES.iter().find(|(field, _, _)| field == key)
                && !value
                    .as_f64()
                    .is_some_and(|n| n.is_finite() && n.fract() == 0. && n >= *min && n <= *max)
            {
                return Err(invalid(format!("{key} must be between {min} and {max}")));
            }
            if (key.starts_with("color") || matches!(key.as_str(), "accentColor" | "surfaceSeed"))
                && !value.is_null()
                && !value.as_str().is_some_and(|color| {
                    valid_color(color) && (key.starts_with("color") || color.len() == 7)
                })
            {
                return Err(invalid(format!("{key} must be a hex color")));
            }
        }
        for (key, allowed) in [
            ("mode", &["light", "dark", "auto", "schedule"][..]),
            ("listDensity", &["relaxed", "normal", "compact", "ultra"]),
            ("crossWindowDropDefault", &["copy", "move", "ask"]),
        ] {
            if !allowed.contains(&self.string(key)) {
                return Err(invalid(format!("Invalid {key}")));
            }
        }
        if !["native", "wallpaper"].contains(&self.liquid_glass_source()) {
            return Err(invalid("Invalid liquidGlassSource"));
        }
        for key in [
            "contextMenuExtensions",
            "terminalScripts",
            "languageOptions",
            "customColorPalettes",
            "aiProviders",
        ] {
            if !self.values.get(key).is_some_and(Value::is_array) {
                return Err(invalid(format!("{key} must be an array")));
            }
        }
        validate_list_columns(self)?;
        theme_bindings::validate(self)?;
        shortcuts::validate(self)?;
        if let Some(value) = self.values.get("toolbarLayout") {
            toolbar::ToolbarLayout::from_value(value)?;
        }
        terminals::validate(self)?;
        validate_nested(self)?;
        if let Some(value) = self.values.get("plugins") {
            let registry: crate::plugins::PluginRegistry = serde_json::from_value(value.clone())
                .map_err(|error| invalid(format!("Invalid plugins settings: {error}")))?;
            registry.validate()?;
        }
        if let Some(value) = self.values.get("themePlugins") {
            let registry: crate::theme_plugins::ThemeRegistry =
                serde_json::from_value(value.clone())
                    .map_err(|error| invalid(format!("Invalid themePlugins settings: {error}")))?;
            registry.validate()?;
        }
        if let Some(value) = self.values.get("materialPlugins") {
            crate::material_plugins::MaterialRegistry::from_value(value)?;
        }
        if let Some(value) = self.values.get("iconPlugins") {
            crate::icon_plugins::IconRegistry::from_value(value)?;
        }
        if let Some(value) = self.values.get("menuPlugins") {
            let menus = crate::menu_plugins::MenuRegistry::from_value(value)?;
            if self.bool("useSystemContextMenu") && !menus.uses_system_menu() {
                return Err(invalid("System menus require an enabled menu provider"));
            }
        }
        if let Some(value) = self.values.get("finderPlugins") {
            crate::finder_plugins::FinderServiceRegistry::from_value(value)?;
        }
        Ok(())
    }
    pub fn from_legacy(value: &Value) -> Result<(Self, Vec<String>)> {
        let (settings, warnings) = Self::from_legacy_with_warnings(value)?;
        Ok((
            settings,
            warnings.into_iter().map(|warning| warning.detail).collect(),
        ))
    }
    pub fn from_legacy_with_warnings(value: &Value) -> Result<(Self, Vec<AppError>)> {
        let object = value
            .as_object()
            .ok_or_else(|| invalid("Settings must be an object"))?;
        let mut result = Self::default();
        if !object.contains_key("themeBindings") {
            result.values.remove("themeBindings");
        }
        let mut warnings = Vec::new();
        for (key, value) in object {
            if is_secret_key(key) {
                warnings.push(import_warning(
                    "settings.credential_ignored",
                    format!("Ignored credential field {key}; enter it in the new app"),
                ));
                continue;
            }
            if !FIELDS.contains(&key.as_str()) {
                warnings.push(import_warning(
                    "settings.unsupported",
                    format!("Unsupported legacy preference {key}"),
                ));
                continue;
            }
            let mut clean = value.clone();
            strip_secrets(&mut clean, &mut warnings);
            if let Some((_, min, max)) = RANGES.iter().find(|(field, _, _)| field == key)
                && let Some(n) = clean.as_f64()
                && (n < *min || n > *max)
            {
                warnings.push(import_warning(
                    "settings.clamped",
                    format!("Clamped {key} to supported range"),
                ));
                clean = json!(n.clamp(*min, *max));
            }
            result.values.insert(key.clone(), clean);
        }
        if let Some(value) = result.values.get_mut("themePlugins") {
            let mut registry: crate::theme_plugins::ThemeRegistry =
                serde_json::from_value(value.clone())
                    .map_err(|error| invalid(format!("Invalid themePlugins settings: {error}")))?;
            let claimed_bundled = registry.packages.iter().any(|installed| installed.bundled);
            for installed in &mut registry.packages {
                installed.bundled = false;
            }
            *value = serde_json::to_value(registry)?;
            if claimed_bundled {
                warnings.push(import_warning(
                    "settings.theme_source_ignored",
                    "Imported theme source is local; bundled authority belongs to the host",
                ));
            }
        }
        if let Some(value) = result.values.get_mut("materialPlugins") {
            let mut registry = crate::material_plugins::MaterialRegistry::from_value(value)?;
            let claimed_bundled = registry.packages.iter().any(|installed| installed.bundled);
            for installed in &mut registry.packages {
                installed.bundled = false;
            }
            *value = serde_json::to_value(registry)?;
            if claimed_bundled {
                warnings.push(import_warning(
                    "settings.material_source_ignored",
                    "Imported material source is local; bundled authority belongs to the host",
                ));
            }
        }
        if let Some(value) = result.values.get_mut("iconPlugins") {
            let mut registry = crate::icon_plugins::IconRegistry::from_value(value)?;
            let claimed = registry.packages.iter().any(|p| p.bundled);
            for entry in &mut registry.packages {
                entry.bundled = false;
            }
            *value = serde_json::to_value(registry)?;
            if claimed {
                warnings.push(import_warning(
                    "settings.icon_source_ignored",
                    "Imported icon source is local; bundled authority belongs to the host",
                ));
            }
        }
        if let Some(value) = result.values.get("menuPlugins") {
            let mut menus = crate::menu_plugins::MenuRegistry::from_value(value)?;
            let claimed = menus.packages.iter().any(|p| p.bundled);
            for installed in &mut menus.packages {
                installed.bundled = false;
            }
            result.values.insert(
                "useSystemContextMenu".into(),
                (result.bool("useSystemContextMenu") && menus.uses_system_menu()).into(),
            );
            result
                .values
                .insert("menuPlugins".into(), serde_json::to_value(menus)?);
            if claimed {
                warnings.push(import_warning(
                    "settings.menu_source_ignored",
                    "Imported menu source is local; bundled authority belongs to the host",
                ));
            }
        }
        if let Some(value) = result.values.get("finderPlugins") {
            let mut finder = crate::finder_plugins::FinderServiceRegistry::from_value(value)?;
            let claimed = finder.packages.iter().any(|p| p.bundled);
            for installed in &mut finder.packages {
                installed.bundled = false;
                installed.injected = false;
            }
            result
                .values
                .insert("finderPlugins".into(), serde_json::to_value(finder)?);
            if claimed {
                warnings.push(import_warning(
                    "settings.finder_source_ignored",
                    "Imported Finder service source is local; bundled authority belongs to the host",
                ));
            }
        }
        if let Some(entries) = result
            .values
            .get_mut("languageOptions")
            .and_then(Value::as_array_mut)
        {
            let mut claimed = false;
            for option in entries {
                if option["bundled"] == true {
                    claimed = true;
                    option["bundled"] = false.into();
                }
            }
            if claimed {
                warnings.push(import_warning(
                    "settings.language_source_ignored",
                    "Imported language source is local; bundled authority belongs to the host",
                ));
            }
        }
        for key in ["gridWidth", "gridHeight"] {
            if !object.contains_key(key)
                && let Some(size) = result.values.get("gridSize").cloned()
            {
                result.values.insert(key.into(), size);
            }
        }
        let wallpaper = result.string("wallpaperUrl").to_owned();
        if wallpaper.starts_with("asset:")
            || wallpaper.starts_with("http://asset.localhost/")
            || wallpaper.starts_with("https://asset.localhost/")
        {
            match legacy_wallpaper_path(&wallpaper) {
                Some(path) => {
                    result.values.insert("wallpaperUrl".into(), json!(path));
                    warnings.push(import_warning(
                        "settings.wallpaper_converted",
                        "Converted legacy wallpaper asset URL to a local path",
                    ));
                }
                None => {
                    result.values.insert("wallpaperUrl".into(), json!(""));
                    warnings.push(import_warning(
                        "settings.wallpaper_missing",
                        "Legacy wallpaper URL could not be resolved; reselect the image",
                    ));
                }
            }
        }
        if result.string("fontFamily") == "system-ui, sans-serif" {
            result.values.insert("fontFamily".into(), json!("system"));
        }
        for key in ["terminalScripts", "contextMenuExtensions"] {
            if let Some(entries) = result.values.get_mut(key).and_then(Value::as_array_mut) {
                for entry in entries {
                    if key == "terminalScripts"
                        && let Some(script) = entry.as_str()
                    {
                        *entry = json!({"script":script,"enabled":false});
                    }
                    if let Some(entry) = entry.as_object_mut() {
                        let executable = key == "terminalScripts"
                            || matches!(
                                entry.get("actionType").and_then(Value::as_str),
                                Some("shell" | "terminal")
                            );
                        if executable {
                            entry.insert("enabled".into(), json!(false));
                            entry.insert("pendingReview".into(), json!(true));
                            if key == "contextMenuExtensions" {
                                entry.insert("confirmExecution".into(), json!(true));
                            }
                        }
                        // Imported metadata cannot claim the application's built-in authority.
                        if key == "contextMenuExtensions" {
                            entry.remove("isSystem");
                        }
                    }
                }
            }
        }
        if object.contains_key("terminalArgs")
            || object.contains_key("customTerminalCommand")
            || object.contains_key("terminalScripts")
        {
            result
                .values
                .insert("terminalCommandsEnabled".into(), json!(false));
            warnings.push(import_warning(
                "settings.commands_review",
                "Imported terminal commands require review before enabling",
            ));
        }
        if !object.contains_key("aiProviders")
            && let Some(kind) = object.get("aiProvider").and_then(Value::as_str)
        {
            result.values.insert("aiProviders".into(),json!([{"id":"legacy-provider","name":"Imported provider","type":kind,"model":object.get("aiModel").and_then(Value::as_str).unwrap_or(""),"baseUrl":if kind == "ollama" { object.get("aiOllamaEndpoint").and_then(Value::as_str).unwrap_or("") } else { "" },"enabled":true}]));
            result
                .values
                .insert("aiActiveProvider".into(), json!("legacy-provider"));
        }
        if result.string("defaultHomePath").trim().is_empty() {
            result
                .values
                .insert("defaultHomePath".into(), json!("aether://home"));
        }
        if let Some(providers) = result
            .values
            .get_mut("aiProviders")
            .and_then(Value::as_array_mut)
        {
            for provider in providers {
                if let Some(provider) = provider.as_object_mut() {
                    for key in ["secretId", "secret_id"] {
                        if provider.remove(key).is_some() {
                            warnings.push(import_warning("settings.credential_ignored", "Ignored imported credential reference; enter credentials in the new app"));
                        }
                    }
                    provider.insert("revision".into(), json!(0));
                }
            }
        }
        let active = result.string("aiActiveProvider").to_owned();
        if !active.is_empty()
            && !result
                .values
                .get("aiProviders")
                .and_then(Value::as_array)
                .is_some_and(|items| {
                    items.iter().any(|p| {
                        p.get("id").and_then(Value::as_str) == Some(&active)
                            && p.get("enabled").and_then(Value::as_bool) == Some(true)
                    })
                })
        {
            result.values.insert("aiActiveProvider".into(), json!(""));
            warnings.push(import_warning(
                "settings.provider_missing",
                "Active provider is unavailable; select a provider",
            ));
        }
        result.validate()?;
        Ok((result, warnings))
    }
}

fn validate_list_columns(settings: &Settings) -> Result<()> {
    const COLUMNS: &[&str] = &[
        "name",
        "modified",
        "size",
        "kind",
        "created",
        "extension",
        "directory",
        "tags",
        "lastOpened",
    ];
    if let Some(value) = settings.values.get("listColumns") {
        let columns = value
            .as_array()
            .ok_or_else(|| invalid("listColumns must be an array"))?;
        let mut seen = std::collections::HashSet::new();
        for column in columns {
            let id = column
                .as_str()
                .ok_or_else(|| invalid("List column must be a string"))?;
            if !COLUMNS.contains(&id) || !seen.insert(id) {
                return Err(invalid("List columns must be known and unique"));
            }
        }
        if !seen.contains("name") {
            return Err(invalid("The name column is required"));
        }
    }
    if let Some(value) = settings.values.get("listColumnWidths") {
        let widths = value
            .as_object()
            .ok_or_else(|| invalid("listColumnWidths must be an object"))?;
        for (id, width) in widths {
            let minimum = if id == "name" { 160. } else { 80. };
            if !COLUMNS.contains(&id.as_str())
                || !width.as_f64().is_some_and(|value| {
                    value.is_finite() && value.fract() == 0. && (minimum..=800.).contains(&value)
                })
            {
                return Err(invalid("Invalid list column width"));
            }
        }
    }
    Ok(())
}

pub(crate) fn preference_path(value: &str) -> Option<std::path::PathBuf> {
    if value.contains('\0') {
        return None;
    }
    let path = std::path::Path::new(value);
    if path.is_absolute() {
        return Some(path.to_owned());
    }
    let url = url::Url::parse(value).ok()?;
    if url.scheme() != "file"
        || url.host_str().is_some_and(|host| host != "localhost")
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    url.to_file_path().ok().filter(|path| path.is_absolute())
}
fn invalid(detail: impl Into<String>) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, detail)
}
pub(crate) fn valid_color(value: &str) -> bool {
    value.starts_with('#')
        && matches!(value.len(), 7 | 9)
        && value[1..].bytes().all(|c| c.is_ascii_hexdigit())
}
fn is_secret_key(key: &str) -> bool {
    matches!(
        key.to_ascii_lowercase().replace('_', "").as_str(),
        "apikey"
            | "aiapikey"
            | "password"
            | "passphrase"
            | "privatekeypassphrase"
            | "accesstoken"
            | "refreshtoken"
    )
}
pub(crate) fn reject_secrets(value: &Value) -> Result<()> {
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                if is_secret_key(key) {
                    return Err(invalid("Credentials belong in SecretStore"));
                }
                reject_secrets(value)?;
            }
        }
        Value::Array(values) => {
            for value in values {
                reject_secrets(value)?;
            }
        }
        _ => {}
    }
    Ok(())
}
fn import_warning(code: &str, detail: impl Into<String>) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, detail).with_code(code)
}
pub(crate) fn strip_secrets(value: &mut Value, warnings: &mut Vec<AppError>) {
    match value {
        Value::Object(map) => {
            map.retain(|key, _| {
                if is_secret_key(key) {
                    warnings.push(import_warning(
                        "settings.credential_ignored",
                        format!("Ignored credential field {key}"),
                    ));
                    false
                } else {
                    true
                }
            });
            for value in map.values_mut() {
                strip_secrets(value, warnings);
            }
        }
        Value::Array(values) => {
            for value in values {
                strip_secrets(value, warnings);
            }
        }
        _ => {}
    }
}

const COLOR_FIELDS: &[&str] = &[
    "colorIcon",
    "colorSelectedFg",
    "colorSelectedBg",
    "colorHoverFg",
    "colorHoverBg",
    "colorPanelBg",
    "colorTextPrimary",
    "colorTextSecondary",
    "colorBorder",
    "colorDivider",
    "colorShadow",
    "colorActiveIconBg",
    "colorTagSelected",
    "colorSearchBg",
    "colorAppBg",
];

fn text<'a>(map: &'a Map<String, Value>, key: &str, max: usize, required: bool) -> Result<&'a str> {
    match map.get(key) {
        None if !required => Ok(""),
        Some(Value::String(value))
            if value.len() <= max
                && !value.contains('\0')
                && (!required || !value.trim().is_empty()) =>
        {
            Ok(value)
        }
        _ => Err(invalid(format!(
            "{key} must be {}text of at most {max} bytes",
            if required { "non-empty " } else { "" }
        ))),
    }
}
fn boolean(map: &Map<String, Value>, key: &str, required: bool) -> Result<()> {
    match map.get(key) {
        None if !required => Ok(()),
        Some(Value::Bool(_)) => Ok(()),
        _ => Err(invalid(format!("{key} must be boolean"))),
    }
}
fn objects<'a>(
    settings: &'a Settings,
    key: &str,
    max: usize,
) -> Result<Vec<&'a Map<String, Value>>> {
    let values = settings
        .values
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| invalid(format!("{key} must be an array")))?;
    if values.len() > max {
        return Err(invalid(format!("{key} exceeds {max} entries")));
    }
    values
        .iter()
        .map(|item| {
            item.as_object()
                .ok_or_else(|| invalid(format!("{key} entries must be objects")))
        })
        .collect()
}
fn unique(
    map: &Map<String, Value>,
    key: &str,
    seen: &mut std::collections::HashSet<String>,
) -> Result<()> {
    let id = text(map, key, 256, true)?;
    if !seen.insert(id.to_owned()) {
        return Err(invalid(format!("Duplicate {key}")));
    }
    Ok(())
}
fn http_url(raw: &str) -> Result<()> {
    if raw.is_empty() {
        return Ok(());
    }
    let parsed = url::Url::parse(raw).map_err(|_| invalid("Invalid URL"))?;
    if !matches!(parsed.scheme(), "http" | "https")
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(invalid("URL must use HTTP(S) without embedded credentials"));
    }
    Ok(())
}
fn validate_nested(settings: &Settings) -> Result<()> {
    if let Some(bounds) = settings
        .values
        .get("windowBounds")
        .filter(|value| !value.is_null())
    {
        let x = bounds["x"].as_f64();
        let y = bounds["y"].as_f64();
        let width = bounds["width"].as_f64();
        let height = bounds["height"].as_f64();
        if bounds.as_object().is_none_or(|values| values.len() != 4)
            || !x.is_some_and(|n| n.is_finite() && (-100000. ..=100000.).contains(&n))
            || !y.is_some_and(|n| n.is_finite() && (-100000. ..=100000.).contains(&n))
            || !width.is_some_and(|n| n.is_finite() && (900. ..=20000.).contains(&n))
            || !height.is_some_and(|n| n.is_finite() && (600. ..=20000.).contains(&n))
        {
            return Err(invalid(
                "windowBounds must contain finite x, y, width and height coordinates",
            ));
        }
    }
    for (key, max) in [
        ("fontFamily", 256),
        ("wallpaperUrl", 8192),
        ("terminalApp", 8192),
        ("terminalArgs", 65536),
        ("customTerminalCommand", 65536),
        ("defaultHomePath", 16384),
        ("language", 64),
        ("aiActiveProvider", 256),
    ] {
        text(
            &settings.values,
            key,
            max,
            matches!(key, "fontFamily" | "defaultHomePath" | "language"),
        )?;
    }
    let wallpaper = settings.string("wallpaperUrl");
    if !wallpaper.is_empty() && preference_path(wallpaper).is_none() {
        http_url(wallpaper)?;
    }
    let home = settings.string("defaultHomePath");
    if home.starts_with("file:") && preference_path(home).is_none() {
        return Err(invalid("The home preference requires a local file URL"));
    }
    let mut seen = std::collections::HashSet::new();
    for provider in objects(settings, "aiProviders", 64)? {
        unique(provider, "id", &mut seen)?;
        text(provider, "name", 120, true)?;
        boolean(provider, "enabled", true)?;
        if !matches!(
            text(provider, "type", 20, true)?,
            "claude" | "openai" | "ollama"
        ) {
            return Err(invalid("Unknown AI provider type"));
        }
        http_url(text(provider, "baseUrl", 8192, false)?)?;
        text(provider, "model", 512, false)?;
        if let Some(revision) = provider.get("revision")
            && !revision.is_u64()
        {
            return Err(invalid("Provider revision must be a non-negative integer"));
        }
        if let Some(secret) = provider.get("secretId")
            && !secret.is_null()
            && !secret
                .as_str()
                .is_some_and(|s| s.starts_with("ai:") && s.len() <= 1024)
        {
            return Err(invalid("Invalid provider secret reference"));
        }
        let allowed = [
            "id", "revision", "name", "type", "baseUrl", "model", "enabled", "secretId",
        ];
        if provider.keys().any(|key| !allowed.contains(&key.as_str())) {
            return Err(invalid("Unknown provider field"));
        }
    }
    let active = settings.string("aiActiveProvider");
    if !active.is_empty()
        && !settings.values["aiProviders"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["id"].as_str() == Some(active) && p["enabled"].as_bool() == Some(true))
    {
        return Err(invalid("The active provider must exist and be enabled"));
    }
    seen.clear();
    for extension in objects(settings, "contextMenuExtensions", 128)? {
        unique(extension, "id", &mut seen)?;
        text(extension, "label", 120, true)?;
        boolean(extension, "enabled", true)?;
        for key in ["isSystem", "confirmExecution", "pendingReview"] {
            boolean(extension, key, false)?;
        }
        let kind = text(extension, "actionType", 32, false)?;
        if !matches!(
            kind,
            "" | "terminal"
                | "shell"
                | "url"
                | "placeholder"
                | "ai-assistant"
                | "ai-history"
                | "calculate-hash"
        ) {
            return Err(invalid("Unknown extension action type"));
        }
        for (key, max) in [
            ("terminalApp", 256),
            ("terminalArgs", 65536),
            ("command", 65536),
            ("urlTemplate", 8192),
        ] {
            text(extension, key, max, false)?;
        }
        if let Some(value) = extension.get("workingDirectory")
            && !matches!(value.as_str(), Some("current" | "selection"))
        {
            return Err(invalid("Invalid extension working directory"));
        }
        if extension.get("pendingReview").and_then(Value::as_bool) == Some(true)
            && extension.get("enabled").and_then(Value::as_bool) == Some(true)
        {
            return Err(invalid("Review imported extension before enabling it"));
        }
        if kind == "url" {
            let template = text(extension, "urlTemplate", 8192, true)?;
            let parsed = url::Url::parse(template).map_err(|_| invalid("Invalid extension URL"))?;
            if !matches!(parsed.scheme(), "http" | "https" | "mailto")
                || !parsed.username().is_empty()
                || parsed.password().is_some()
            {
                return Err(invalid("Unsupported extension URL scheme or credentials"));
            }
        }
    }
    for script in objects(settings, "terminalScripts", 128)? {
        if !script.get("script").is_some_and(Value::is_string) {
            return Err(invalid("Script command must be text"));
        }
        text(script, "script", 65536, false)?;
        if script.contains_key("scriptPath") {
            let path = text(script, "scriptPath", 8192, true)?;
            if preference_path(path).is_none() {
                return Err(invalid("Script file must use an absolute local path"));
            }
        }
        boolean(script, "enabled", true)?;
        boolean(script, "pendingReview", false)?;
        if script.get("pendingReview").and_then(Value::as_bool) == Some(true)
            && script["enabled"] == true
        {
            return Err(invalid("Review imported script before enabling it"));
        }
    }
    seen.clear();
    for palette in objects(settings, "customColorPalettes", 24)? {
        unique(palette, "id", &mut seen)?;
        text(palette, "name", 120, true)?;
        if !valid_color(text(palette, "accentColor", 7, true)?) {
            return Err(invalid("Invalid palette seed"));
        }
        if let Some(surface) = palette.get("surfaceSeed").filter(|value| !value.is_null())
            && !surface
                .as_str()
                .is_some_and(|color| color.len() == 7 && valid_color(color))
        {
            return Err(invalid("Invalid palette surface seed"));
        }
        boolean(palette, "exactPaletteColors", false)?;
        let colors = palette
            .get("colors")
            .and_then(Value::as_object)
            .ok_or_else(|| invalid("Palette colors must be an object"))?;
        if colors.iter().any(|(key, value)| {
            !COLOR_FIELDS.contains(&key.as_str()) || !value.as_str().is_some_and(valid_color)
        }) {
            return Err(invalid("Palette contains an unknown role or invalid color"));
        }
    }
    languages::validate(settings)?;
    Ok(())
}

fn legacy_wallpaper_path(raw: &str) -> Option<String> {
    let url = url::Url::parse(raw).ok()?;
    if !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    let permitted = (url.scheme() == "asset" && url.host_str() == Some("localhost"))
        || (matches!(url.scheme(), "http" | "https") && url.host_str() == Some("asset.localhost"));
    if !permitted {
        return None;
    }
    let encoded = url.path().strip_prefix('/').unwrap_or(url.path());
    let mut bytes = Vec::with_capacity(encoded.len());
    let raw = encoded.as_bytes();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%' {
            let pair = raw.get(i + 1..i + 3)?;
            let hex = std::str::from_utf8(pair).ok()?;
            bytes.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            bytes.push(raw[i]);
            i += 1;
        }
    }
    let mut path = String::from_utf8(bytes).ok()?;
    if !path.starts_with('/') {
        path.insert(0, '/');
    }
    if path.contains('\0') || !std::path::Path::new(&path).is_absolute() {
        return None;
    }
    Some(path)
}
