use super::{Settings, invalid, preference_path};
use crate::Result;
use serde_json::{Value, json};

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

impl Settings {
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
        let selected = if is_system(selected) {
            "Terminal"
        } else {
            selected
        };
        let mut next = self.clone();
        let mut options = self.terminal_options(installed);
        if !options.iter().any(|value| value == selected) {
            options.push(selected.to_owned());
        }
        next.values.insert("terminalApp".into(), json!(selected));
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
            next.values.insert("terminalApp".into(), json!("Terminal"));
        }
        next.values.insert("terminalOptions".into(), json!(options));
        next.validate()?;
        *self = next;
        Ok(())
    }
}

pub(super) fn validate(settings: &Settings) -> Result<()> {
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
