//! 侧栏布局公开数据合同；文件访问与导航由宿主执行。
use super::{invalid, validate_id, validate_text};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
};

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum Section {
    #[default]
    Favorites,
    Types,
    Locations,
    Tags,
    Devices,
    Remote,
}

impl Section {
    pub const ALL: [Self; 6] = [
        Self::Favorites,
        Self::Types,
        Self::Locations,
        Self::Tags,
        Self::Devices,
        Self::Remote,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Favorites => "favorites",
            Self::Types => "types",
            Self::Locations => "locations",
            Self::Tags => "tags",
            Self::Devices => "devices",
            Self::Remote => "remote",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct SidebarLayout {
    pub section_order: Vec<Section>,
    pub hidden_sections: Vec<Section>,
    pub item_order: BTreeMap<Section, Vec<String>>,
    pub hidden_items: Vec<String>,
    pub items: Vec<CustomItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustomItem {
    pub id: String,
    pub label: String,
    pub section: Section,
    pub target: DirectoryTarget,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DirectoryTarget {
    Directory { path: String },
    HomeRelative { path: String },
}

impl DirectoryTarget {
    pub fn resolve(&self, home: &Path) -> Option<PathBuf> {
        match self {
            Self::Directory { path } => crate::settings::preference_path(path),
            Self::HomeRelative { path } if valid_relative(path) => {
                Some(home.join(path.replace('\\', "/")))
            }
            _ => None,
        }
    }
}

fn valid_relative(path: &str) -> bool {
    path.is_empty()
        || (!path.contains(':')
            && !path.contains('\0')
            && path
                .split(['/', '\\'])
                .all(|part| !matches!(part, "" | "." | "..")))
}

impl CustomItem {
    pub fn key(&self) -> String {
        format!("custom:{}", self.id)
    }
}

/// 宿主目录的身份与一层父子关系；标签文本不参与身份判断。
pub struct ItemIdentity<'a> {
    pub id: &'a str,
    pub parent: Option<&'a str>,
}

impl SidebarLayout {
    pub fn validate(&self) -> Result<()> {
        if self.section_order.len() > 6
            || self.hidden_sections.len() > 6
            || self.section_order.iter().collect::<HashSet<_>>().len() != self.section_order.len()
            || self.hidden_sections.iter().collect::<HashSet<_>>().len()
                != self.hidden_sections.len()
        {
            return Err(invalid("Duplicate sidebar section"));
        }
        validate_keys(&self.hidden_items)?;
        for order in self.item_order.values() {
            validate_keys(order)?;
        }
        if self.items.len() > 64 {
            return Err(invalid("At most 64 custom sidebar items are supported"));
        }
        let mut ids = HashSet::new();
        for item in &self.items {
            validate_id(&item.id)?;
            validate_text(&item.label, 120, "sidebar item label")?;
            if !ids.insert(&item.id) {
                return Err(invalid("Duplicate custom sidebar item ID"));
            }
            let path = match &item.target {
                DirectoryTarget::Directory { path } | DirectoryTarget::HomeRelative { path } => {
                    path
                }
            };
            if path.len() > 8192 || item.target.resolve(Path::new("/")).is_none() {
                return Err(invalid(
                    "Invalid sidebar directory target; use an absolute local path, file URL or home-relative path without traversal",
                ));
            }
        }
        Ok(())
    }

    pub fn ordered_sections(&self) -> Vec<Section> {
        let mut sections = self.section_order.clone();
        sections.extend(
            Section::ALL
                .into_iter()
                .filter(|s| !self.section_order.contains(s)),
        );
        sections
    }

    pub fn ordered_items<'a>(
        &self,
        section: Section,
        items: &[ItemIdentity<'a>],
        include_hidden: bool,
    ) -> Vec<&'a str> {
        let order = self
            .item_order
            .get(&section)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let rank = |id: &str| order.iter().position(|key| key == id).unwrap_or(usize::MAX);
        let visible = |id: &str| include_hidden || !self.hidden_items.iter().any(|key| key == id);
        let mut roots = items
            .iter()
            .filter(|item| item.parent.is_none() && visible(item.id))
            .collect::<Vec<_>>();
        roots.sort_by_key(|item| rank(item.id));
        let mut result = Vec::new();
        for root in roots {
            result.push(root.id);
            let mut children = items
                .iter()
                .filter(|item| item.parent == Some(root.id) && visible(item.id))
                .collect::<Vec<_>>();
            children.sort_by_key(|item| rank(item.id));
            result.extend(children.into_iter().map(|item| item.id));
        }
        result
    }
}

fn validate_keys(keys: &[String]) -> Result<()> {
    if keys.len() > 256 || keys.iter().collect::<HashSet<_>>().len() != keys.len() {
        return Err(invalid(
            "Sidebar item keys must be unique, at most 256 per list",
        ));
    }
    for key in keys {
        validate_text(key, 1024, "sidebar item key")?;
    }
    Ok(())
}
