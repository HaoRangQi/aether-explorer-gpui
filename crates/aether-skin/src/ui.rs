//! 皮肤只表达结构、外观与语义动作；状态、命令实现和权限由宿主提供。
use super::{Result, invalid};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Ui {
    #[serde(default)]
    pub canvas: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub state: BTreeMap<String, bool>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub styles: BTreeMap<String, crate::canvas::Style>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub components: BTreeMap<String, Node>,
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
    Element(Box<crate::canvas::Element>),
    Graphic(crate::canvas::Graphic),
    Use {
        name: String,
    },
    Switch {
        when: Condition,
        yes: Box<Node>,
        no: Option<Box<Node>>,
    },
    Row(Group),
    Column(Group),
    Repeat(Box<crate::collections::Repeat>),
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
    Logo,
    WindowControls,
    TabMenu,
    Toolbar,
    SidebarNavigation,
    SidebarFooter,
    NavigationShortcuts,
    Artwork,
    Glass,
    SidebarSurface,
    ToolbarSurface,
    ActionsSurface,
    PanelSurface,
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
    Terminal,
    More,
    Plugins,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    TabLayout,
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
    Settings,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Binding {
    Folder,
    Items,
    Selected,
    TabCount,
    CurrentPath,
    SearchQuery,
    TaskCount,
    SelectedName,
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
    Files,
    NotFiles,
    SidebarVisible,
    PreviewVisible,
    VerticalTabs,
    HorizontalTabs,
    Loading,
    Searching,
    SidebarDrawer,
    Glass,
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
    /// 遍历声明本身，不展开 use，也不把重复项模板当作普通容器。
    pub fn visit_elements_mut(&mut self, mut visit: impl FnMut(&str, &mut crate::canvas::Element)) {
        fn walk(
            node: &mut Node,
            scope: &str,
            visit: &mut impl FnMut(&str, &mut crate::canvas::Element),
        ) {
            let children = match node {
                Node::Element(e) => {
                    visit(scope, e);
                    &mut e.children
                }
                Node::Row(g) | Node::Column(g) => &mut g.children,
                Node::Switch { yes, no, .. } => {
                    walk(yes, scope, visit);
                    if let Some(no) = no {
                        walk(no, scope, visit);
                    }
                    return;
                }
                _ => return,
            };
            for child in children {
                walk(child, scope, visit);
            }
        }
        for (scope, tree) in std::iter::once(("wide", &mut self.wide))
            .chain(self.compact.iter_mut().map(|c| ("compact", &mut c.layout)))
        {
            if let Some(header) = &mut tree.header {
                for child in &mut header.children {
                    walk(child, scope, &mut visit);
                }
            }
            walk(&mut tree.body, scope, &mut visit);
        }
        for (name, node) in &mut self.components {
            walk(node, &format!("@{name}"), &mut visit);
        }
    }

    pub fn has_action(&self, action: Action) -> bool {
        fn visit(ui: &Ui, node: &Node, action: Action) -> bool {
            match node {
                Node::Use { name } => ui.components.get(name).is_some_and(|n| visit(ui,n,action)),
                Node::Element(e) => e.children.iter().any(|n| visit(ui,n,action)) || [&e.on_click,&e.on_double_click,&e.on_escape].into_iter().flatten().any(|event| matches!(event,crate::canvas::Event::Command { action: a } if *a==action)),
                Node::Row(g) | Node::Column(g) => g.children.iter().any(|n| visit(ui,n,action)),
                Node::Switch { yes,no,.. } => visit(ui,yes,action) || no.as_ref().is_some_and(|n| visit(ui,n,action)),
                Node::Button { action:a,.. } => *a==action,
                _ => false,
            }
        }
        visit(self, &self.wide.body, action)
            || self
                .wide
                .header
                .as_ref()
                .is_some_and(|g| g.children.iter().any(|n| visit(self, n, action)))
    }
    pub fn at_width(&self, width: f32) -> &TreeLayout {
        self.compact
            .as_ref()
            .filter(|c| width < f32::from(c.below))
            .map_or(&self.wide, |c| &c.layout)
    }
    pub(super) fn validate(&self) -> Result<()> {
        if self.state.len() > 16
            || self.styles.len() > 32
            || self.components.len() > 32
            || self
                .state
                .keys()
                .chain(self.styles.keys())
                .chain(self.components.keys())
                .any(|k| !crate::canvas::key(k))
        {
            return Err(invalid(
                "Canvas definitions exceed limits or contain invalid names",
            ));
        }
        for style in self.styles.values() {
            style.validate()?;
        }
        for node in self.components.values() {
            Check::new(self).visit(node, 1, false, false, false)?;
        }
        self.wide
            .validate(self)
            .map_err(|e| format!("ui.wide: {e}"))?;
        if let Some(compact) = &self.compact {
            if !(720..=2400).contains(&compact.below) {
                return Err(invalid("ui.compact.below must be 720–2400 dp"));
            }
            compact
                .layout
                .validate(self)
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

    fn validate(&self, ui: &Ui) -> Result<()> {
        let mut check = Check::new(ui);
        if let Some(header) = &self.header {
            check.group(header, 1, true, true, false)?;
        }
        check.visit(&self.body, 1, false, false, false)?;
        for name in [Widget::Files, Widget::Address, Widget::Search]
            .into_iter()
            .filter(|_| !ui.canvas)
        {
            if !check.slots.contains(&name) {
                return Err(format!("Missing required slot {name:?}"));
            }
        }
        if !ui.canvas
            && check.slots.contains(&Widget::Tabs) == check.slots.contains(&Widget::VerticalTabs)
        {
            return Err(invalid("Expected exactly one of tabs or verticalTabs"));
        }
        if check.sources.iter().any(|s| s.navigation()) && check.slots.contains(&Widget::Sidebar) {
            return Err(invalid(
                "Navigation repeats cannot share identities with a sidebar slot",
            ));
        }
        use crate::collections::Source;
        if (check.sources.contains(&Source::Tabs)
            && (check.slots.contains(&Widget::Tabs) || check.slots.contains(&Widget::VerticalTabs)))
            || (check.sources.contains(&Source::Files) && check.slots.contains(&Widget::Files))
        {
            return Err(invalid("A host collection cannot be mounted twice"));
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

#[derive(Clone)]
struct Check<'a> {
    ui: &'a Ui,
    expanding: HashSet<String>,
    ids: HashSet<String>,
    count: usize,
    slots: HashSet<Widget>,
    actions: HashSet<Action>,
    sources: HashSet<crate::collections::Source>,
}
impl<'a> Check<'a> {
    fn new(ui: &'a Ui) -> Self {
        Self {
            ui,
            expanding: HashSet::new(),
            ids: HashSet::new(),
            count: 0,
            slots: HashSet::new(),
            actions: HashSet::new(),
            sources: HashSet::new(),
        }
    }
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
        if depth > if self.ui.canvas { 16 } else { 8 }
            || self.count > if self.ui.canvas { 256 } else { 64 }
        {
            return Err(invalid(if self.ui.canvas {
                "UI exceeds 16 levels or 256 expanded nodes"
            } else {
                "UI exceeds 8 levels or 64 nodes"
            }));
        }
        match node {
            Node::Use { name } => {
                if !self.expanding.insert(name.clone()) {
                    return Err(invalid("Cyclic canvas component"));
                }
                let target = self
                    .ui
                    .components
                    .get(name)
                    .ok_or_else(|| invalid("Unknown canvas component"))?;
                self.visit(target, depth + 1, row, header, conditional)?;
                self.expanding.remove(name);
            }
            Node::Switch { yes, no, .. } => {
                let start = self.count;
                let mut alternate = self.clone();
                self.visit(yes, depth + 1, row, header, conditional || !self.ui.canvas)?;
                if let Some(no) = no {
                    alternate.visit(no, depth + 1, row, header, conditional || !self.ui.canvas)?;
                }
                self.count += alternate.count - start;
                self.slots.extend(alternate.slots);
                self.sources.extend(alternate.sources);
                self.actions.extend(alternate.actions);
                self.ids.extend(alternate.ids);
                if self.count > if self.ui.canvas { 256 } else { 64 } {
                    return Err(invalid("Expanded UI exceeds node budget"));
                }
            }
            Node::Graphic(graphic) => graphic.validate()?,
            Node::Element(element) => {
                use crate::canvas::{Event, Layout};
                if element.children.len() > 32
                    || !(1..=12).contains(&element.columns)
                    || element
                        .class
                        .as_ref()
                        .is_some_and(|s| !self.ui.styles.contains_key(s))
                    || element
                        .when
                        .as_ref()
                        .is_some_and(|s| !self.ui.state.contains_key(s))
                    || element.label.as_ref().is_some_and(|s| {
                        s.is_empty() || s.len() > 160 || s.chars().any(char::is_control)
                    })
                {
                    return Err(invalid("Invalid canvas element or reference"));
                }
                if let Some(id) = &element.id
                    && (!crate::canvas::key(id) || !self.ids.insert(id.clone()))
                {
                    return Err(invalid("Duplicate or invalid canvas element id"));
                }
                if element.id.is_none()
                    && (element.drag_window
                        || element.transition
                        || element.resize.is_some()
                        || element.pressed != crate::canvas::Style::default()
                        || element.focused != crate::canvas::Style::default()
                        || element
                            .style
                            .overflow
                            .is_some_and(|o| o != crate::canvas::Overflow::Hidden)
                        || element
                            .class
                            .as_ref()
                            .and_then(|c| self.ui.styles.get(c))
                            .is_some_and(|s| {
                                s.overflow
                                    .is_some_and(|o| o != crate::canvas::Overflow::Hidden)
                            }))
                {
                    return Err(invalid("Stateful canvas elements require id"));
                }
                if let Some(resize) = element.resize {
                    let class = element.class.as_ref().and_then(|c| self.ui.styles.get(c));
                    let sized = |s: &crate::canvas::Style| match resize.axis {
                        crate::canvas::ResizeAxis::Horizontal => s.width.is_some(),
                        crate::canvas::ResizeAxis::Vertical => s.height.is_some(),
                    };
                    if resize.min < 24
                        || resize.max > 2400
                        || resize.min > resize.initial
                        || resize.initial > resize.max
                        || sized(&element.style)
                        || class.is_some_and(sized)
                        || [&element.hover, &element.pressed, &element.focused]
                            .into_iter()
                            .any(sized)
                    {
                        return Err(invalid(
                            "Resize requires 24 ≤ min ≤ initial ≤ max ≤ 2400 and owns its axis size",
                        ));
                    }
                }
                for event in [
                    &element.on_click,
                    &element.on_double_click,
                    &element.on_escape,
                ]
                .into_iter()
                .flatten()
                {
                    if element.id.is_none() {
                        return Err(invalid("Interactive canvas elements require id"));
                    }
                    match event {
                        Event::Toggle { state } | Event::Set { state, .. }
                            if !self.ui.state.contains_key(state) =>
                        {
                            return Err(invalid("Unknown local canvas state"));
                        }
                        _ => {}
                    }
                }
                let class = element.class.as_ref().and_then(|c| self.ui.styles.get(c));
                if element.material(class) != crate::canvas::Material::Solid
                    && (element.style.gradient.is_some()
                        || class.is_some_and(|s| s.gradient.is_some()))
                {
                    return Err(invalid("Canvas gradients require solid material"));
                }
                if [&element.hover, &element.pressed, &element.focused]
                    .iter()
                    .any(|s| s.material.is_some())
                {
                    return Err(invalid(
                        "Declare material on the element or its class, not interaction states",
                    ));
                }
                for style in [
                    &element.style,
                    &element.hover,
                    &element.pressed,
                    &element.focused,
                ] {
                    style.validate()?;
                }
                for child in &element.children {
                    self.visit(
                        child,
                        depth + 1,
                        element.layout == Layout::Row,
                        header,
                        conditional || element.when.is_some(),
                    )?;
                }
            }
            Node::Row(g) => self.group(g, depth, true, header, conditional)?,
            Node::Column(_) if header => {
                return Err(invalid("Header accepts horizontal groups only"));
            }
            Node::Column(g) => self.group(g, depth, false, header, conditional)?,
            Node::Repeat(repeat) => {
                if conditional && !self.ui.canvas {
                    return Err(invalid("Navigation repeats cannot depend on selection"));
                }
                if !self.ui.canvas
                    && repeat.axis == crate::collections::Axis::Column
                    && (header || !row)
                {
                    return Err(invalid("Column repeats require a row parent in the body"));
                }
                if !self.sources.insert(repeat.source) {
                    return Err(invalid("Duplicate repeat source"));
                }
                self.count += repeat.validate()?;
                if self.count > if self.ui.canvas { 256 } else { 64 } {
                    return Err(invalid(if self.ui.canvas {
                        "UI exceeds 256 nodes including item templates"
                    } else {
                        "UI exceeds 64 nodes including item templates"
                    }));
                }
            }
            Node::Slot { name } => {
                use Widget::*;
                if !self.slots.insert(*name) {
                    return Err(format!("Duplicate slot {name:?}"));
                }
                // 自绘表面和预制组件不能同时写入同一块折射区域。
                for (surface, owner) in [
                    (SidebarSurface, Sidebar),
                    (ToolbarSurface, Toolbar),
                    (ActionsSurface, Toolbar),
                    (PanelSurface, Glass),
                ] {
                    if (*name == surface && self.slots.contains(&owner))
                        || (*name == owner && self.slots.contains(&surface))
                    {
                        return Err(format!("Conflicting slots: {surface:?} and {owner:?}"));
                    }
                }
                if (*name == Terminal && self.slots.contains(&Toolbar))
                    || (*name == Toolbar && self.slots.contains(&Terminal))
                {
                    return Err(invalid("Terminal is already part of the toolbar slot"));
                }
                if !self.ui.canvas
                    && conditional
                    && matches!(
                        name,
                        Files | Tabs | VerticalTabs | Address | Search | Sidebar | Preview
                    )
                {
                    return Err(format!("Slot {name:?} cannot depend on selection"));
                }
                if !self.ui.canvas
                    && header
                    && matches!(name, Files | VerticalTabs | Status | Sidebar | Preview)
                {
                    return Err(format!("Slot {name:?} belongs in the body"));
                }
                if !self.ui.canvas && !row && matches!(name, VerticalTabs | Sidebar | Preview) {
                    return Err(format!("Slot {name:?} requires a row parent"));
                }
                if !self.ui.canvas && row && matches!(name, Status) {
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
