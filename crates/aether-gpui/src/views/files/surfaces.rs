//! 模板接收已验证的原生列和控件，虚拟容器仍只挂载一份。
use super::*;
use crate::views::skin_templates::{Canvas, ItemState};
use aether_core::skin_plugins::templates::{Field, Node};

pub(in crate::views) fn fields(
    template: &Node,
    tokens: theme::WorkbenchTokens,
    scale: f32,
    id: &str,
    state: ItemState,
    mut values: Vec<(Field, AnyElement)>,
) -> AnyElement {
    Canvas {
        state,
        scale,
        tokens,
        id,
    }
    .draw(template, |field, size, _| {
        let index = values.iter().position(|(key, _)| *key == field)?;
        let value = values.remove(index).1;
        Some(if let Some(size) = size {
            div()
                .text_size(theme::text_size(f32::from(size) * scale))
                .child(value)
                .into_any_element()
        } else {
            value
        })
    })
}
impl Explorer {
    pub(super) fn file_heading_fields(
        &self,
        pane: usize,
        column: crate::state::list_columns::Column,
        sorted: bool,
    ) -> AnyElement {
        let (zh, en) = column.label();
        let template = self
            .appearance
            .skin
            .views
            .as_ref()
            .and_then(|v| v.heading.as_ref())
            .unwrap_or_else(|| {
                aether_core::skin_plugins::default_package()
                    .contributes
                    .skin
                    .views
                    .as_ref()
                    .unwrap()
                    .heading
                    .as_ref()
                    .unwrap()
            });
        let mut values = vec![(
            Field::Title,
            div()
                .min_w_0()
                .truncate()
                .child(self.t(zh, en))
                .into_any_element(),
        )];
        if column.sort().is_some() {
            values.push((
                Field::Sort,
                icon(if !sorted {
                    "unfold_more"
                } else if self.tab().browser_for(pane).descending {
                    "arrow_downward"
                } else {
                    "arrow_upward"
                })
                .size(px(14.))
                .color(if sorted {
                    color(ColorRole::PRIMARY)
                } else {
                    color(ColorRole::ON_SURFACE_VARIANT)
                })
                .into_any_element(),
            ));
        }
        fields(
            template,
            theme::tokens(),
            self.file_zoom_factor_for(pane),
            &format!("heading-{pane}-{}", column.id()),
            ItemState {
                selected: sorted,
                ..ItemState::default()
            },
            values,
        )
    }
    pub(super) fn file_frame(
        &self,
        pane: usize,
        key: Option<&str>,
        mut cells: Vec<AnyElement>,
        has_checkbox: bool,
        selected: bool,
        focused: bool,
    ) -> AnyElement {
        let header = key.is_none();
        let skin = &self.appearance.skin;
        let defaults = aether_core::skin_plugins::default_package()
            .contributes
            .skin
            .views
            .as_ref()
            .expect("default file surfaces");
        let template = skin
            .views
            .as_ref()
            .and_then(|v| {
                if header {
                    v.header.as_ref()
                } else {
                    v.row.as_ref()
                }
            })
            .unwrap_or_else(|| {
                if header {
                    defaults.header.as_ref().unwrap()
                } else {
                    defaults.row.as_ref().unwrap()
                }
            });
        let checkbox = has_checkbox.then(|| cells.remove(0));
        let mut values = vec![(
            Field::Columns,
            div()
                .h_full()
                .flex()
                .items_center()
                .children(cells)
                .into_any_element(),
        )];
        values.extend(checkbox.map(|v| (Field::Checkbox, v)));
        let id = format!(
            "frame-{}-{}",
            self.tab().panes[pane].id,
            key.unwrap_or("header")
        );
        fields(
            template,
            theme::tokens(),
            self.file_zoom_factor_for(pane),
            &id,
            ItemState {
                selected,
                focused,
                ..ItemState::default()
            },
            values,
        )
    }
}
