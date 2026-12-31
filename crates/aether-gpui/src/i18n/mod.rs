mod errors;
pub use errors::{UiError, app_error, display_error, terminal_error};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Chinese,
    English,
}
impl Language {
    pub fn text(self, zh: &str, en: &str) -> String {
        if self == current_language() {
            text(zh, en)
        } else {
            if self == Self::Chinese { zh } else { en }.to_owned()
        }
    }
}

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap},
    sync::OnceLock,
};
thread_local! {
    static LANGUAGE: Cell<Language> = const { Cell::new(Language::Chinese) };
    static IMPORTED: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

pub fn set_language(language: Language) {
    LANGUAGE.with(|current| current.set(language));
}
pub fn current_language() -> Language {
    LANGUAGE.with(Cell::get)
}
fn english() -> &'static HashMap<&'static str, &'static str> {
    static DICTIONARY: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    DICTIONARY.get_or_init(|| {
        include_str!("en.tsv")
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect()
    })
}
/// Translate UI copy only. Never pass a file name, path, server name or model output.
pub fn tr(source: &str) -> String {
    if let Some(value) = IMPORTED.with(|pack| pack.borrow().get(source).cloned()) {
        return value;
    }
    if current_language() == Language::English {
        english().get(source).copied().unwrap_or(source).to_owned()
    } else {
        source.to_owned()
    }
}

pub fn text(zh: &str, en: &str) -> String {
    IMPORTED
        .with(|pack| pack.borrow().get(zh).cloned())
        .unwrap_or_else(|| {
            if current_language() == Language::Chinese {
                zh
            } else {
                en
            }
            .to_owned()
        })
}

fn arguments(message: &str) -> Result<BTreeMap<String, usize>, UiError> {
    let mut result = BTreeMap::new();
    let mut chars = message.chars().peekable();
    let mut positional = 0usize;
    while let Some(c) = chars.next() {
        if c == '{' {
            if chars.peek() == Some(&'{') {
                chars.next();
                continue;
            }
            let mut token = String::new();
            let mut closed = false;
            for c in chars.by_ref() {
                if c == '}' {
                    closed = true;
                    break;
                }
                if c == '{' {
                    return Err("翻译占位符不能嵌套。".into());
                }
                token.push(c);
            }
            if !closed {
                return Err("翻译占位符缺少右括号。".into());
            }
            let key = token.split(':').next().unwrap_or("");
            let key = if key.is_empty() {
                let key = positional.to_string();
                positional += 1;
                key
            } else {
                key.to_owned()
            };
            *result.entry(key).or_insert(0) += 1;
        } else if c == '}' && chars.next() != Some('}') {
            return Err("翻译包含不匹配的右括号。".into());
        }
    }
    Ok(result)
}
pub fn validate_message(source: &str, target: &str) -> Result<(), UiError> {
    if target.len() > 16 * 1024 || target.contains('\0') {
        return Err("翻译过长或包含无效字符。".into());
    }
    if arguments(source)? != arguments(target)? {
        return Err("翻译必须保留原文的格式占位符。".into());
    }
    Ok(())
}
/// Language packs are data, keyed by established source copy, never executable modules.
pub fn validate_pack(messages: &HashMap<String, String>) -> Result<(), UiError> {
    if messages.len() > 10000
        || messages
            .iter()
            .map(|(a, b)| a.len() + b.len())
            .sum::<usize>()
            > 2 * 1024 * 1024
    {
        return Err("语言包超出大小或条目数量限制。".into());
    }
    for (source, target) in messages {
        if !english().contains_key(source.as_str()) {
            return Err(UiError::Context("未知翻译项", source.clone()));
        }
        validate_message(source, target)?;
    }
    Ok(())
}
pub fn install_pack(messages: HashMap<String, String>) -> Result<(), UiError> {
    validate_pack(&messages)?;
    IMPORTED.with(|pack| *pack.borrow_mut() = messages);
    Ok(())
}
pub fn clear_pack() {
    IMPORTED.with(|pack| pack.borrow_mut().clear());
}

