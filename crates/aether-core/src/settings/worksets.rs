//! 只保存用户明确命名的本地目录快照，首项为最近一次保存的工作集。
use super::{Settings, invalid};
use crate::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

pub const LIMIT: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Workset {
    pub name: String,
    pub paths: [PathBuf; 3],
    pub active: usize,
    pub main_percent: u8,
}

impl Workset {
    pub fn valid_name(name: &str) -> bool {
        !name.is_empty()
            && name == name.trim()
            && name.chars().count() <= 60
            && !name.chars().any(char::is_control)
    }
}

pub fn saved(settings: &Settings) -> Vec<Workset> {
    settings
        .values
        .get("savedWorksets")
        .and_then(|v| parse(v).ok())
        .unwrap_or_default()
}

pub(super) fn parse(value: &Value) -> Result<Vec<Workset>> {
    let rows: Vec<Workset> = serde_json::from_value(value.clone())
        .map_err(|_| invalid("Invalid savedWorksets format"))?;
    if rows.len() > LIMIT {
        return Err(invalid("Too many saved worksets"));
    }
    for (i, row) in rows.iter().enumerate() {
        if !Workset::valid_name(&row.name)
            || rows[..i].iter().any(|other| other.name == row.name)
            || row.active >= 3
            || !(40..=70).contains(&row.main_percent)
            || row.paths.iter().any(|path| {
                !path.is_absolute()
                    || path
                        .to_str()
                        .is_none_or(|s| s.contains('\0') || s.len() > 32768)
            })
        {
            return Err(invalid("Invalid workset name, location or layout"));
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn settings_validate_before_replacing_worksets() {
        let mut settings = Settings::default();
        assert!(saved(&settings).is_empty());
        let path = std::env::temp_dir();
        let record = json!({"name":"竹序","paths":[path,path,path],"active":2,"mainPercent":55});
        let key = "savedWorksets";
        settings.set(key, json!([record])).unwrap();
        for (field, value) in [
            ("name", json!(" ")),
            ("name", json!("a\nb")),
            ("name", json!("x".repeat(61))),
            ("paths", json!([path, path])),
            ("paths", json!([path, "relative", path])),
            ("paths", json!([path, "sftp://host/path", path])),
            ("active", json!(3)),
            ("mainPercent", json!(39)),
            ("mainPercent", json!(71)),
            ("search", json!("text")),
        ] {
            let mut bad = record.clone();
            bad[field] = value;
            assert!(settings.set(key, json!([bad])).is_err(), "{field}");
        }
        assert!(settings.set(key, json!([record, record])).is_err());
        let many = (0..=LIMIT)
            .map(|i| {
                let mut item = record.clone();
                item["name"] = json!(i.to_string());
                item
            })
            .collect();
        assert!(settings.set(key, Value::Array(many)).is_err());
        assert_eq!(saved(&settings)[0].name, "竹序");
        assert_eq!(settings.values[key], json!([record]));
        settings.set(key, json!([])).unwrap();
        assert!(saved(&settings).is_empty());
    }
}
