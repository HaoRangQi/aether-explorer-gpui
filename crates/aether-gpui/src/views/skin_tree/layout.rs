//! 窗口和缩略图共用同一棵树，只有叶子组件与单位比例不同。
use super::state::Facts;
use super::*;
use crate::theme::WorkbenchTokens;
use aether_core::skin_plugins::{
    canvas::Layout,
    ui::{Group, Tone, Ui},
};
use gpui_kit::base::ElementExt;

pub(super) struct Canvas<'a> {
    pub title_bottom: Option<std::rc::Rc<std::cell::Cell<Pixels>>>,
    pub scale: f32,
    pub facts: Facts,
    pub ui: Option<&'a Ui>,
    pub state: Option<&'a std::collections::BTreeMap<String, bool>>,
    pub base: WorkbenchTokens,
    pub nav: WorkbenchTokens,
    pub inspector: WorkbenchTokens,
}

// 每级最多 32 个子项、深度最多 16。按源下标而非可见次序编码，
// 同一组件重复 use、切换分支或折叠前面的兄弟节点时不会串用纹理。
#[derive(Clone, Copy)]
struct Path(u128);
impl Path {
    fn child(self, index: usize) -> Self {
        Self((self.0 << 6) | index as u128)
    }
}

#[derive(Default)]
struct Stretch {
    grip: bool,
    files: bool,
    horizontal: bool,
    side: bool,
}

