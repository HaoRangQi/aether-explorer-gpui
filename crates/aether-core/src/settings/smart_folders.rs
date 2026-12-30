//! 智能文件夹保留明确的搜索范围，不保存命中结果；每次打开后由用户发起重新扫描。
use super::{Settings, invalid};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const LIMIT: usize = 16;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmartFolder {
    pub query: String,
    pub roots: Vec<PathBuf>,
    pub hidden: bool,
}
impl SmartFolder {
    pub fn valid(&self) -> bool {
        !self.query.is_empty()
            && self.query.len() <= 512
            && self.query.trim() == self.query
            && !self.query.chars().any(char::is_control)
            && (1..=4).contains(&self.roots.len())
            && self.roots.iter().enumerate().all(|(i, path)| {
                path.is_absolute()
                    && !self.roots[..i].contains(path)
                    && path
                        .to_str()
                        .is_some_and(|s| s.len() <= 32768 && !s.contains('\0'))
            })
    }
}
pub(super) fn parse(value: &serde_json::Value) -> Result<Vec<SmartFolder>> {
    let saved: Vec<SmartFolder> =
        serde_json::from_value(value.clone()).map_err(|_| invalid("Invalid smart folder"))?;
    if saved.len() > LIMIT
        || saved
            .iter()
            .enumerate()
            .any(|(i, s)| !s.valid() || saved[..i].contains(s))
    {
        return Err(invalid("Invalid smart folder scope or query"));
    }
    Ok(saved)
}
pub fn saved(settings: &Settings) -> Vec<SmartFolder> {
    settings
        .values
        .get("smartFolders")
        .and_then(|v| parse(v).ok())
        .unwrap_or_default()
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn smart_folders_validate_and_never_store_results() {
        let mut settings = Settings::default();
        let key = "smartFolders";
        let path = std::env::temp_dir();
        let row = json!({"query":"图片 > 100 KB", "roots":[path],"hidden":false});
        settings.set(key, json!([row])).unwrap();
        for (k, v) in [
            ("query", json!("")),
            ("query", json!("a\nb")),
            ("roots", json!([])),
            ("roots", json!([path, path])),
            ("roots", json!(["relative"])),
            ("hits", json!([])),
        ] {
            let mut bad = row.clone();
            bad[k] = v;
            assert!(settings.set(key, json!([bad])).is_err());
        }
        assert!(settings.set(key, json!([row, row])).is_err());
        assert_eq!(json!(saved(&settings)), json!([row]));
    }
}
