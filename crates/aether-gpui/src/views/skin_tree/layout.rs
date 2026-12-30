//! 窗口和缩略图共用同一棵树，只有叶子组件与单位比例不同。
use super::*;
use crate::theme::WorkbenchTokens;
use aether_core::skin_plugins::ui::{Condition, Group, Tone};

pub(super) struct Canvas {
    pub scale: f32,
    pub selection: bool,
    pub base: WorkbenchTokens,
    pub nav: WorkbenchTokens,
    pub inspector: WorkbenchTokens,
}

#[derive(Default)]
struct Stretch {
    files: bool,
    horizontal: bool,
    side: bool,
}

impl Canvas {
    pub fn draw(
        &self,
        tree: &TreeLayout,
        mut leaf: impl FnMut(&Node, bool) -> Option<AnyElement>,
    ) -> (Option<AnyElement>, AnyElement) {
        let header = tree
            .header
            .as_ref()
            .and_then(|group| self.group(group, true, false, &mut leaf))
            .map(|(element, _)| element);
        let (body, _) = self
            .node(&tree.body, false, &mut leaf)
            .expect("validated body has an unconditional workspace");
        (header, body)
    }

    fn node(
        &self,
        node: &Node,
        parent_row: bool,
        leaf: &mut impl FnMut(&Node, bool) -> Option<AnyElement>,
    ) -> Option<(AnyElement, Stretch)> {
        let mut stretch = Stretch::default();
        let element = match node {
            Node::Row(g) | Node::Column(g) => {
                return self.group(g, matches!(node, Node::Row(_)), parent_row, leaf);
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
                stretch.side = repeat.axis == aether_core::skin_plugins::collections::Axis::Column;
                stretch.horizontal = !stretch.side;
                leaf(node, parent_row)?
            }
            Node::Slot { name } => {
                stretch.files = *name == Widget::Files;
                stretch.horizontal = matches!(name, Widget::Tabs | Widget::Address);
                stretch.side = matches!(
                    name,
                    Widget::Sidebar | Widget::VerticalTabs | Widget::Preview
                );
                leaf(node, parent_row)?
            }
            _ => leaf(node, parent_row)?,
        };
        Some((element, stretch))
    }

    fn group(
        &self,
        group: &Group,
        row: bool,
        parent_row: bool,
        leaf: &mut impl FnMut(&Node, bool) -> Option<AnyElement>,
    ) -> Option<(AnyElement, Stretch)> {
        if !visible(group.when, self.selection) {
            return None;
        }
        let mut stretch = Stretch::default();
        let mut children = Vec::with_capacity(group.children.len());
        let mut content = false;
        for node in &group.children {
            if let Some((element, child)) = self.node(node, row, leaf) {
                content |= !matches!(node, Node::Divider {} | Node::Spacer {});
                stretch.files |= child.files;
                stretch.horizontal |= child.horizontal;
                stretch.side |= child.side;
                // Material 紧凑按钮绘制高度为 32 dp，但纵向命中区有 48 dp。
                // 竖排时为完整命中区占位，防止相邻按钮争用同一段指针区域。
                let control = matches!(
                    node,
                    Node::Button { .. }
                        | Node::Slot {
                            name: Widget::Tasks | Widget::More | Widget::Sort | Widget::Plugins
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

fn visible(when: Condition, selection: bool) -> bool {
    match when {
        Condition::Always => true,
        Condition::Selection => selection,
        Condition::NoSelection => !selection,
    }
}

// 只在本次排版折叠面板，不改用户偏好。嵌套行累加宽度，列只取最宽子项。
pub(super) struct Panels {
    pub sidebar: bool,
    pub preview: bool,
    pub rail: f32,
    pub preview_width: f32,
    pub selection: bool,
}
impl Panels {
    pub fn fit(&mut self, body: &Node, available: f32) {
        if self.preview && self.width(body) > available {
            self.preview = false;
        }
        if self.sidebar && self.width(body) > available {
            self.sidebar = false;
        }
    }

    fn width(&self, node: &Node) -> f32 {
        match node {
            Node::Row(group) | Node::Column(group) => {
                if !visible(group.when, self.selection) {
                    return 0.;
                }
                let row = matches!(node, Node::Row(_));
                let mut width: f32 = 0.;
                for child in &group.children {
                    let w = self.width(child);
                    if w == 0. {
                        continue;
                    }
                    width = if row {
                        width + w + if width > 0. { f32::from(group.gap) } else { 0. }
                    } else {
                        width.max(w)
                    };
                }
                if width > 0. {
                    width + 2. * f32::from(group.padding)
                } else {
                    0.
                }
            }
            Node::Slot { name } => match name {
                Widget::Sidebar if !self.sidebar => 0.,
                Widget::Sidebar | Widget::VerticalTabs => self.rail,
                Widget::Preview if self.preview => self.preview_width,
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
    use super::{Condition, Node, Panels, visible};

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
            sidebar: true,
            preview: true,
            rail: 200.,
            preview_width: 336.,
            selection: false,
        };
        p.fit(&tree, 904.);
        assert!(p.sidebar && p.preview);
        p.fit(&tree, 903.);
        assert!(p.sidebar && !p.preview);
        p.fit(&tree, 561.);
        assert!(!p.sidebar && !p.preview);
        assert!(!visible(Condition::Selection, false));
        assert!(!visible(Condition::NoSelection, true));
    }
}
