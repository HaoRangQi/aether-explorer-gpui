//! 收藏只含经验证的条件与动作，读取设置不会执行规则。
use super::{Settings, invalid};
use crate::{Result, plans::recipes::Recipe};
pub const LIMIT: usize = 16;

pub(super) fn parse(value: &serde_json::Value) -> Result<Vec<Recipe>> {
    let rows: Vec<Recipe> =
        serde_json::from_value(value.clone()).map_err(|_| invalid("Invalid recipe"))?;
    if rows.len() > LIMIT || rows.iter().enumerate().any(|(i, r)| rows[..i].contains(r)) {
        return Err(invalid("Expected at most 16 distinct recipes"));
    }
    for rule in &rows {
        rule.validate()?;
    }
    Ok(rows)
}

pub fn saved(settings: &Settings) -> Vec<Recipe> {
    settings
        .values
        .get("fileRecipes")
        .and_then(|v| parse(v).ok())
        .unwrap_or_default()
}
