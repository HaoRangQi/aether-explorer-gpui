//! 声明式插件共用的基础字段约束，不依赖宿主的设置和文件模型。
#[derive(Debug, thiserror::Error)]
#[error("{detail}")]
pub struct DeclarationError {
    pub detail: String,
}
pub type Result<T> = std::result::Result<T, DeclarationError>;

pub fn invalid(detail: impl Into<String>) -> DeclarationError {
    DeclarationError {
        detail: detail.into(),
    }
}

impl From<serde_json::Error> for DeclarationError {
    fn from(error: serde_json::Error) -> Self {
        invalid(format!("Invalid data: {error}"))
    }
}

pub fn validate_id(id: &str) -> Result<()> {
    if id.is_empty()
        || id.len() > 100
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".-_".contains(&c))
    {
        return Err(invalid(
            "Plugin/item ID must contain 1–100 ASCII letters, digits, dots, hyphens or underscores",
        ));
    }
    Ok(())
}

pub fn validate_text(text: &str, max: usize, field: &str) -> Result<()> {
    if text.trim().is_empty() || text.len() > max || text.chars().any(char::is_control) {
        return Err(invalid(format!(
            "Invalid {field}: expected nonempty text up to {max} bytes without control characters"
        )));
    }
    Ok(())
}
