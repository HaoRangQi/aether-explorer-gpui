use super::{Settings, boolean, invalid, objects, preference_path, text};
use crate::Result;
use serde_json::{Map, Value, json};

pub fn is_system(value: &str) -> bool {
    value == "Terminal"
        || preference_path(value).is_some_and(|path| {
            [
                "/System/Applications/Utilities/Terminal.app",
                "/Applications/Utilities/Terminal.app",
            ]
            .iter()
            .any(|system| path == std::path::Path::new(system))
        })
}

pub fn label(value: &str) -> String {
    preference_path(value)
        .map(|path| {
            path.file_stem()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned()
        })
        .unwrap_or_else(|| value.to_owned())
}

pub fn script_path(row: &Value) -> Option<std::path::PathBuf> {
    row.get("scriptPath")
        .and_then(Value::as_str)
        .and_then(preference_path)
}

pub(super) fn startup_defaults() -> Map<String, Value> {
    Map::from_iter([
        ("terminalCommandsEnabled".into(), json!(true)),
        ("customTerminalCommand".into(), json!("")),
        ("terminalArgs".into(), json!("")),
        ("terminalScripts".into(), json!([])),
    ])
}

fn identity(value: &str) -> &str {
    if is_system(value) { "Terminal" } else { value }
}

