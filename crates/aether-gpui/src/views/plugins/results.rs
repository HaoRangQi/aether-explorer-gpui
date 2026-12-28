use super::*;
use gpui_kit::{
    base::Scrollbar,
    component::{Sizable, Size, input::Input},
};

impl Explorer {
    pub(crate) fn filter_plugin_results(&mut self) {
        let state = &mut self.plugin_workbench;
        let Some(table) = &state.table else {
            state.visible.clear();
            return;
        };
        let query = state.filter.to_lowercase();
        state.visible = table
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                query.is_empty()
                    || row
                        .cells
                        .iter()
                        .any(|cell| cell.to_lowercase().contains(&query))
            })
            .map(|(index, _)| index)
            .collect();
        if let Some((column, descending)) = state.sort {
            state.visible.sort_by(|a, b| {
                let ordering = table.rows[*a]
                    .cells
                    .get(column)
                    .cmp(&table.rows[*b].cells.get(column));
                if descending {
                    ordering.reverse()
                } else {
                    ordering
                }
            });
        }
        if state
            .selected_row
            .is_some_and(|selected| !state.visible.contains(&selected))
        {
            state.selected_row = None;
        }
        state.scroll.scroll_to_item(0, ScrollStrategy::Top);
    }

    pub(crate) fn copy_plugin_rows(&mut self, all: bool, cx: &mut Context<Self>) {
        let state = &self.plugin_workbench;
        let Some(table) = &state.table else {
            return;
        };
        let indices = if all {
            state.visible.clone()
        } else {
            state.selected_row.into_iter().collect()
        };
        let text = indices
            .into_iter()
            .filter_map(|index| table.rows.get(index))
            .map(|row| row.cells.join("\t"))
            .collect::<Vec<_>>()
            .join("\n");
        if text.is_empty() {
            return;
        }
        let result = self.native_clipboard.borrow_mut().write_text(&text);
        match result {
            Ok(()) => self.show_notice(self.t("结果已复制", "Results copied"), cx),
            Err(error) => self.error = Some(crate::i18n::display_error(error)),
        }
    }

    pub(crate) fn render_plugin_results(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.consume_plugin_events(cx);
        let horizontal = window
            .use_keyed_state("plugin-table-horizontal-scroll", cx, |_, _| {
                ScrollHandle::new()
            })
            .read(cx)
            .clone();
        if self.plugin_workbench.widths.is_empty()
            && let Some(table) = &self.plugin_workbench.table
        {
            let scale = f32::from(crate::theme::text_size(14.)) / 14.;
            let available = f32::from(window.viewport_size().width)
                - if self.sidebar_visible {
                    216. + 12. * scale
                } else {
                    0.
                }
                - 64. * scale;
            let width = (available / table.columns.len().max(1) as f32).clamp(140., 280.);
            self.plugin_workbench.widths = vec![width; table.columns.len()];
            horizontal.set_offset(point(px(0.), px(0.)));
        }
        let task = self
            .plugin_workbench
            .task
            .as_ref()
            .and_then(|id| self.services.tasks.task(id));
        let weak = cx.entity().downgrade();
        let mut content = div()
            .id("plugin-workbench")
            .key_context("PluginResults")
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .p_4()
            .gap_3()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if !this.focus.is_focused(window) {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if matches!(key, "up" | "down" | "home" | "end")
                    && !this.plugin_workbench.visible.is_empty()
                {
                    let state = &mut this.plugin_workbench;
                    let current = state.selected_row.and_then(|selected| {
                        state.visible.iter().position(|index| *index == selected)
                    });
                    let next = match key {
                        "up" => current.unwrap_or(1).saturating_sub(1),
                        "down" => current
                            .map(|current| (current + 1).min(state.visible.len() - 1))
                            .unwrap_or(0),
                        "end" => state.visible.len() - 1,
                        _ => 0,
                    };
                    state.selected_row = Some(state.visible[next]);
                    state.scroll.scroll_to_item(next, ScrollStrategy::Nearest);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        MaterialButton::new("plugin-back")
                            .variant(ButtonVariant::Text)
                            .icon(icon("arrow_back"))
                            .child(self.t("返回文件", "Back to files"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.plugin_workbench.result_open = false;
                                this.plugin_workbench.commands_open = false;
                                this.focus.focus(window, cx);
                                cx.notify();
                            }))
                            .map(|v| crate::ui_test::probe("plugin-back", v)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(20.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.t("插件工作台", "Plugin workbench")),
                    )
                    .child(
                        MaterialButton::new("plugin-manage")
                            .variant(ButtonVariant::Text)
                            .child(self.t("管理插件与方案", "Manage plugins & profiles"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.page = crate::state::Page::Settings;
                                this.settings_section = 8;
                                this.reload_code_plugins(cx);
                                cx.notify();
                            }))
                            .map(|v| crate::ui_test::probe("plugin-manage", v)),
                    ),
            )
            .child(self.render_plugin_commands(cx));
        if let Some(task) = task {
            let id = task.id.clone();
            let detail = match task.state {
                aether_core::TaskState::Succeeded if task.rename_review.is_some() => {
                    self.t("改名建议已生成", "Names suggested")
                }
                aether_core::TaskState::Succeeded => self.t("已完成", "Completed"),
                aether_core::TaskState::Failed => self.t("失败", "Failed"),
                aether_core::TaskState::Cancelled => self.t("已停止", "Stopped"),
                aether_core::TaskState::Cancelling => self.t("正在停止…", "Stopping…"),
                aether_core::TaskState::Partial => {
                    self.t("部分完成，请核对结果", "Partly completed. Review results.")
                }
                _ => {
                    if task.progress.phase.is_empty() {
                        self.t("正在启动", "Starting")
                    } else {
                        format!(
                            "{} · {}",
                            task.progress.phase, task.progress.bytes_completed
                        )
                    }
                }
            };
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(format!("{detail} · {}", task.title)),
                    )
                    .when_some(task.directory.as_ref(), |d, directory| {
                        d.child(self.directory_actions(&task.id, directory, cx))
                    })
                    .when_some(task.rename_review.as_ref(), |d, review| {
                        let task_id = task.id.clone();
                        let submitted = self
                            .services
                            .tasks
                            .task(&format!("rename:{task_id}"))
                            .is_some();
                        let count = review.plan.rows().len();
                        d.child(
                            MaterialButton::new("plugin-review-names")
                                .variant(ButtonVariant::Filled)
                                .disabled(submitted)
                                .child(if submitted {
                                    self.t("已提交", "Submitted")
                                } else {
                                    self.t("审阅 {count} 项改名…", "Review {count} names…")
                                        .replace("{count}", &count.to_string())
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_rename_review(&task_id, window, cx)
                                }))
                                .map(|v| crate::ui_test::probe("plugin-review-names", v)),
                        )
                    })
                    .when(!task.state.is_terminal(), |d| {
                        d.child(
                            MaterialButton::new("plugin-cancel")
                                .variant(ButtonVariant::Tonal)
                                .child(self.t("停止任务", "Stop task"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Err(error) = this.services.cancel_task(&id) {
                                        this.error = Some(crate::i18n::display_error(error));
                                    }
                                    cx.notify();
                                }))
                                .map(|v| crate::ui_test::probe("plugin-cancel", v)),
                        )
                    }),
            );
        }
        if let Some(error) = &self.plugin_workbench.task_error {
            content = content.child(
                div()
                    .p_3()
                    .text_color(color(ColorRole::ERROR))
                    .child(error.clone()),
            );
        }
        if let Some(table) = &self.plugin_workbench.table {
            let title = table.title.clone();
            let columns = table.columns.clone();
            let total = table.rows.len();
            let count = self.plugin_workbench.visible.len();
            let width = self.plugin_workbench.widths.iter().sum::<f32>();
            let header = div()
                .flex()
                .w(px(width))
                .children(columns.into_iter().enumerate().map(|(index, column)| {
                    let column_width = self.plugin_workbench.widths[index];
                    div()
                        .flex()
                        .flex_col()
                        .flex_shrink_0()
                        .w(px(column_width))
                        .gap_1()
                        .child(
                            MaterialButton::new(("plugin-sort", index))
                                .accessibility_label(column.title.clone())
                                .variant(ButtonVariant::Text)
                                .min_w_0()
                                .w_full()
                                .child(
                                    div()
                                        .w_full()
                                        .truncate()
                                        .text_center()
                                        .child(column.title)
                                        .map(|label| {
                                            crate::ui_test::probe(
                                                format!("plugin-heading:{index}"),
                                                label,
                                            )
                                        }),
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let descending =
                                        this.plugin_workbench.sort == Some((index, false));
                                    this.plugin_workbench.sort = Some((index, descending));
                                    this.filter_plugin_results();
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_center()
                                .gap_1()
                                .child(
                                    IconButton::new(
                                        ("plugin-narrow", index),
                                        icon("remove"),
                                        self.t("缩窄列", "Narrow column"),
                                    )
                                    .button_size(ButtonSize::ExtraSmall)
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.plugin_workbench.widths[index] =
                                                (this.plugin_workbench.widths[index] - 40.)
                                                    .max(100.);
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    IconButton::new(
                                        ("plugin-widen", index),
                                        icon("add"),
                                        self.t("加宽列", "Widen column"),
                                    )
                                    .button_size(ButtonSize::ExtraSmall)
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.plugin_workbench.widths[index] =
                                                (this.plugin_workbench.widths[index] + 40.)
                                                    .min(960.);
                                            cx.notify();
                                        },
                                    )),
                                ),
                        )
                }));
            let scroll = self.plugin_workbench.scroll.clone();
            content = content
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(div().font_weight(FontWeight::MEDIUM).child(
                            if count == total {
                                self.t("共 {count} 条结果", "Results: {count}")
                                    .replace("{count}", &total.to_string())
                            } else {
                                self.t(
                                    "筛选后显示 {count} / {total} 条",
                                    "Showing {count} of {total} results",
                                )
                                .replace("{count}", &count.to_string())
                                .replace("{total}", &total.to_string())
                            } + " · "
                                + &title,
                        ))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(self.t("筛选", "Filter"))
                                .child(
                                    Input::new(&self.form["plugin-filter"])
                                        .aria_label(self.t("筛选插件结果", "Filter plugin results"))
                                        .with_size(Size::Small)
                                        .w(px(200.))
                                        .map(|v| crate::ui_test::probe("plugin-filter", v)),
                                ),
                        )
                        .child(
                            MaterialButton::new("plugin-copy-row")
                                .variant(ButtonVariant::Text)
                                .disabled(self.plugin_workbench.selected_row.is_none())
                                .child(self.t("复制选中行", "Copy selected row"))
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.copy_plugin_rows(false, cx)),
                                ),
                        )
                        .child(
                            MaterialButton::new("plugin-copy-all")
                                .variant(ButtonVariant::Text)
                                .child(self.t("复制筛选结果", "Copy filtered results"))
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.copy_plugin_rows(true, cx)),
                                )
                                .map(|v| crate::ui_test::probe("plugin-copy-all", v)),
                        ),
                )
                .child(
                    div()
                        .id("plugin-table-horizontal")
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .overflow_x_scroll()
                        .track_scroll(&horizontal)
                        .child(
                            div()
                                .w(px(width))
                                .min_w_full()
                                .h_full()
                                .flex()
                                .flex_col()
                                .child(header)
                                .child(
                                    uniform_list(
                                        "plugin-result-rows",
                                        count,
                                        move |range, _, cx| {
                                            weak.update(cx, |this, cx| {
                                                range
                                                    .map(|index| {
                                                        this.render_plugin_result_row(index, cx)
                                                    })
                                                    .collect()
                                            })
                                            .unwrap_or_default()
                                        },
                                    )
                                    .flex_1()
                                    .min_h_0()
                                    .track_scroll(&scroll),
                                ),
                        ),
                )
                .child(Scrollbar::horizontal(&horizontal).id("plugin-horizontal-scrollbar"))
                .child(Scrollbar::vertical(&self.plugin_workbench.scroll).viewport_from_layout());
        }
        content
            .map(|v| crate::ui_test::probe("plugin-workbench", v))
            .into_any_element()
    }

    fn render_plugin_result_row(&self, visible_index: usize, cx: &mut Context<Self>) -> AnyElement {
        let index = self.plugin_workbench.visible[visible_index];
        let row = &self
            .plugin_workbench
            .table
            .as_ref()
            .expect("result table")
            .rows[index];
        div()
            .id(("plugin-row", index))
            .h(px(36.))
            .flex()
            .items_center()
            .bg(if self.plugin_workbench.selected_row == Some(index) {
                color(ColorRole::SECONDARY_CONTAINER)
            } else {
                color(ColorRole::SURFACE)
            })
            .children(row.cells.iter().enumerate().map(|(column, text)| {
                div()
                    .w(px(self.plugin_workbench.widths[column]))
                    .flex_shrink_0()
                    .px_2()
                    .text_size(px(13.))
                    .truncate()
                    .child(text.clone())
                    .map(|cell| {
                        crate::ui_test::probe(format!("plugin-cell:{index}:{column}"), cell)
                    })
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.plugin_workbench.selected_row = Some(index);
                    this.focus.focus(window, cx);
                    cx.notify();
                }),
            )
            .map(|v| crate::ui_test::probe(format!("plugin-row:{index}"), v))
            .into_any_element()
    }
}