/// Choose one locale for controls and native menus. Missing imported keys use
/// English; imported messages never affect filesystem names or model output.
pub fn apply_settings(
    settings: &aether_core::Settings,
    system_language: &str,
) -> Result<Language, UiError> {
    let normalized = system_language.replace('_', "-").to_ascii_lowercase();
    let code = if settings.bool("followSystemLanguage") {
        if normalized.starts_with("zh") {
            "zh"
        } else {
            aether_core::language_plugins::options(settings)
                .iter()
                .find(|p| {
                    p["enabled"] == true
                        && p["messages"].is_object()
                        && p["code"].as_str().is_some_and(|code| {
                            normalized == code || normalized.starts_with(&format!("{code}-"))
                        })
                })
                .and_then(|p| p["code"].as_str())
                .unwrap_or("en")
        }
    } else {
        settings.string("language")
    };
    let language = if code == "zh" {
        Language::Chinese
    } else {
        Language::English
    };
    clear_pack();
    set_language(language);
    if !matches!(code, "zh" | "en") {
        let option = settings.values["languageOptions"]
            .as_array()
            .and_then(|options| {
                options
                    .iter()
                    .find(|item| item["code"] == code && item["enabled"] == true)
            })
            .ok_or_else(|| UiError::Context("语言包不可用", code.into()))?;
        let messages = option
            .get("messages")
            .ok_or_else(|| UiError::Context("语言包没有翻译内容", code.into()))?;
        let messages: HashMap<String, String> =
            serde_json::from_value(messages.clone()).map_err(UiError::from)?;
        if option["source"] == "plugin" {
            for (source, target) in &messages {
                aether_core::language_plugins::validate_message(source, target)
                    .map_err(UiError::from)?;
            }
            IMPORTED.with(|pack| *pack.borrow_mut() = messages);
        } else {
            install_pack(messages)?;
        }
    }
    Ok(language)
}

pub fn message_count() -> usize {
    english().len()
}

pub fn template() -> serde_json::Value {
    serde_json::json!({
        "code": "example", "label": "Example language", "nativeLabel": "Example language",
        "messages": english().iter().map(|(source,target)| (source.to_string(), target.to_string())).collect::<BTreeMap<_,_>>()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundled_languages_cover_dictionary_and_follow_enabled_locale() {
        let mut settings = aether_core::Settings::default();
        for package in aether_core::language_plugins::bundled_packages() {
            for source in english().keys() {
                assert!(
                    package.contributes.language.messages.contains_key(*source),
                    "{} missing {source}",
                    package.id
                );
            }
            aether_core::language_plugins::install(&mut settings, package, true).unwrap();
        }
        for (code, expected, missing) in [
            ("fr", "Paramètres", "French fallback"),
            ("de", "Einstellungen", "German fallback"),
            ("ru", "Настройки", "Russian fallback"),
        ] {
            settings.set("language", code.into()).unwrap();
            let language = apply_settings(&settings, "zh-Hans").unwrap();
            assert_eq!(tr("设置"), expected);
            assert_eq!(language.text("设置", "Settings"), expected);
            assert_eq!(text("未注册提示", missing), missing);
            assert_eq!(tr("我的文件.txt"), "我的文件.txt");
            settings.set("followSystemLanguage", true.into()).unwrap();
            apply_settings(&settings, &format!("{code}-FR")).unwrap();
            assert_eq!(tr("设置"), expected);
            aether_core::language_plugins::set_enabled(
                &mut settings,
                &format!("official.language-{code}"),
                false,
            )
            .unwrap();
            apply_settings(&settings, code).unwrap();
            assert_eq!(tr("设置"), "Settings");
            settings.set("followSystemLanguage", false.into()).unwrap();
        }
        clear_pack();
        set_language(Language::Chinese);
    }
    #[test]
    fn locale_switch_translates_controls_without_changing_unknown_file_names() {
        set_language(Language::English);
        assert_eq!(tr("新建文件夹"), "New folder");
        assert_eq!(tr("我的文件.txt"), "我的文件.txt");
        set_language(Language::Chinese);
        assert_eq!(tr("新建文件夹"), "新建文件夹");
    }
    #[test]
    fn imported_translation_cannot_change_format_arguments() {
        assert!(validate_message("已选择 {count} 项", "Selected {count} files").is_ok());
        assert!(validate_message("已选择 {count} 项", "Selected {other} files").is_err());
        assert!(validate_message("{0} / {1}", "{1} of {0}").is_ok());
    }
    #[test]
    fn dictionary_has_no_duplicate_source_keys() {
        let mut keys = std::collections::HashSet::new();
        for line in include_str!("en.tsv").lines() {
            let (source, target) = line.split_once('\t').expect("translation columns");
            assert!(!target.trim().is_empty());
            assert!(keys.insert(source), "duplicate {source}");
        }
    }
    #[test]
    fn imported_pack_is_active_only_for_its_selected_locale() {
        let mut settings = aether_core::Settings::default();
        settings
            .set(
                "languageOptions",
                serde_json::json!([{
                    "code":"ja", "label":"Japanese", "nativeLabel":"日本語", "enabled":true,
                    "source":"imported", "completeness":1, "messages":{"设置":"設定"}
                }]),
            )
            .unwrap();
        settings.set("language", serde_json::json!("ja")).unwrap();
        apply_settings(&settings, "en").unwrap();
        assert_eq!(tr("设置"), "設定");
        settings.set("followSystemLanguage", true.into()).unwrap();
        apply_settings(&settings, "zh-Hans-CN").unwrap();
        assert_eq!(tr("设置"), "设置");
        settings.set("followSystemLanguage", false.into()).unwrap();
        settings.set("language", "en".into()).unwrap();
        apply_settings(&settings, "zh").unwrap();
        assert_eq!(tr("设置"), "Settings");
        clear_pack();
    }
}
