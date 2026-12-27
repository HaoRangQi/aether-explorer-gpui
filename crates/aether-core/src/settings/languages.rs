//! 语言选项验证同时兼容旧导入包与声明式语言插件。
use super::*;

pub(super) fn validate(settings: &Settings) -> Result<()> {
    let mut seen = std::collections::HashSet::new();
    for language in objects(&settings.values, "languageOptions", 64)? {
        unique(language, "code", &mut seen)?;
        text(language, "label", 120, true)?;
        text(language, "nativeLabel", 120, true)?;
        boolean(language, "enabled", true)?;
        if !matches!(
            text(language, "source", 20, true)?,
            "built-in" | "imported" | "available" | "plugin"
        ) {
            return Err(invalid("Invalid language source"));
        }
        if language.get("source").and_then(Value::as_str) == Some("plugin") {
            crate::plugins::validate_id(text(language, "pluginId", 128, true)?)?;
            crate::language_plugins::validate_code(text(language, "code", 32, true)?)?;
            crate::language_plugins::validate_version(text(language, "version", 32, true)?)?;
            boolean(language, "bundled", true)?;
            if language
                .get("messages")
                .and_then(Value::as_object)
                .is_none_or(|m| m.is_empty())
            {
                return Err(invalid("Language plugin requires translation messages"));
            }
        }
        if language.get("source").and_then(Value::as_str) != Some("plugin")
            && !language
                .get("completeness")
                .and_then(Value::as_u64)
                .is_some_and(|n| n <= 100)
        {
            return Err(invalid("Language completeness must be 0..100"));
        }
        if let Some(messages) = language.get("messages") {
            let messages = messages
                .as_object()
                .ok_or_else(|| invalid("Language messages must be an object"))?;
            if messages.len() > 10000 {
                return Err(invalid("Language pack exceeds 10000 messages"));
            }
            let mut bytes = 0;
            for (key, value) in messages {
                let value = value
                    .as_str()
                    .ok_or_else(|| invalid("Language messages must be text"))?;
                if key.len() > 16384
                    || value.len() > 16384
                    || key.contains('\0')
                    || value.contains('\0')
                {
                    return Err(invalid(
                        "Invalid language message or message exceeds 16 KiB",
                    ));
                }
                bytes += key.len() + value.len();
                if language.get("source").and_then(Value::as_str) == Some("plugin") {
                    crate::language_plugins::validate_message(key, value)?;
                }
            }
            if bytes > 2 * 1024 * 1024 {
                return Err(invalid("Language pack exceeds 2 MiB"));
            }
        }
    }
    Ok(())
}
