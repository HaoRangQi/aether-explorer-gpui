use super::*;
use crate::state::list_columns::Column;

pub(crate) fn confirmed_double_click(click_count: usize) -> bool {
    click_count >= 2
}

impl Explorer {
    pub(super) fn render_list_column_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let visible = Column::visible(&self.settings);
        let mut columns = visible.clone();
        columns.extend(
            Column::ALL
                .into_iter()
                .filter(|column| !visible.contains(column)),
        );
        let count = visible.len();
        let rows = columns
            .into_iter()
            .enumerate()
            .map(|(index, column)| {
                let id = column.id();
                let enabled = visible.contains(&column);
                let (zh, en) = column.label();
                let label = self.t(zh, en);
                let width = column.width(&self.settings);
                div()
                    .id(format!("list-column-setting-{id}"))
                    .min_w_0()
                    .px_3()
                    .py_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(12.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOWEST))
                    .drag_over::<Column>(|style, _, _, _| {
                        style.bg(color(ColorRole::SECONDARY_CONTAINER))
                    })
                    .on_drop(cx.listener(move |this, source: &Column, _, cx| {
                        this.reorder_list_column(*source, column, cx)
                    }))
                    .when(enabled, |row| {
                        row.child(super::reorder::drag_handle(
                            format!("list-column-drag-{id}"),
                            label.clone(),
                            column,
                        ))
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(theme::text_size(14.))
                                    .font_weight(theme::font_weight(FontWeight::MEDIUM))
                                    .child(label.clone()),
                            )
                            .when(enabled, |row| {
                                row.child(
                                    div()
                                        .text_size(theme::text_size(12.))
                                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                        .child(format!("{width:.0} px")),
                                )
                            }),
                    )
                    .child(
                        IconButton::new(
                            ("list-column-up", index),
                            icon("arrow_upward"),
                            self.t("向前移动", "Move earlier"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(!enabled || index == 0)
                        .on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.move_list_column(column, -1, cx)
                            }),
                        )
                        .map(|button| {
                            crate::ui_test::probe(format!("list-column-up-{id}"), button)
                        }),
                    )
                    .child(
                        IconButton::new(
                            ("list-column-down", index),
                            icon("arrow_downward"),
                            self.t("向后移动", "Move later"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(!enabled || index + 1 >= count)
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.move_list_column(column, 1, cx)),
                        )
                        .map(|button| {
                            crate::ui_test::probe(format!("list-column-down-{id}"), button)
                        }),
                    )
                    .child(
                        MaterialSwitch::new(("list-column-visible", index), label)
                            .checked(enabled)
                            .disabled(column == Column::Name)
                            .on_change(cx.listener(move |this, on: &bool, _, cx| {
                                let mut visible = Column::visible(&this.settings);
                                if *on && !visible.contains(&column) {
                                    visible.push(column);
                                }
                                if !*on && column != Column::Name {
                                    visible.retain(|value| *value != column);
                                }
                                this.set_setting(
                                    "listColumns",
                                    serde_json::json!(
                                        visible.into_iter().map(Column::id).collect::<Vec<_>>()
                                    ),
                                    cx,
                                );
                            }))
                            .map(|button| {
                                crate::ui_test::probe(format!("list-column-visible-{id}"), button)
                            }),
                    )
                    .map(|row| crate::ui_test::probe(format!("list-column-setting-{id}"), row))
            })
            .collect::<Vec<_>>();
        self.settings_section("view_column", "列表显示列", "List columns")
            .child(div().text_size(theme::text_size(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("拖动左侧手柄或文件表头调整列顺序；拖动表头分隔线调整宽度，修改自动保存。“上次打开”没有记录时显示 —。", "Drag the leading handle or a file header to reorder columns. Drag a header divider to resize; changes save automatically. Last opened shows — without a recorded opening.")))
            .child(Self::settings_connected_rows().child(self.connected_setting_switch("listCheckboxes", "显示勾选框", "用勾选框选择文件，表头可全选或取消选择。", cx)))
            .child(Self::settings_connected_rows().children(rows))
            .child(MaterialButton::new("list-columns-reset").variant(ButtonVariant::Text).button_size(ButtonSize::Small)
                .icon(icon("restart_alt")).child(self.t("恢复默认列与宽度", "Reset columns and widths"))
                .child(self.t("（双击）", "(double-click)"))
                .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                    if !confirmed_double_click(event.click_count()) {
                        return;
                    }
                    let defaults = aether_core::Settings::default();
                    for key in ["listColumns", "listColumnWidths", "listCheckboxes"] {
                        this.set_setting(key, defaults.values[key].clone(), cx);
                    }
                }))
                .map(|button| crate::ui_test::probe("list-columns-reset", button)))
            .map(|section| crate::ui_test::probe("settings-list-columns", section))
            .into_any_element()
    }

    fn move_list_column(&mut self, column: Column, direction: isize, cx: &mut Context<Self>) {
        let mut visible = Column::visible(&self.settings);
        let Some(index) = visible.iter().position(|value| *value == column) else {
            return;
        };
        let Some(next) = index
            .checked_add_signed(direction)
            .filter(|next| *next < visible.len())
        else {
            return;
        };
        visible.swap(index, next);
        self.set_setting(
            "listColumns",
            serde_json::json!(visible.into_iter().map(Column::id).collect::<Vec<_>>()),
            cx,
        );
    }

    pub(in crate::views) fn reorder_list_column(
        &mut self,
        source: Column,
        target: Column,
        cx: &mut Context<Self>,
    ) {
        let mut visible = Column::visible(&self.settings);
        if super::reorder::move_to(&mut visible, &source, &target) {
            self.set_setting(
                "listColumns",
                serde_json::json!(visible.into_iter().map(Column::id).collect::<Vec<_>>()),
                cx,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::confirmed_double_click;

    #[test]
    fn column_reset_requires_a_double_click() {
        assert!(!confirmed_double_click(0));
        assert!(!confirmed_double_click(1));
        assert!(confirmed_double_click(2));
        assert!(confirmed_double_click(3));
    }
}
