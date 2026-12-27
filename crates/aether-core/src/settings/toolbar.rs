//! 常用工具栏的展示偏好；不控制对应功能的权限和启停。
use super::{Settings, invalid};
use crate::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolbarItem {
    QuickJump,
    AiAssistant,
    FileTrays,
    Share,
    Tasks,
    Plugins,
    Terminal,
    Tags,
    Sort,
    Preview,
    HiddenFiles,
    NewTab,
    Refresh,
    More,
}

impl ToolbarItem {
    pub const ALL: [Self; 14] = [
        Self::QuickJump,
        Self::AiAssistant,
        Self::FileTrays,
        Self::Share,
        Self::Tasks,
        Self::Plugins,
        Self::Terminal,
        Self::Tags,
        Self::Sort,
        Self::Preview,
        Self::HiddenFiles,
        Self::NewTab,
        Self::Refresh,
        Self::More,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::QuickJump => "quick-jump",
            Self::AiAssistant => "ai-assistant",
            Self::FileTrays => "file-trays",
            Self::Share => "share",
            Self::Tasks => "tasks",
            Self::Plugins => "plugins",
            Self::Terminal => "terminal",
            Self::Tags => "tags",
            Self::Sort => "sort",
            Self::Preview => "preview",
            Self::HiddenFiles => "hidden-files",
            Self::NewTab => "new-tab",
            Self::Refresh => "refresh",
            Self::More => "more",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolbarLayout {
    pub order: Vec<ToolbarItem>,
    pub hidden: Vec<ToolbarItem>,
}

impl ToolbarLayout {
    /// 只用于新安装和用户主动重置。已有空布局仍代表显示全部。
    pub fn essentials() -> Self {
        use ToolbarItem::*;
        Self {
            order: Vec::new(),
            hidden: vec![Share, Terminal, Tags, HiddenFiles, Refresh],
        }
    }

    pub fn from_settings(settings: &Settings) -> Self {
        settings
            .values
            .get("toolbarLayout")
            .and_then(|value| Self::from_value(value).ok())
            .unwrap_or_default()
    }

    pub fn from_value(value: &Value) -> Result<Self> {
        if !value.is_object() {
            return Err(invalid("toolbarLayout must be an object"));
        }
        let layout: Self = serde_json::from_value(value.clone())
            .map_err(|error| invalid(format!("Invalid toolbarLayout: {error}")))?;
        for items in [&layout.order, &layout.hidden] {
            let unique: HashSet<_> = items.iter().collect();
            if unique.len() != items.len() {
                return Err(invalid("toolbarLayout must not contain duplicate items"));
            }
        }
        Ok(layout)
    }

    pub fn ordered(&self) -> Vec<ToolbarItem> {
        let mut items = self.order.clone();
        items.extend(
            ToolbarItem::ALL
                .into_iter()
                .filter(|item| !self.order.contains(item)),
        );
        items
    }

    pub fn visible(&self) -> Vec<ToolbarItem> {
        self.ordered()
            .into_iter()
            .filter(|item| *item == ToolbarItem::More || !self.hidden.contains(item))
            .collect()
    }

    pub fn overflow(&self) -> Vec<ToolbarItem> {
        self.ordered()
            .into_iter()
            .filter(|item| *item != ToolbarItem::More && self.hidden.contains(item))
            .collect()
    }
}