fn validate_startup(settings: &Map<String, Value>) -> Result<()> {
    boolean(settings, "terminalCommandsEnabled", true)?;
    for key in ["customTerminalCommand", "terminalArgs"] {
        text(settings, key, 65536, false)?;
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
    Ok(())
}

fn disable_imported_commands(profile: &mut Map<String, Value>) {
    profile.insert("terminalCommandsEnabled".into(), json!(false));
    if let Some(entries) = profile
        .get_mut("terminalScripts")
        .and_then(Value::as_array_mut)
    {
        for entry in entries {
            if let Some(script) = entry.as_str() {
                *entry = json!({"script":script});
            }
            if let Some(row) = entry.as_object_mut() {
                row.insert("enabled".into(), json!(false));
                row.insert("pendingReview".into(), json!(true));
            }
        }
    }
}

pub(crate) fn imports_startup(object: &Map<String, Value>) -> bool {
    startup_defaults()
        .keys()
        .any(|key| object.contains_key(key))
}

pub(super) fn require_import_review(settings: &mut Settings, object: &Map<String, Value>) -> bool {
    let mut review = imports_startup(object);
    if review {
        disable_imported_commands(&mut settings.values);
    }
    if let Some(profiles) = settings
        .values
        .get_mut("terminalProfiles")
        .and_then(Value::as_object_mut)
    {
        for profile in profiles.values_mut().filter_map(Value::as_object_mut) {
            disable_imported_commands(profile);
            review = true;
        }
    }
    review
}

impl Settings {
    // 活动终端沿用旧字段，只有非活动配置进入映射；旧设置首次切换时自然归档。
    pub(super) fn switch_terminal(&mut self, selected: &str) -> Result<()> {
        let selected = identity(selected);
        let previous = identity(self.string("terminalApp")).to_owned();
        if previous != selected {
            let defaults = startup_defaults();
            let mut current = Map::new();
            for (key, default) in &defaults {
                current.insert(
                    key.clone(),
                    self.values.remove(key).unwrap_or_else(|| default.clone()),
                );
            }
            let profiles = self
                .values
                .entry("terminalProfiles")
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .ok_or_else(|| invalid("Invalid terminal profiles"))?;
            if current != defaults && !previous.is_empty() {
                profiles.insert(previous, Value::Object(current));
            }
            let active = match profiles.remove(selected) {
                Some(Value::Object(profile)) => profile,
                None => defaults,
                _ => return Err(invalid("Invalid terminal profile")),
            };
            self.values.extend(active);
        }
        self.values.insert("terminalApp".into(), json!(selected));
        Ok(())
    }
    pub fn terminal_options(&self, installed: &[String]) -> Vec<String> {
        let mut options = self.values["terminalOptions"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| installed.to_vec());
        options.retain(|value| !is_system(value));
        options.insert(0, "Terminal".into());
        let selected = self.string("terminalApp");
        if !selected.is_empty()
            && !is_system(selected)
            && !options.iter().any(|value| value == selected)
        {
            options.push(selected.to_owned());
        }
        options
    }

    pub fn remember_terminal(&mut self, selected: &str, installed: &[String]) -> Result<()> {
        let selected = identity(selected);
        let mut next = self.clone();
        let mut options = self.terminal_options(installed);
        if !options.iter().any(|value| value == selected) {
            options.push(selected.to_owned());
        }
        next.switch_terminal(selected)?;
        next.values.insert("terminalOptions".into(), json!(options));
        next.validate()?;
        *self = next;
        Ok(())
    }

    pub fn remove_terminal(&mut self, removed: &str, installed: &[String]) -> Result<()> {
        if is_system(removed) {
            return Err(invalid("The system terminal cannot be removed"));
        }
        let mut next = self.clone();
        let options = self
            .terminal_options(installed)
            .into_iter()
            .filter(|value| value != removed)
            .collect::<Vec<_>>();
        if next.string("terminalApp") == removed {
            next.switch_terminal("Terminal")?;
        }
        if let Some(profiles) = next
            .values
            .get_mut("terminalProfiles")
            .and_then(Value::as_object_mut)
        {
            profiles.remove(removed);
        }
        next.values.insert("terminalOptions".into(), json!(options));
        next.validate()?;
        *self = next;
        Ok(())
    }

    pub fn has_terminal_startup(&self, app: &str) -> bool {
        let app = identity(app);
        if app == identity(self.string("terminalApp")) {
            startup_defaults()
                .iter()
                .any(|(key, default)| self.values.get(key).is_some_and(|value| value != default))
        } else {
            self.values
                .get("terminalProfiles")
                .is_some_and(|profiles| profiles.get(app).is_some())
        }
    }
}

pub(super) fn validate(settings: &Settings) -> Result<()> {
    validate_startup(&settings.values)?;
    if let Some(profiles) = settings.values.get("terminalProfiles") {
        let profiles = profiles
            .as_object()
            .ok_or_else(|| invalid("Invalid terminal profiles"))?;
        if profiles.len() > 32 {
            return Err(invalid("Too many terminal profiles"));
        }
        let defaults = startup_defaults();
        for (app, profile) in profiles {
            if app.trim().is_empty()
                || app.len() > 8192
                || app.contains('\0')
                || identity(app) != app
                || app == identity(settings.string("terminalApp"))
            {
                return Err(invalid("Invalid inactive terminal identity"));
            }
            let profile = profile
                .as_object()
                .filter(|row| {
                    row.len() == defaults.len() && defaults.keys().all(|key| row.contains_key(key))
                })
                .ok_or_else(|| invalid("Invalid terminal profile fields"))?;
            validate_startup(profile)?;
        }
    }
    let value = &settings.values["terminalOptions"];
    if value.is_null() {
        return Ok(());
    }
    let values = value
        .as_array()
        .ok_or_else(|| invalid("terminalOptions must be an array"))?;
    let mut seen = std::collections::HashSet::new();
    if values.len() > 32 || values.first().and_then(Value::as_str) != Some("Terminal") {
        return Err(invalid(
            "Terminal choices must start with Terminal and contain at most 32 entries",
        ));
    }
    for value in values {
        let value = value
            .as_str()
            .filter(|value| value.len() <= 8192)
            .ok_or_else(|| invalid("Invalid terminal option"))?;
        if !seen.insert(value) {
            return Err(invalid("Duplicate terminal option"));
        }
        if ![
            "Terminal",
            "iTerm",
            "Warp",
            "Ghostty",
            "Alacritty",
            "kitty",
            "WezTerm",
            "Otty",
        ]
        .contains(&value)
            && !preference_path(value).is_some_and(|path| is_application_path(&path))
        {
            return Err(invalid(
                "Terminal options require a known terminal or an absolute application path",
            ));
        }
    }
    Ok(())
}
pub fn is_application_path(path: &std::path::Path) -> bool {
    if !path.is_absolute() {
        return false;
    }
    #[cfg(windows)]
    {
        path.extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("exe") || extension.eq_ignore_ascii_case("com")
            })
    }
    #[cfg(not(windows))]
    {
        path.extension().is_some_and(|extension| extension == "app")
    }
}
pub fn application_path(value: &str) -> Option<std::path::PathBuf> {
    preference_path(value).filter(|path| is_application_path(path))
}
