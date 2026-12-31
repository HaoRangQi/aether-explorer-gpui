//! 语言插件复用 languageOptions，翻译数据与启停状态只有一个持久化来源。
use crate::{
    AppError, AppErrorKind, Result, Settings,
    plugins::{invalid, validate_id, validate_text},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const MAX_LANGUAGE_PACKAGE_BYTES: usize = 2 * 1024 * 1024;

pub fn bundled_packages() -> &'static [LanguagePackage] {
    static PACKAGES: std::sync::LazyLock<Vec<LanguagePackage>> = std::sync::LazyLock::new(|| {
        [
            include_bytes!("../../../plugins/languages/fr.json").as_slice(),
            include_bytes!("../../../plugins/languages/ru.json").as_slice(),
            include_bytes!("../../../plugins/languages/ja.json").as_slice(),
            include_bytes!("../../../plugins/languages/ko.json").as_slice(),
            include_bytes!("../../../plugins/languages/de.json").as_slice(),
        ]
        .into_iter()
        .map(|bytes| LanguagePackage::parse(bytes).expect("validated bundled language package"))
        .collect()
    });
    &PACKAGES
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LanguagePackage {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub contributes: LanguageContributions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageContributions {
    pub language: LanguageContribution,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LanguageContribution {
    pub code: String,
    pub native_label: String,
    pub messages: BTreeMap<String, String>,
}

impl LanguagePackage {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_LANGUAGE_PACKAGE_BYTES {
            return Err(invalid("Language package exceeds 2 MiB"));
        }
        let value: Value = serde_json::from_slice(bytes)?;
        if !value.is_object()
            || !value["contributes"].is_object()
            || !value["contributes"]["language"].is_object()
        {
            return Err(invalid(
                "Language package and contributions must be objects",
            ));
        }
        let package: Self = serde_json::from_value(value)?;
        package.validate()?;
        Ok(package)
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(invalid("Unsupported language schemaVersion; expected 1"));
        }
        validate_id(&self.id)?;
        validate_text(&self.name, 120, "language name")?;
        if !self.description.is_empty() {
            validate_text(&self.description, 2048, "language description")?;
        }
        validate_version(&self.version)?;
        let language = &self.contributes.language;
        validate_code(&language.code)?;
        validate_text(&language.native_label, 120, "native language name")?;
        if language.messages.is_empty() || language.messages.len() > 10000 {
            return Err(invalid("Language package requires 1..10000 messages"));
        }
        for (source, target) in &language.messages {
            validate_message(source, target)?;
        }
        if serde_json::to_vec(self)?.len() > MAX_LANGUAGE_PACKAGE_BYTES {
            return Err(invalid("Language package exceeds 2 MiB"));
        }
        Ok(())
    }
}

pub fn validate_code(code: &str) -> Result<()> {
    if code.is_empty()
        || code.len() > 32
        || matches!(code, "zh" | "en")
        || !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(invalid(
            "Language plugin requires a valid code other than built-in zh/en",
        ));
    }
    Ok(())
}

pub(crate) fn validate_version(version: &str) -> Result<()> {
    let parts = version.split('.').collect::<Vec<_>>();
    if version.len() > 32
        || parts.len() != 3
        || parts
            .iter()
            .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(invalid("Language version must use major.minor.patch"));
    }
    Ok(())
}

pub fn options(settings: &Settings) -> &[Value] {
    settings
        .values
        .get("languageOptions")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

pub fn plugin_id(option: &Value) -> String {
    option["pluginId"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| {
            format!(
                "local.language.{}",
                option["code"].as_str().unwrap_or_default()
            )
        })
}

pub fn is_plugin(option: &Value) -> bool {
    matches!(option["source"].as_str(), Some("plugin" | "imported"))
}

pub fn install(settings: &mut Settings, package: &LanguagePackage, bundled: bool) -> Result<()> {
    package.validate()?;
    let mut entries = options(settings).to_vec();
    let language = &package.contributes.language;
    if entries
        .iter()
        .any(|item| item["code"] == language.code && plugin_id(item) != package.id)
    {
        return Err(AppError::new(
            AppErrorKind::Conflict,
            format!(
                "Language {} already has an installed provider",
                language.code
            ),
        )
        .with_code("language.conflict"));
    }
    entries.retain(|item| plugin_id(item) != package.id);
    entries.push(json!({"code":language.code, "label":package.name, "nativeLabel":language.native_label,
        "source":"plugin", "pluginId":package.id, "version":package.version, "description":package.description,
        "bundled":bundled, "enabled":true, "messages":language.messages}));
    settings.set("languageOptions", json!(entries))
}

pub fn set_enabled(settings: &mut Settings, id: &str, enabled: bool) -> Result<()> {
    let mut entries = options(settings).to_vec();
    let entry = entries
        .iter_mut()
        .find(|p| is_plugin(p) && plugin_id(p) == id)
        .ok_or_else(not_found)?;
    entry["enabled"] = enabled.into();
    settings.set("languageOptions", json!(entries))
}

pub fn uninstall(settings: &mut Settings, id: &str) -> Result<()> {
    let mut entries = options(settings).to_vec();
    let index = entries
        .iter()
        .position(|p| is_plugin(p) && plugin_id(p) == id)
        .ok_or_else(not_found)?;
    entries.remove(index);
    settings.set("languageOptions", json!(entries))
}

fn not_found() -> AppError {
    AppError::new(AppErrorKind::NotFound, "Language plugin is not installed")
}

pub fn validate_message(source: &str, target: &str) -> Result<()> {
    if source.len() > 16 * 1024
        || target.len() > 16 * 1024
        || source.contains('\0')
        || target.contains('\0')
        || target.trim().is_empty()
    {
        return Err(invalid("Invalid or empty translation message"));
    }
    if arguments(source)? != arguments(target)? {
        return Err(invalid("Translation must preserve all format placeholders"));
    }
    Ok(())
}

fn arguments(message: &str) -> Result<BTreeMap<String, usize>> {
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
                    return Err(invalid("Nested translation placeholder"));
                }
                token.push(c);
            }
            if !closed {
                return Err(invalid("Unclosed translation placeholder"));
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
            return Err(invalid("Unmatched translation brace"));
        }
    }
    Ok(result)
}