impl Canvas<'_> {
    pub fn draw(
        &self,
        tree: &TreeLayout,
        mut leaf: impl FnMut(&Node, bool, Option<(Div, u128)>) -> Option<AnyElement>,
    ) -> (Option<AnyElement>, AnyElement) {
        let header = tree
            .header
            .as_ref()
            .and_then(|group| self.group(group, true, false, Path(1), &mut leaf))
            .map(|(element, _)| element);
        let (body, _) = self
            .node(&tree.body, false, Path(2), &mut leaf)
            .unwrap_or_else(|| (div().into_any_element(), Stretch::default()));
        (header, body)
    }

    fn node(
        &self,
        node: &Node,
        parent_row: bool,
        path: Path,
        leaf: &mut impl FnMut(&Node, bool, Option<(Div, u128)>) -> Option<AnyElement>,
    ) -> Option<(AnyElement, Stretch)> {
        let mut stretch = Stretch::default();
        let element = match node {
            Node::Use { name } => {
                return self.node(self.ui?.components.get(name)?, parent_row, path, leaf);
            }
            Node::Switch { when, yes, no } => {
                return self.node(
                    if self.facts.visible(*when) {
                        yes
                    } else {
                        no.as_ref()?
                    },
                    parent_row,
                    path.child(usize::from(self.facts.visible(*when))),
                    leaf,
                );
            }
            Node::Element(element) => {
                if element
                    .when
                    .as_ref()
                    .is_some_and(|k| !self.state.and_then(|s| s.get(k)).copied().unwrap_or(false))
                {
                    return None;
                }
                let row = element.layout == Layout::Row;
                stretch.grip = element.drag_window;
                let mut block = match element.layout {
                    Layout::Row => div().flex(),
                    Layout::Column => div().flex().flex_col(),
                    Layout::Grid => div().grid().grid_cols(element.columns.into()),
                    Layout::Stack => div().relative(),
                }
                .min_w_0()
                .min_h_0();
                let mut children = Vec::new();
                for (index, node) in element.children.iter().enumerate() {
                    if let Some((child, grows)) = self.node(node, row, path.child(index), leaf) {
                        stretch.grip |= grows.grip;
                        stretch.files |= grows.files;
                        stretch.horizontal |= grows.horizontal;
                        stretch.side |= grows.side;
                        children.push(child);
                    }
                }
                let paint = super::style::Paint {
                    tokens: self.base,
                    scale: self.scale,
                    navigation: Some(self.nav),
                    inspector: Some(self.inspector),
                };
                if let Some(class) = element.class.as_ref().and_then(|c| self.ui?.styles.get(c)) {
                    block = paint.apply(block, class);
                }
                block = paint.apply(block, &element.style).children(children);
                // 老皮肤常只标记品牌或文件夹名。取包含拖动区的整行实测高度，
                // 补齐顶栏留白；排除包含文件区的外层布局和位于内容区的工具行。
                if row
                    && stretch.grip
                    && !stretch.files
                    && let Some(bottom) = &self.title_bottom
                {
                    let bottom = bottom.clone();
                    block = block.on_prepaint(move |bounds, _, _| {
                        if bounds.top() >= px(0.)
                            && bounds.top() <= px(20.)
                            && bounds.bottom() <= px(96.)
                        {
                            bottom.set(bottom.get().max(bounds.bottom()));
                        }
                    });
                }
                leaf(node, parent_row, Some((block, path.0)))?
            }
            Node::Row(g) | Node::Column(g) => {
                return self.group(g, matches!(node, Node::Row(_)), parent_row, path, leaf);
            }
            Node::Divider {} => {
                let line = div().bg(self.base.divider).flex_shrink_0();
                if parent_row {
                    line.w(px(1.)).h(px(22. * self.scale))
                } else {
                    line.h(px(1.)).w(px(24. * self.scale))
                }
                .into_any_element()
            }
            Node::Spacer {} => div().flex_1().min_w_0().min_h_0().into_any_element(),
            Node::Repeat(repeat) => {
                stretch.files =
                    repeat.source == aether_core::skin_plugins::collections::Source::Files;
                stretch.side = repeat.axis == aether_core::skin_plugins::collections::Axis::Column;
                stretch.horizontal = !stretch.side;
                leaf(node, parent_row, None)?
            }
            Node::Slot { name } => {
                stretch.files = *name == Widget::Files;
                stretch.horizontal = matches!(name, Widget::Tabs | Widget::Address);
                stretch.side = matches!(
                    name,
                    Widget::Sidebar | Widget::VerticalTabs | Widget::Preview
                );
                leaf(node, parent_row, None)?
            }
            _ => leaf(node, parent_row, None)?,
        };
        Some((element, stretch))
    }

    fn group(
        &self,
        group: &Group,
        row: bool,
        parent_row: bool,
        path: Path,
        leaf: &mut impl FnMut(&Node, bool, Option<(Div, u128)>) -> Option<AnyElement>,
    ) -> Option<(AnyElement, Stretch)> {
        if !self.facts.visible(group.when) {
            return None;
        }
        let mut stretch = Stretch::default();
        let mut children = Vec::with_capacity(group.children.len());
        let mut content = false;
        for (index, node) in group.children.iter().enumerate() {
            if let Some((element, child)) = self.node(node, row, path.child(index), leaf) {
                content |= !matches!(node, Node::Divider {} | Node::Spacer {});
                stretch.grip |= child.grip;
                stretch.files |= child.files;
                stretch.horizontal |= child.horizontal;
                stretch.side |= child.side;
                // Material 紧凑按钮绘制高度为 32 dp，但纵向命中区有 48 dp。
                // 竖排时为完整命中区占位，防止相邻按钮争用同一段指针区域。
                let control = matches!(
                    node,
                    Node::Button { .. }
                        | Node::Slot {
                            name: Widget::Tasks
                                | Widget::More
                                | Widget::Sort
                                | Widget::Plugins
                                | Widget::Terminal
                        }
                );
                children.push(if !row && control {
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .min_h(if self.scale == 1. {
                            theme::text_size(48.)
                        } else {
                            px(4.8)
                        })
                        .child(element)
                        .into_any_element()
                } else {
                    element
                });
            }
        }
        if !content {
            return None;
        }
        let dim = |v: u8| px(f32::from(v) * self.scale);
        let fill = stretch.files || parent_row && stretch.horizontal;
        let block = div()
            .flex()
            .min_w_0()
            .min_h_0()
            .when(!row, |d| d.flex_col())
            .when(fill, |d| d.flex_1())
            .when(!fill, |d| d.flex_shrink_0())
            .when(
                !stretch.files && !stretch.side && (row || !stretch.horizontal),
                |d| d.items_center(),
            )
            .gap(dim(group.gap))
            .p(dim(group.padding))
            .rounded(dim(group.radius));
        let block = match group.tone {
            Tone::Clear => block,
            Tone::Panel => block.bg(self.base.panel).text_color(self.base.text),
            Tone::Block => block.bg(self.base.block).text_color(self.base.text),
            Tone::Navigation => block.bg(self.nav.block).text_color(self.nav.text),
            Tone::Inspector => block
                .bg(self.inspector.panel)
                .text_color(self.inspector.text),
            Tone::Selected => block
                .bg(self.base.selected_bg)
                .text_color(self.base.selected_fg),
        };
        Some((block.children(children).into_any_element(), stretch))
    }
}

