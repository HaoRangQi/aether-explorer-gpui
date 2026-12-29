use super::*;
mod header;
mod rows;
use gpui_kit::{
    base::Scrollbar,
    component::{Sizable, Size, input::Input},
};

impl Explorer {
    pub(in crate::views) fn plugin_table_status(&self) -> Option<String> {
        let state = &self.plugin_workbench;
        if !state.showing_table() {
            return None;
        }
        let layout = state.directory_root().map(|root| root.layout());
        if let Some(i) = state.selected_row {
            let mut label = self
                .t("原表第 {n} 行", "Source row {n}")
                .replace("{n}", &(i + 1).to_string());
            if let Some(layout) = layout
                && let Some(path) = state.table.as_ref()?.rows.get(i)?.cells.get(layout.path)
            {
                label.push_str("  ·  ");
                label.push_str(path);
            }
            return Some(label);
        }
        Some(if layout.is_some() && !state.visible.is_empty() {
            self.t(
                "双击一行或按 Enter 在目录中显示",
                "Double-click a row or press Enter to show it in its folder",
            )
        } else {
            self.t("{n} 条结果", "{n} results")
                .replace("{n}", &state.visible.len().to_string())
        })
    }

    pub(super) fn clear_plugin_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.form["plugin-filter"].update(cx, |input, cx| input.set_value("", window, cx));
        self.plugin_workbench.filter.clear();
        self.filter_plugin_results();
        cx.notify();
    }

    pub(crate) fn filter_plugin_results(&mut self) {
        let state = &mut self.plugin_workbench;
        let Some(table) = &state.table else {
            state.visible.clear();
            return;
        };
        let layout = state.directory_root().map(|root| root.layout());
        rows::project(
            &table.rows,
            &state.filter,
            state.sort,
            layout,
            &mut state.visible,
        );
        let position = state
            .selected_row
            .and_then(|selected| state.visible.iter().position(|&i| i == selected));
        if position.is_none() {
            state.selected_row = None;
        }
        state
            .scroll
            .scroll_to_item(position.unwrap_or(0), ScrollStrategy::Top);
    }

    pub(crate) fn copy_plugin_rows(&mut self, all: bool, cx: &mut Context<Self>) {
        let state = &self.plugin_workbench;
        let Some(table) = &state.table else {
            return;
        };
        let indices = if all {
            &state.visible[..]
        } else {
            state.selected_row.as_slice()
        };
        let mut text = String::new();
        for (i, row) in indices
            .iter()
            .filter_map(|&i| table.rows.get(i))
            .enumerate()
        {
            if i > 0 {
                text.push('\n');
            }
            for (col, value) in row.cells.iter().enumerate() {
                if col > 0 {
                    text.push('\t');
                }
                text.push_str(value);
            }
        }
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
        let directory = self.plugin_workbench.directory.is_some();
        let commands = self.plugin_workbench.commands_open;
        let layout = self
            .plugin_workbench
            .directory_root()
            .map(|root| root.layout());
        let initial = self.plugin_workbench.widths.is_empty();
        if (initial || directory && !self.plugin_workbench.manual_widths)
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
            header::fit(
                &mut self.plugin_workbench.widths,
                table.columns.len(),
                available,
                layout,
                scale,
            );
            if initial {
                horizontal.set_offset(point(px(0.), px(0.)));
            }
        }
        let state = &self.plugin_workbench;
        let task = state
            .task
            .as_ref()
            .and_then(|id| self.services.tasks.task(id));
        let source_name = if state.showing_directory_table() {
            state
                .directory_root()
                .map(|item| item.name().to_owned())
                .or_else(|| {
                    let [path] = task.as_ref()?.paths.as_slice() else {
                        return None;
                    };
                    Some(path.file_name()?.to_string_lossy().into_owned())
                })
        } else {
            None
        };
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
                if !this.focus.is_focused(window) || !this.plugin_workbench.showing_table() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if key == "enter" && this.plugin_workbench.directory_root().is_some() {
                    this.reveal_plugin_result(window, cx);
                    cx.stop_propagation();
                    return;
                }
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
                                this.dismiss_plugin_results();
                                this.focus.focus(window, cx);
                                cx.notify();
                            }))
                            .map(|v| crate::ui_test::probe("plugin-back", v)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(20.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(
                                source_name
                                    .unwrap_or_else(|| self.t("插件工作台", "Plugin workbench")),
                            ),
                    )
                    .when(directory && self.plugin_workbench.result_open, |d| {
                        d.child(
                            MaterialButton::new("source-commands")
                                .variant(ButtonVariant::Text)
                                .icon(icon(if commands { "table_chart" } else { "history" }))
                                .child(if commands {
                                    self.t("返回结果", "Results")
                                } else {
                                    self.t("命令与历史", "Commands & history")
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if this.plugin_workbench.commands_open {
                                        this.plugin_workbench.commands_open = false;
                                    } else {
                                        this.show_plugin_commands(cx);
                                    }
                                    this.focus.focus(window, cx);
                                    cx.notify();
                                }))
                                .map(|v| crate::ui_test::probe("source-commands", v)),
                        )
                    })
                    .child(
                        MaterialButton::new("plugin-manage")
                            .variant(ButtonVariant::Text)
                            .child(if directory {
                                self.t("管理插件", "Plugins")
                            } else {
                                self.t("管理插件与方案", "Manage plugins & profiles")
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.page = crate::state::Page::Settings;
                                this.settings_section = 8;
                                this.reload_code_plugins(cx);
                                cx.notify();
                            }))
                            .map(|v| crate::ui_test::probe("plugin-manage", v)),
                    ),
            )
            .when(!directory || commands, |d| {
                d.child(self.render_plugin_commands(cx))
            });
        if directory && commands {
            return crate::ui_test::probe("plugin-workbench", content).into_any_element();
        }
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
                    .child(div().flex_1().min_w_0().truncate().child(
                        if let Some(table) = state.table.as_ref().filter(|_| directory) {
                            let count = state.visible.len();
                            let total = table.rows.len();
                            let label = if count == total {
                                self.t("{n} 项", "{n} entries")
                                    .replace("{n}", &total.to_string())
                            } else {
                                format!("{count} / {total}")
                            };
                            format!("{}  ·  {label}", table.title)
                        } else {
                            format!("{detail} · {}", task.title)
                        },
                    ))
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
            let columns = &table.columns;
            let total = table.rows.len();
            let count = self.plugin_workbench.visible.len();
            let width = self.plugin_workbench.widths.iter().sum::<f32>();
            let header = div()
                .flex()
                .w(px(width))
                .children(columns.iter().enumerate().map(|(index, column)| {
                    let column_width = self.plugin_workbench.widths[index];
                    if directory {
                        return self.directory_heading(
                            index,
                            &column.title,
                            layout.is_some_and(|l| l.is_bytes(index)),
                            cx,
                        );
                    }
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
                                        .child(column.title.clone())
                                        .map(|label| {
                                            crate::ui_test::probe(
                                                format!("plugin-heading:{index}"),
                                                label,
                                            )
                                        }),
                                )
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.sort_plugin_column(index, window, cx);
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
                        .when(!directory, |d| {
                            d.child(div().font_weight(FontWeight::MEDIUM).child(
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
                                    + &table.title,
                            ))
                        })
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
                                )
                                .when(!self.plugin_workbench.filter.is_empty(), |d| {
                                    d.child(
                                        IconButton::new(
                                            "plugin-clear-filter",
                                            icon("close"),
                                            self.t("清空筛选", "Clear filter"),
                                        )
                                        .button_size(ButtonSize::ExtraSmall)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.clear_plugin_filter(window, cx);
                                            this.form["plugin-filter"]
                                                .focus_handle(cx)
                                                .focus(window, cx);
                                        }))
                                        .map(|v| crate::ui_test::probe("plugin-clear-filter", v)),
                                    )
                                }),
                        )
                        .when(directory, |d| d.child(div().flex_1()))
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
                                .disabled(count == 0)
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
                                .when(count == 0, |d| {
                                    d.child(
                                        div()
                                            .px_3()
                                            .py_4()
                                            .text_color(crate::theme::tokens().secondary)
                                            .child(if total == 0 {
                                                self.t("没有条目", "No entries")
                                            } else {
                                                self.t(
                                                    "没有匹配项，请更换或清空筛选条件。",
                                                    "No matches. Change or clear the filter.",
                                                )
                                            }),
                                    )
                                })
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
        let root = self.plugin_workbench.directory_root();
        let selected = self.plugin_workbench.selected_row == Some(index);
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
            .role(accesskit::Role::ListBoxOption)
            .aria_selected(selected)
            .cursor_pointer()
            .bg(if selected {
                color(ColorRole::SECONDARY_CONTAINER)
            } else if root.is_some()
                && visible_index % 2 == 1
                && self.settings.bool("alternatingFileRows")
            {
                crate::theme::tokens().text.opacity(0.035)
            } else {
                color(ColorRole::SURFACE)
            })
            .when(!selected, |d| {
                d.hover(|style| style.bg(crate::theme::tokens().hover_bg))
            })
            .children(row.cells.iter().enumerate().map(|(column, text)| {
                let entry = root
                    .filter(|r| r.layout().path == column)
                    .and_then(|r| r.for_row(index));
                div()
                    .w(px(self.plugin_workbench.widths[column]))
                    .flex_shrink_0()
                    .px_2()
                    .text_size(px(13.))
                    .when(root.is_some_and(|r| r.layout().is_bytes(column)), |d| {
                        d.text_right()
                    })
                    .when_some(entry, |d, item| {
                        d.flex()
                            .items_center()
                            .gap_2()
                            .child(self.file_icon_element(&item.file_entry(), 20.))
                    })
                    .child(div().min_w_0().truncate().child(text.clone()))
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
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() == 2 && this.plugin_workbench.selected_row == Some(index) {
                    this.reveal_plugin_result(window, cx);
                }
            }))
            .map(|v| crate::ui_test::probe(format!("plugin-row:{index}"), v))
            .into_any_element()
    }
}
