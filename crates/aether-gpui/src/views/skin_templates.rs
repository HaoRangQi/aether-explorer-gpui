//! 标签和虚拟文件项共用的模板绘制器；只消费投影，不拥有业务状态。
use crate::{theme, ui_test::probe};
use aether_core::skin_plugins::{
    templates::{Align, Condition, Field, Justify, Node},
    ui::Tone,
};
use gpui_kit::{prelude::*, *};

#[derive(Clone, Copy, Default)]
pub(super) struct ItemState {
    pub selected: bool,
    pub focused: bool,
    pub directory: bool,
    pub media: bool,
}
impl ItemState {
    fn visible(self, condition: Condition) -> bool {
        match condition {
            Condition::Always => true,
            Condition::Selected => self.selected,
            Condition::Unselected => !self.selected,
            Condition::Focused => self.focused,
            Condition::Directory => self.directory,
            Condition::File => !self.directory,
            Condition::Media => self.media,
        }
    }
}

pub(super) struct Canvas<'a> {
    pub state: ItemState,
    pub scale: f32,
    pub tokens: theme::WorkbenchTokens,
    pub id: &'a str,
}
impl Canvas<'_> {
    pub fn draw(
        &self,
        node: &Node,
        mut field: impl FnMut(Field, Option<u8>, bool) -> Option<AnyElement>,
    ) -> AnyElement {
        self.node(node, false, &mut field)
            .unwrap_or_else(|| div().into_any_element())
    }
    fn node(
        &self,
        node: &Node,
        row: bool,
        field: &mut impl FnMut(Field, Option<u8>, bool) -> Option<AnyElement>,
    ) -> Option<AnyElement> {
        Some(match node {
            Node::Row(g) | Node::Column(g) => {
                if !self.state.visible(g.when) {
                    return None;
                }
                let row = matches!(node, Node::Row(_));
                let dim = |n: u8| px(f32::from(n) * self.scale);
                let block = div()
                    .flex()
                    .min_w_0()
                    .min_h_0()
                    .when(!row, |d| d.flex_col())
                    .when(g.grow, |d| d.flex_1())
                    .gap(dim(g.gap))
                    .p(dim(g.padding))
                    .rounded(dim(g.radius));
                let block = match g.align {
                    Align::Auto if row => block.items_center(),
                    Align::Auto | Align::Stretch => block.items_stretch(),
                    Align::Start => block.items_start(),
                    Align::Center => block.items_center(),
                    Align::End => block.items_end(),
                };
                let block = match g.justify {
                    Justify::Start => block.justify_start(),
                    Justify::Center => block.justify_center(),
                    Justify::End => block.justify_end(),
                    Justify::Between => block.justify_between(),
                };
                let block = match g.tone {
                    Tone::Clear => block,
                    Tone::Selected => block
                        .bg(self.tokens.selected_bg)
                        .text_color(self.tokens.selected_fg),
                    Tone::Panel | Tone::Inspector => {
                        block.bg(self.tokens.panel).text_color(self.tokens.text)
                    }
                    Tone::Block | Tone::Navigation => {
                        block.bg(self.tokens.block).text_color(self.tokens.text)
                    }
                };
                let block = if let Some(s) = &g.style {
                    super::skin_tree::style::Paint {
                        tokens: self.tokens,
                        scale: self.scale,
                        navigation: None,
                        inspector: None,
                    }
                    .apply(block, s)
                } else {
                    block
                };
                block
                    .children(g.children.iter().filter_map(|n| self.node(n, row, field)))
                    .into_any_element()
            }
            Node::Field { bind, size, when } => {
                if !self.state.visible(*when) {
                    return None;
                }
                probe(
                    format!(
                        "template-{}-{}",
                        self.id,
                        format!("{bind:?}").to_ascii_lowercase()
                    ),
                    field(*bind, *size, row)?,
                )
            }
            Node::Label { text, size } => div()
                .min_w_0()
                .truncate()
                .text_size(theme::text_size(f32::from(*size) * self.scale))
                .child(text.clone())
                .into_any_element(),
            Node::Spacer {} => div().flex_1().min_w_0().min_h_0().into_any_element(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Condition, ItemState};
    #[test]
    fn item_conditions_read_only_the_current_projection() {
        let conditions = [
            Condition::Always,
            Condition::Selected,
            Condition::Unselected,
            Condition::Focused,
            Condition::Directory,
            Condition::File,
            Condition::Media,
        ];
        for (state, expected) in [
            (
                ItemState::default(),
                [true, false, true, false, false, true, false],
            ),
            (
                ItemState {
                    selected: true,
                    focused: true,
                    directory: true,
                    media: false,
                },
                [true, true, false, true, true, false, false],
            ),
            (
                ItemState {
                    media: true,
                    ..ItemState::default()
                },
                [true, false, true, false, false, true, true],
            ),
        ] {
            assert_eq!(conditions.map(|when| state.visible(when)), expected);
        }
    }
}
