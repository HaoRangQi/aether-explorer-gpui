//! 集合只消费已有侧栏投影；身份、焦点、激活和标签读取仍归原 owner。
use super::*;
use crate::views::skin_templates::{Canvas, ItemState};
use aether_core::skin_plugins::{
    collections::{Axis, Repeat, Source},
    templates::{Field, Node},
};

pub(super) fn icon_size(node: &Node) -> Option<u8> {
    match node {
        Node::Row(group) | Node::Column(group) => group.children.iter().find_map(icon_size),
        Node::Field {
            bind: Field::Icon,
            size,
            ..
        } => *size,
        _ => None,
    }
}

pub(super) fn item_height(node: &Node) -> f32 {
    fn height(node: &Node) -> f32 {
        match node {
            Node::Row(group) | Node::Column(group) => {
                let content = if matches!(node, Node::Row(_)) {
                    group.children.iter().map(height).fold(0., f32::max)
                } else {
                    group.children.iter().map(height).sum::<f32>()
                        + f32::from(group.gap) * group.children.len().saturating_sub(1) as f32
                };
                content + 2. * f32::from(group.padding)
            }
            Node::Field {
                bind: Field::Icon, ..
            } => 28.,
            Node::Field { size, .. } => f32::from(size.unwrap_or(13)) + 4.,
            Node::Label { size, .. } => f32::from(*size) + 4.,
            Node::Spacer {} => 0.,
        }
    }
    (height(node) + 8.).max(ROW_HEIGHT)
}

impl Explorer {
    pub(crate) fn render_navigation_collection(
        &self,
        repeat: &Repeat,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let section = match repeat.source {
            Source::Favorites => Section::Favorites,
            Source::Devices => Section::Devices,
            Source::Tags => Section::Tags,
            Source::Types => Section::Types,
            Source::Locations => Section::Locations,
            Source::Remote => Section::Remote,
            _ => unreachable!("non-navigation collection uses its own host container"),
        };
        let rows = self
            .sidebar_groups()
            .into_iter()
            .find(|group| group.section == section)
            .map(|group| group.rows)
            .unwrap_or_default();
        let id = format!("collection-{}", section.id());
        let row = repeat.axis == Axis::Row;
        let tokens = self.navigation_tokens();
        let height = item_height(&repeat.template);
        let empty = rows.is_empty();
        let scroll = self.sidebar.collection_scroll[repeat.source as usize].clone();
        let mut content = div()
            .flex()
            .when(!row, |d| d.flex_col())
            .gap(px(f32::from(repeat.gap)))
            .children(rows.into_iter().map(|item| {
                let id = item.id.clone();
                div()
                    .w(px(f32::from(repeat.width)))
                    .flex_shrink_0()
                    .child(RevealFocus::new(
                        (id, "collection-reveal"),
                        self.sidebar_item_content(item, false, Some(&repeat.template), cx),
                        scroll.clone(),
                    ))
            }));
        let message = if empty {
            Some(self.t("暂无可用项目", "No items available"))
        } else if section == Section::Tags && self.sidebar.all_tags_open {
            if self.sidebar.tags_loading {
                Some(self.t("正在读取标签…", "Loading tags…"))
            } else if self.sidebar.tags_error.is_some() {
                Some(self.t(
                    "标签读取失败，请重新展开重试",
                    "Could not load tags. Reopen to retry.",
                ))
            } else if self.sidebar.custom_tags().is_empty() {
                Some(self.t("暂无自定义标签", "No custom tags yet"))
            } else {
                None
            }
        } else {
            None
        };
        if let Some(message) = message {
            content = content.child(crate::ui_test::probe(
                format!("collection-empty-{}", section.id()),
                div()
                    .w(px(f32::from(repeat.width)))
                    .h(px(height))
                    .flex_shrink_0()
                    .px_2()
                    .flex()
                    .items_center()
                    .text_size(theme::text_size(11.))
                    .text_color(tokens.secondary)
                    .child(message),
            ));
        }
        crate::ui_test::probe(
            id.clone(),
            div()
                .id(SharedString::from(id))
                .role(accesskit::Role::Navigation)
                .aria_label(self.t(section_labels(section).0, section_labels(section).1))
                .flex_shrink_0()
                .min_w_0()
                .min_h_0()
                .track_scroll(&scroll)
                .when(row, |d| d.w_full().h(px(height + 12.)).overflow_x_scroll())
                .when(!row, |d| {
                    d.w(px(f32::from(repeat.width)))
                        .h_full()
                        .overflow_y_scroll()
                })
                .on_key_down(|event, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    match event.keystroke.key.as_str() {
                        "up" | "left" => window.focus_prev(cx),
                        "down" | "right" => window.focus_next(cx),
                        _ => return,
                    }
                    cx.stop_propagation();
                })
                .child(content),
        )
    }

    pub(super) fn navigation_template(
        &self,
        key: &str,
        title: &str,
        selected: bool,
        mark: AnyElement,
        template: &Node,
    ) -> AnyElement {
        let id = format!("navigation-{key}");
        let mut mark = Some(mark);
        let body = Canvas {
            state: ItemState {
                selected,
                ..ItemState::default()
            },
            scale: 1.,
            tokens: self.navigation_tokens(),
            id: &id,
        }
        .draw(template, |bind, size, row| {
            Some(match bind {
                Field::Title => div()
                    .min_w_0()
                    .when(row, |d| d.flex_1())
                    .when(!row, |d| d.w_full())
                    .truncate()
                    .text_size(theme::text_size(f32::from(size.unwrap_or(13))))
                    .line_height(theme::text_size(f32::from(size.unwrap_or(13)) + 4.))
                    .font_weight(theme::font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    }))
                    .child(title.to_owned())
                    .into_any_element(),
                Field::Icon => div().flex_shrink_0().child(mark.take()?).into_any_element(),
                _ => return None,
            })
        });
        div()
            .w_full()
            .min_w_0()
            .flex()
            .child(body)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Node, item_height};
    #[test]
    fn navigation_height_accounts_for_template_padding_and_vertical_fields() {
        for (value, expected) in [
            (serde_json::json!({"type":"field","bind":"title"}), 36.),
            (
                serde_json::json!({"type":"column","padding":4,"gap":6,"children":[
                    {"type":"field","bind":"title"}, {"type":"field","bind":"icon"}
                ]}),
                67.,
            ),
        ] {
            let node: Node = serde_json::from_value(value).unwrap();
            assert_eq!(item_height(&node), expected);
        }
    }
}
