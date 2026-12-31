//! 单个真实数据项的受限展示树；集合、身份、事件和虚拟化仍由宿主提供。
use crate::{Result, invalid, ui::Tone};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Templates {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab: Option<Node>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_name: Option<Node>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid: Option<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Node {
    Row(Group),
    Column(Group),
    Field {
        bind: Field,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        size: Option<u8>,
        #[serde(default)]
        when: Condition,
    },
    Label {
        text: String,
        #[serde(default = "label_size")]
        size: u8,
    },
    Spacer {},
}
fn label_size() -> u8 {
    11
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<crate::canvas::Style>,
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
    #[serde(default)]
    pub grow: bool,
    #[serde(default)]
    pub align: Align,
    #[serde(default)]
    pub justify: Justify,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Field {
    Title,
    Icon,
    Close,
    Group,
    Name,
    Size,
    Kind,
    Modified,
    Created,
    Detail,
    Tags,
    Path,
    Status,
    Progress,
    Columns,
    Checkbox,
    Sort,
    Value,
    Copy,
    Hero,
    Metadata,
    Actions,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Condition {
    #[default]
    Always,
    Selected,
    Unselected,
    Focused,
    Directory,
    File,
    Media,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Align {
    #[default]
    Auto,
    Start,
    Center,
    End,
    Stretch,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    Between,
}

impl Templates {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.tab.is_none() && self.list_name.is_none() && self.grid.is_none() {
            return Err(invalid("templates requires at least one item template"));
        }
        for (name, root, tab) in [
            ("tab", &self.tab, true),
            ("listName", &self.list_name, false),
            ("grid", &self.grid, false),
        ] {
            if let Some(root) = root {
                root.validate(if tab { Scope::Tab } else { Scope::File })
                    .map_err(|e| format!("templates.{name}: {e}"))?;
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    Tab,
    File,
    Navigation,
    History,
    Task,
    Frame,
    Heading,
    Cell,
    Detail,
    State,
    Preview,
}
impl Node {
    pub(crate) fn validate(&self, scope: Scope) -> Result<usize> {
        let mut check = Check {
            scope,
            count: 0,
            fields: HashSet::new(),
        };
        check.visit(self, 1, false)?;
        let primary = match scope {
            Scope::File => Field::Name,
            Scope::Frame => Field::Columns,
            Scope::Cell | Scope::Detail => Field::Value,
            Scope::Preview => Field::Hero,
            _ => Field::Title,
        };
        if !check.fields.contains(&primary) {
            return Err(format!("Item template requires {primary:?}"));
        }
        Ok(check.count)
    }
}
struct Check {
    scope: Scope,
    count: usize,
    fields: HashSet<Field>,
}
impl Check {
    fn condition(&self, when: Condition) -> Result<()> {
        if self.scope != Scope::File
            && matches!(
                when,
                Condition::Directory | Condition::File | Condition::Media
            )
        {
            return Err(invalid(
                "File condition is only available in a file template",
            ));
        }
        if self.scope == Scope::Navigation && when == Condition::Focused {
            return Err(invalid("Navigation templates do not expose focused state"));
        }
        Ok(())
    }
    fn visit(&mut self, node: &Node, depth: usize, conditional: bool) -> Result<()> {
        self.count += 1;
        if depth > 6 || self.count > 32 {
            return Err(invalid("Item template exceeds 6 levels or 32 nodes"));
        }
        match node {
            Node::Row(g) | Node::Column(g) => {
                if let Some(style) = &g.style {
                    style.validate()?;
                    if style.material.is_some() {
                        return Err(invalid(
                            "Declare material on the containing element, not repeated items",
                        ));
                    }
                    if matches!(
                        style.overflow,
                        Some(crate::canvas::Overflow::ScrollX | crate::canvas::Overflow::ScrollY)
                    ) {
                        return Err(invalid(
                            "Item templates cannot own scrolling; use a canvas element",
                        ));
                    }
                }
                if g.children.is_empty()
                    || g.children.len() > 8
                    || g.gap > 16
                    || g.padding > 16
                    || g.radius > 32
                {
                    return Err(invalid(
                        "Item groups require 1–8 children, gap/padding ≤ 16 and radius ≤ 32",
                    ));
                }
                self.condition(g.when)?;
                for child in &g.children {
                    self.visit(child, depth + 1, conditional || g.when != Condition::Always)?;
                }
            }
            Node::Field { bind, size, when } => {
                self.condition(*when)?;
                let allowed = match self.scope {
                    Scope::Tab => matches!(
                        bind,
                        Field::Title | Field::Icon | Field::Close | Field::Group
                    ),
                    Scope::File => matches!(
                        bind,
                        Field::Name
                            | Field::Icon
                            | Field::Size
                            | Field::Kind
                            | Field::Modified
                            | Field::Created
                            | Field::Detail
                            | Field::Tags
                    ),
                    Scope::Navigation => matches!(bind, Field::Title | Field::Icon),
                    Scope::History => matches!(bind, Field::Title | Field::Icon | Field::Path),
                    Scope::Task => matches!(
                        bind,
                        Field::Title | Field::Icon | Field::Path | Field::Status | Field::Progress
                    ),
                    Scope::Frame => matches!(bind, Field::Columns | Field::Checkbox),
                    Scope::Heading => matches!(bind, Field::Title | Field::Sort),
                    Scope::Cell => matches!(bind, Field::Value),
                    Scope::Detail => matches!(bind, Field::Title | Field::Value | Field::Copy),
                    Scope::State => matches!(bind, Field::Title | Field::Icon | Field::Detail),
                    Scope::Preview => matches!(
                        bind,
                        Field::Hero | Field::Metadata | Field::Actions | Field::Name | Field::Kind
                    ),
                };
                if !allowed {
                    return Err(format!("Field {bind:?} is unavailable in this template"));
                }
                if !self.fields.insert(*bind) {
                    return Err(format!("Duplicate item field {bind:?}"));
                }
                if matches!(bind, Field::Title | Field::Name)
                    && (conditional || *when != Condition::Always)
                {
                    return Err(invalid("Item title/name must be unconditional"));
                }
                if size.is_some_and(|v| !(10..=48).contains(&v)) {
                    return Err(invalid("Item field size must be 10–48 dp"));
                }
                if self.scope == Scope::Navigation
                    && size.is_some_and(|v| v > if *bind == Field::Icon { 24 } else { 20 })
                {
                    return Err(invalid(
                        "Navigation title/icon size must not exceed 20/24 dp",
                    ));
                }
            }
            Node::Label { text, size } => {
                if text.is_empty()
                    || text.chars().count() > 80
                    || text.chars().any(char::is_control)
                    || !(10..=20).contains(size)
                {
                    return Err(invalid(
                        "Item labels require 1–80 printable characters and size 10–20",
                    ));
                }
            }
            Node::Spacer {} => {}
        }
        Ok(())
    }
}