// 只在本次排版折叠面板，不改用户偏好。嵌套行累加宽度，列只取最宽子项。
pub(super) struct Panels<'a> {
    pub ui: Option<&'a Ui>,
    pub values: &'a std::collections::BTreeMap<String, bool>,
    pub facts: Facts,
    pub rail: f32,
    pub preview_width: f32,
}
impl Panels<'_> {
    pub fn fit(&mut self, body: &Node, available: f32) {
        // 仅当让出侧栏确实能放下预览时才折叠它；否则保留仍能放下的导航。
        if self.facts.preview && self.width(body) > available {
            let sidebar = self.facts.sidebar;
            self.facts.sidebar = false;
            if self.width(body) <= available {
                return;
            }
            self.facts.preview = false;
            self.facts.sidebar = sidebar;
        }
        if self.facts.sidebar && self.width(body) > available {
            self.facts.sidebar = false;
        }
    }

    fn content_width(&self, children: &[Node], row: bool, gap: f32) -> f32 {
        let mut width: f32 = 0.;
        for child in children {
            let w = self.width(child);
            if w > 0. {
                width = if row {
                    width + w + if width > 0. { gap } else { 0. }
                } else {
                    width.max(w)
                };
            }
        }
        width
    }

    fn width(&self, node: &Node) -> f32 {
        match node {
            Node::Row(group) | Node::Column(group) => {
                if !self.facts.visible(group.when) {
                    return 0.;
                }
                let content = self.content_width(
                    &group.children,
                    matches!(node, Node::Row(_)),
                    group.gap.into(),
                );
                if content > 0. {
                    content + 2. * f32::from(group.padding)
                } else {
                    0.
                }
            }
            Node::Element(element) => {
                if element
                    .when
                    .as_ref()
                    .is_some_and(|k| !self.values.get(k).copied().unwrap_or(false))
                {
                    return 0.;
                }
                let s = &element.style;
                let class = element.class.as_ref().and_then(|k| self.ui?.styles.get(k));
                if s.absolute.or_else(|| class?.absolute).unwrap_or(false) {
                    return 0.;
                }
                if let Some(aether_core::skin_plugins::canvas::Length::Dp(v)) =
                    s.width.or_else(|| class?.width)
                {
                    return f32::from(v);
                }
                // 与画布绘制保持一致：先应用 class，再用内联样式覆盖各边。
                let gap = s.gap.or_else(|| class?.gap).unwrap_or_default();
                let padding = s.padding.map(u16::from);
                let side = |inline: Option<u16>, base: Option<u16>| {
                    f32::from(
                        inline
                            .or(padding)
                            .or(base)
                            .or_else(|| class?.padding.map(u16::from))
                            .unwrap_or_default(),
                    )
                };
                self.content_width(&element.children, element.layout == Layout::Row, gap.into())
                    + side(s.padding_left, class.and_then(|c| c.padding_left))
                    + side(s.padding_right, class.and_then(|c| c.padding_right))
            }
            Node::Use { name } => self
                .ui
                .and_then(|ui| ui.components.get(name))
                .map_or(0., |n| self.width(n)),
            Node::Switch { when, yes, no } => {
                if self.facts.visible(*when) {
                    self.width(yes)
                } else {
                    no.as_ref().map_or(0., |n| self.width(n))
                }
            }
            Node::Graphic(graphic) => f32::from(graphic.size),
            Node::Slot { name } => match name {
                Widget::PanelSurface
                | Widget::SidebarSurface
                | Widget::ToolbarSurface
                | Widget::ActionsSurface => 0.,
                Widget::Sidebar if !self.facts.sidebar => 0.,
                Widget::Sidebar | Widget::VerticalTabs => self.rail,
                Widget::Preview if self.facts.preview => self.preview_width,
                Widget::Preview => 0.,
                Widget::Files => 340.,
                Widget::Search => 190.,
                Widget::Address | Widget::Tabs | Widget::Views => 120.,
                _ => 40.,
            },
            Node::Button {
                style: ButtonStyle::Icon | ButtonStyle::Accent,
                ..
            } => 40.,
            Node::Button { .. } => 100.,
            Node::Label { .. } => 48.,
            Node::Repeat(repeat) => {
                if repeat.axis == aether_core::skin_plugins::collections::Axis::Column {
                    f32::from(repeat.width)
                } else {
                    120.
                }
            }
            Node::Divider {} | Node::Spacer {} => 1.,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Facts, Node, Panels};
    use aether_core::skin_plugins::ui::Condition;

    #[test]
    fn fit_removes_only_panels_that_compete_for_the_workspace() {
        let tree: Node = serde_json::from_value(serde_json::json!({
            "type":"column","padding":8,"children":[
                {"type":"row","gap":6,"children":[
                    {"type":"slot","name":"sidebar"},
                    {"type":"slot","name":"files"},
                    {"type":"slot","name":"preview"}
                ]},
                {"type":"row","when":"noSelection","children":[{"type":"slot","name":"address"}]}
            ]
        }))
        .unwrap();
        let mut p = Panels {
            ui: None,
            values: &Default::default(),
            facts: Facts {
                sidebar: true,
                preview: true,
                ..Facts::default()
            },
            rail: 200.,
            preview_width: 336.,
        };
        let canvas: Node = serde_json::from_value(serde_json::json!({
            "type":"element","layout":"row","style":{"paddingLeft":12,"paddingRight":12,"gap":12},
            "children":[
                {"type":"switch","when":"sidebarVisible","yes":{"type":"slot","name":"sidebar"}},
                {"type":"element","layout":"row","children":[
                    {"type":"slot","name":"files"},{"type":"slot","name":"preview"}
                ]}
            ]
        }))
        .unwrap();
        let requested = p.facts;
        assert_eq!(p.width(&canvas), 912.);
        p.fit(&canvas, 900.);
        assert!(!p.facts.sidebar && p.facts.preview);
        assert_eq!(p.width(&canvas), 700.);
        p.facts = requested;
        p.fit(&tree, 904.);
        let requested = p.facts;
        assert!(p.facts.sidebar && p.facts.preview);
        p.fit(&tree, 903.);
        assert!(!p.facts.sidebar && p.facts.preview);
        p.facts = requested;
        p.fit(&tree, 580.);
        assert!(p.facts.sidebar && !p.facts.preview);
        p.facts = requested;
        p.fit(&tree, 561.);
        assert!(!p.facts.sidebar && !p.facts.preview);
        assert!(!requested.visible(Condition::Selection));
        assert!(
            !Facts {
                selection: true,
                ..requested
            }
            .visible(Condition::NoSelection)
        );
    }
}
