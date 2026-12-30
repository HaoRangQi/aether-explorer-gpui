//! 皮肤只表达结构、外观与语义动作；状态、命令实现和权限由宿主提供。
use super::{Result, invalid};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Ui {
    pub wide: TreeLayout,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compact: Option<Compact>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Compact {
    pub below: u16,
    pub layout: TreeLayout,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TreeLayout {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<Group>,
    pub body: Node,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Node {
    Row(Group),
    Column(Group),
    Repeat(crate::collections::Repeat),
    Slot {
        name: Widget,
    },
    Button {
        action: Action,
        #[serde(default)]
        style: ButtonStyle,
        #[serde(default)]
        square: bool,
    },
    Label {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bind: Option<Binding>,
        #[serde(default = "label_size")]
        size: u8,
    },
    Divider {},
    Spacer {},
}
fn label_size() -> u8 {
    13
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub children: Vec<Node>,
    #[serde(default)]
    pub gap: u8,
    #[serde(default)]
    pub padding: u8,
    #[serde(default)]
    pub radius: u8,
    #[serde(default)]
    pub tone: Tone,
    #[serde(default)]
    pub when: Condition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Widget {
    Files,
    Tabs,
    VerticalTabs,
    Sidebar,
    Preview,
    Status,
    Address,
    Search,
    Views,
    Sort,
    Tasks,
    More,
    Plugins,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Back,
    Forward,
    NewTab,
    QuickJump,
    Sidebar,
    Preview,
    DualPane,
    List,
    Grid,
    Columns,
    Refresh,
    NewFolder,
    Rename,
    Info,
    SelectAll,
    DeselectAll,
    HiddenFiles,
    AddToTray,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Binding {
    Folder,
    Items,
    Selected,
    TabCount,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Tone {
    #[default]
    Clear,
    Panel,
    Block,
    Navigation,
    Inspector,
    Selected,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Condition {
    #[default]
    Always,
    Selection,
    NoSelection,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ButtonStyle {
    #[default]
    Icon,
    Accent,
    Text,
    Tonal,
    Outlined,
    Filled,
}

impl Ui {
    pub fn at_width(&self, width: f32) -> &TreeLayout {
        self.compact
            .as_ref()
            .filter(|c| width < f32::from(c.below))
            .map_or(&self.wide, |c| &c.layout)
    }
    pub(super) fn validate(&self) -> Result<()> {
        self.wide.validate().map_err(|e| format!("ui.wide: {e}"))?;
        if let Some(compact) = &self.compact {
            if !(720..=2400).contains(&compact.below) {
                return Err(invalid("ui.compact.below must be 720–2400 dp"));
            }
            compact
                .layout
                .validate()
                .map_err(|e| format!("ui.compact: {e}"))?;
        }
        Ok(())
    }
}

impl TreeLayout {
    pub fn vertical_tabs(&self) -> bool {
        fn vertical(node: &Node) -> bool {
            match node {
                Node::Row(g) | Node::Column(g) => g.children.iter().any(vertical),
                Node::Slot {
                    name: Widget::VerticalTabs,
                } => true,
                _ => false,
            }
        }
        vertical(&self.body)
    }

    fn validate(&self) -> Result<()> {
        let mut check = Check::default();
        if let Some(header) = &self.header {
            check.group(header, 1, true, true, false)?;
        }
        check.visit(&self.body, 1, false, false, false)?;
        for name in [Widget::Files, Widget::Address, Widget::Search] {
            if !check.slots.contains(&name) {
                return Err(format!("Missing required slot {name:?}"));
            }
        }
        if check.slots.contains(&Widget::Tabs) == check.slots.contains(&Widget::VerticalTabs) {
            return Err(invalid("Expected exactly one of tabs or verticalTabs"));
        }
        if !check.sources.is_empty() && check.slots.contains(&Widget::Sidebar) {
            return Err(invalid(
                "Navigation repeats cannot share identities with a sidebar slot",
            ));
        }
        for (action, slot) in [
            (Action::Sidebar, Widget::Sidebar),
            (Action::Preview, Widget::Preview),
        ] {
            if check.actions.contains(&action) && !check.slots.contains(&slot) {
                return Err(format!("Button {action:?} requires slot {slot:?}"));
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Check {
    count: usize,
    slots: HashSet<Widget>,
    actions: HashSet<Action>,
    sources: HashSet<crate::collections::Source>,
}
impl Check {
    fn group(
        &mut self,
        group: &Group,
        depth: usize,
        row: bool,
        header: bool,
        conditional: bool,
    ) -> Result<()> {
        if !(1..=16).contains(&group.children.len())
            || group.gap > 24
            || group.padding > 24
            || group.radius > 32
        {
            return Err(invalid(
                "Groups require 1–16 children, gap/padding ≤ 24 and radius ≤ 32",
            ));
        }
        for (i, node) in group.children.iter().enumerate() {
            self.visit(
                node,
                depth + 1,
                row,
                header,
                conditional || group.when != Condition::Always,
            )
            .map_err(|e| format!("children[{i}]: {e}"))?;
        }
        Ok(())
    }
    fn visit(
        &mut self,
        node: &Node,
        depth: usize,
        row: bool,
        header: bool,
        conditional: bool,
    ) -> Result<()> {
        self.count += 1;
        if depth > 8 || self.count > 64 {
            return Err(invalid("UI exceeds 8 levels or 64 nodes"));
        }
        match node {
            Node::Row(g) => self.group(g, depth, true, header, conditional)?,
            Node::Column(_) if header => {
                return Err(invalid("Header accepts horizontal groups only"));
            }
            Node::Column(g) => self.group(g, depth, false, header, conditional)?,
            Node::Repeat(repeat) => {
                if conditional {
                    return Err(invalid("Navigation repeats cannot depend on selection"));
                }
                if repeat.axis == crate::collections::Axis::Column && (header || !row) {
                    return Err(invalid("Column repeats require a row parent in the body"));
                }
                if !self.sources.insert(repeat.source) {
                    return Err(invalid("Duplicate repeat source"));
                }
                self.count += repeat.validate()?;
                if self.count > 64 {
                    return Err(invalid("UI exceeds 64 nodes including item templates"));
                }
            }
            Node::Slot { name } => {
                use Widget::*;
                if !self.slots.insert(*name) {
                    return Err(format!("Duplicate slot {name:?}"));
                }
                if conditional
                    && matches!(
                        name,
                        Files | Tabs | VerticalTabs | Address | Search | Sidebar | Preview
                    )
                {
                    return Err(format!("Slot {name:?} cannot depend on selection"));
                }
                if header && matches!(name, Files | VerticalTabs | Status | Sidebar | Preview) {
                    return Err(format!("Slot {name:?} belongs in the body"));
                }
                if !row && matches!(name, VerticalTabs | Sidebar | Preview) {
                    return Err(format!("Slot {name:?} requires a row parent"));
                }
                if row && matches!(name, Status) {
                    return Err(invalid("Status requires a column parent"));
                }
            }
            Node::Button { action, .. } => {
                if !self.actions.insert(*action) {
                    return Err(format!("Duplicate button {action:?}"));
                }
            }
            Node::Label { text, bind, size } => {
                if text.is_some() == bind.is_some()
                    || !(11..=28).contains(size)
                    || text.as_ref().is_some_and(|t| {
                        t.trim().is_empty()
                            || t.chars().count() > 64
                            || t.chars().any(char::is_control)
                    })
                {
                    return Err(invalid(
                        "Label requires text (1–64 characters) or bind and size 11–28",
                    ));
                }
            }
            Node::Divider {} | Node::Spacer {} => {}
        }
        Ok(())
    }
}
