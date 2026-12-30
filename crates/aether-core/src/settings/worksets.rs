//! 只保存用户明确命名的本地目录快照，首项为最近一次保存的工作集。
use super::{Settings, invalid};
use crate::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
mod layout;
pub use layout::{Bands, Dividers, PaneLayout, Run};

pub const LIMIT: usize = 16;
pub const TAB_LIMIT: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Workset {
    pub name: String,
    pub layout: PaneLayout,
    pub dividers: Dividers,
    pub panes: Vec<SavedPane>,
    pub active: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedPane {
    pub tabs: Vec<Folder>,
    pub active: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folder {
    pub path: PathBuf,
    pub view: View,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum View {
    List,
    Grid,
    Columns,
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Stored {
    Workspace(Workset),
    Bamboo {
        name: String,
        paths: [PathBuf; 3],
        active: usize,
        #[serde(rename = "mainPercent")]
        main_percent: u8,
    },
}

impl Stored {
    fn decode(self) -> Result<Workset> {
        match self {
            Self::Workspace(row) => Ok(row),
            Self::Bamboo {
                name,
                paths,
                active,
                main_percent: percent @ 40..=70,
            } => Ok(Workset {
                name,
                active,
                layout: PaneLayout::LeftMain,
                dividers: Dividers([u16::from(percent) * 100, 5000, 0]),
                panes: paths
                    .into_iter()
                    .map(|path| SavedPane {
                        tabs: vec![Folder {
                            path,
                            view: View::List,
                        }],
                        active: 0,
                    })
                    .collect(),
            }),
            _ => Err(invalid("Invalid legacy workset width")),
        }
    }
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
    let rows = serde_json::from_value::<Vec<Stored>>(value.clone())
        .map_err(|_| invalid("Invalid savedWorksets format"))?
        .into_iter()
        .map(Stored::decode)
        .collect::<Result<Vec<_>>>()?;
    if rows.len() > LIMIT {
        return Err(invalid("Too many saved worksets"));
    }
    for (i, row) in rows.iter().enumerate() {
        if !Workset::valid_name(&row.name)
            || rows[..i].iter().any(|other| other.name == row.name)
            || row.active >= row.panes.len()
            || row.layout.count() != row.panes.len()
            || !row.layout.accepts(row.dividers)
            || row.panes.iter().any(|pane| {
                pane.active >= pane.tabs.len()
                    || pane.tabs.len() > TAB_LIMIT
                    || pane.tabs.iter().any(|folder| {
                        !folder.path.is_absolute()
                            || folder
                                .path
                                .to_str()
                                .is_none_or(|s| s.contains('\0') || s.len() > 32768)
                    })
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
    fn workspaces_round_trip_all_arrangements_and_reject_missing_tabs() {
        let path = std::env::temp_dir();
        let pane =
            json!({"tabs":[{"path":path,"view":"grid"},{"path":path,"view":"columns"}],"active":1});
        for layout in PaneLayout::ALL {
            let mut row = json!({"name":"A", "layout":layout, "dividers":layout.equal(),"active":layout.count()-1,"panes":vec![&pane;layout.count()]});
            let rows = parse(&json!([row])).unwrap();
            assert_eq!(json!(rows), json!([row]));
            row["panes"][0]["active"] = json!(2);
            assert!(parse(&json!([row])).is_err());
            row["panes"][0]["active"] = json!(0);
            row["panes"][0]["tabs"][1]["path"] = json!("relative");
            assert!(parse(&json!([row])).is_err());
        }
    }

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
        assert_eq!(saved(&settings)[0].dividers, Dividers([5500, 5000, 0]));
        assert_eq!(saved(&settings)[0].panes[2].tabs[0].path, path);
        assert_eq!(settings.values[key], json!([record]));
        settings.set(key, json!([])).unwrap();
        assert!(saved(&settings).is_empty());
    }
}
