use crate::{
    app::Explorer,
    theme,
    views::{dialogs::DialogButtonLabel, file_actions::FileAction, icon},
};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
mod address;
pub(crate) use address::AddressUi;
pub(crate) mod notice;
pub(crate) mod sidebar;
mod toolbar;

fn status_count(label: String, count: usize) -> StyledText {
    let (before, after) = label.split_once("{count}").unwrap_or(("", &label));
    let mut text = format!("{before}\u{2005}");
    let start = text.len();
    text.push_str(&count.to_string());
    let range = start..text.len();
    text.push('\u{2005}');
    text.push_str(after);
    StyledText::new(text).with_highlights([(
        range,
        HighlightStyle {
            font_weight: Some(theme::font_weight(FontWeight::BOLD)),
            ..Default::default()
        },
    )])
}

impl Explorer {
    pub fn render_error(&self, message: String, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .px_5()
            .py_2()
            .bg(color(ColorRole::ERROR_CONTAINER))
            .text_color(color(ColorRole::ON_ERROR_CONTAINER))
            .child(icon("error"))
            .child(div().flex_1().child(message))
            .child(
                IconButton::new("dismiss-error", icon("close"), self.t("关闭", "Close")).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.error = None;
                        cx.notify();
                    }),
                ),
            )
            .into_any_element()
    }
    fn run_selection_action(
        &mut self,
        action: FileAction,
        smart: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if smart {
            if self.dialog != Some(crate::app::Dialog::AI) || self.dialog_busy {
                return;
            }
            // 智能操作显示的是打开时的选区。切换到传送或暂存前必须仍是同一批对象。
            let current = self.selected();
            if self.dialog_location.as_ref() != Some(&self.tab().pane().location)
                || self.dialog_selection.len() != current.len()
                || self
                    .dialog_selection
                    .iter()
                    .zip(&current)
                    .any(|(a, b)| a.key != b.key || a.identity != b.identity)
            {
                self.dialog_error = Some(self.t(
                    "选区已变化，请重新选择后再操作。",
                    "Selection changed. Select the items again.",
                ));
                cx.notify();
                return;
            }
            self.close_dialog(window, cx);
        }
        self.run_file_action(action, window, cx);
    }

    pub(super) fn selection_actions(&self, smart: bool, cx: &mut Context<Self>) -> AnyElement {
        self.render_selection_actions(smart, false, cx)
    }

    fn render_selection_actions(
        &self,
        smart: bool,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let info = self.tab().pane().selection_info();
        let axis = !smart
            && self.shell() == aether_core::skin_plugins::Shell::Transfer
            && self.tab().layout.current() == crate::state::pane_layout::PaneLayout::SideBySide;
        let button = |action, id: &'static str, label: String| {
            let id = if smart {
                SharedString::from(format!("smart-{id}"))
            } else {
                SharedString::from(id)
            };
            if compact {
                return crate::ui_test::probe(
                    id.clone(),
                    IconButton::new(
                        id,
                        icon(match action {
                            FileAction::CopyTo => "content_copy",
                            FileAction::MoveTo => "drive_file_move",
                            _ => "inventory_2",
                        }),
                        label,
                    )
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(self.dialog_busy || self.dialog.is_some() || !info.can_collect())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.run_selection_action(action, false, window, cx)
                    })),
                )
                .into_any_element();
            }
            crate::ui_test::probe(
                id.clone(),
                MaterialButton::new(id)
                    .button_size(if smart {
                        ButtonSize::Small
                    } else {
                        ButtonSize::ExtraSmall
                    })
                    .when(!smart, |button| {
                        button
                            .h(px(28.))
                            .max_h(px(36.))
                            .text_size(theme::text_size(12.))
                            .font_weight(theme::font_weight(FontWeight::NORMAL))
                            .text_color(theme::tokens().secondary)
                            .rounded(px(9.))
                            .px(px(7.))
                            .gap_1()
                            .icon(
                                icon(match action {
                                    FileAction::CopyTo => "content_copy",
                                    FileAction::MoveTo => "drive_file_move",
                                    _ => "inventory_2",
                                })
                                .size(theme::text_size(15.)),
                            )
                    })
                    .variant(if smart {
                        ButtonVariant::Tonal
                    } else {
                        ButtonVariant::Text
                    })
                    .disabled(
                        self.dialog_busy
                            || (!smart && self.dialog.is_some())
                            || !info.can_collect(),
                    )
                    .labeled(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.run_selection_action(action, smart, window, cx)
                    })),
            )
            .into_any_element()
        };
        div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap_1()
            .when(!axis, |row| {
                row.child(button(
                    FileAction::CopyTo,
                    "selection-copy",
                    self.t("复制到…", "Copy to…"),
                ))
            })
            .when(!axis && info.movable, |row| {
                row.child(button(
                    FileAction::MoveTo,
                    "selection-move",
                    self.t("移动到…", "Move to…"),
                ))
            })
            .child(button(
                FileAction::AddToTray,
                "selection-tray",
                self.t("加入暂存区…", "Add to tray…"),
            ))
            .into_any_element()
    }

    fn scene_undo(&self, cx: &mut Context<Self>) -> AnyElement {
        IconButton::new(
            "scene-undo",
            icon("undo"),
            self.t("撤销上次文件操作", "Undo last file operation"),
        )
        .disabled(self.undo_pending || self.dialog.is_some())
        .button_size(ButtonSize::ExtraSmall)
        .on_click(cx.listener(|this, _, _, cx| this.undo_latest_file_operation(cx)))
        .into_any_element()
    }

    fn selection_details(&self) -> AnyElement {
        use crate::state::{
            location_title,
            projection::{format_date, format_entry_size, kind_label},
        };
        let pane = self.tab().pane();
        let info = pane.selection_info();
        let single = match info.indices.as_slice() {
            [index] => pane.entries.get(*index),
            _ => None,
        };
        let tokens = self.inspector_tokens();
        let mut details = div().flex().flex_1().items_center().min_w_0().gap_3();
        let mut title = location_title(&pane.location);
        let mut subtitle = crate::app::location_display(&pane.location);
        if let Some(entry) = single {
            details = details.child(self.file_icon_element(entry, 42.));
            title = entry.display_name.clone();
            subtitle = [
                kind_label(entry),
                format_entry_size(entry),
                format_date(entry.modified),
            ]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("   ·   ");
        } else if info.indices.len() > 1 {
            let files = info.indices.len() - info.folders;
            title = self
                .t("已选 {n} 项", "{n} selected")
                .replace("{n}", &info.indices.len().to_string());
            let mut parts = Vec::new();
            if info.folders > 0 {
                parts.push(
                    self.t("{n} 个文件夹", "Folders: {n}")
                        .replace("{n}", &info.folders.to_string()),
                );
            }
            if files > 0 {
                parts.push(
                    self.t("{n} 个文件", "Files: {n}")
                        .replace("{n}", &files.to_string()),
                );
                if let Some(size) = info.file_bytes {
                    parts.push(
                        self.t("文件合计 {size}", "File total: {size}")
                            .replace("{size}", &crate::state::projection::format_size(Some(size))),
                    );
                }
            }
            subtitle = parts.join("   ·   ");
            details = details.child(icon("file_copy").size(px(32.)).color(tokens.secondary));
        } else {
            details = details.child(icon("folder_open").size(px(30.)).color(tokens.secondary));
        }
        details
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap_1()
                    .child(
                        div()
                            .truncate()
                            .text_color(tokens.text)
                            .text_size(theme::text_size(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_color(tokens.secondary)
                            .child(subtitle),
                    ),
            )
            .into_any_element()
    }

    pub fn render_status(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let pane = self.tab().pane();
        let info = pane.selection_info();
        let checked = pane.selection.selected.len();
        let state = &self.plugin_workbench;
        let workbench = state.commands_open || state.result_open;
        let panorama = !workbench && self.shell() == aether_core::skin_plugins::Shell::Panorama;
        let workset_actions = self.shell() == aether_core::skin_plugins::Shell::Workset
            && f32::from(window.viewport_size().height) >= 620.;
        let available = f32::from(window.viewport_size().width)
            - f32::from(self.geometry().sidebar_width)
            - if self.show_preview && !workbench {
                self.preview_panel_width()
            } else {
                0.
            };
        let compact = self.skin_ui.status_width.get().map_or_else(
            || {
                self.appearance.skin.ui.is_some()
                    || ((self.sidebar_shell() || panorama)
                        && available < f32::from(theme::text_size(820.)))
            },
            |width| width < f32::from(theme::text_size(820.)),
        );
        let text = div()
            .flex()
            .items_center()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .child(status_count(
                self.t("{count} 项", "{count} items"),
                pane.projected.indices.len(),
            ))
            .when(
                checked > 0 && !(panorama && info.indices.len() > 1),
                |row| {
                    let label = if compact {
                        self.t(" · 已选 {count}", " · {count} selected")
                    } else if info.folders == checked {
                        self.t(" · 已选 {count} 个文件夹", " · Selected folders: {count}")
                    } else if info.folders == 0 {
                        self.t(" · 已选 {count} 个文件", " · Selected files: {count}")
                    } else {
                        self.t(" · 已选择 {count} 项", " · {count} selected")
                    };
                    row.child(status_count(label, checked))
                },
            )
            .child(match &pane.loading {
                crate::state::LoadState::Loading => self.t(" · 正在读取", " · Loading"),
                crate::state::LoadState::Partial(_) => {
                    self.t(" · 部分内容不可用", " · Some items unavailable")
                }
                _ => String::new(),
            });
        let text = self
            .plugin_table_status()
            .map_or(text, |label| div().min_w_0().truncate().child(label));
        let running = self.services.tasks.active_count();
        div()
            .h(px(if panorama { 70. } else { 40. }))
            .flex_shrink_0()
            .px_4()
            .flex()
            .items_center()
            .justify_between()
            .text_size(theme::text_size(12.))
            .text_color(theme::tokens().secondary)
            .border_t_1()
            .border_color(theme::tokens().divider)
            .gap(px(8.))
            .when(
                self.shell() == aether_core::skin_plugins::Shell::Transfer,
                |bar| bar.bg(self.scene_tokens().panel),
            )
            .when(panorama, |bar| {
                bar.bg(self.inspector_tokens().block)
                    .text_color(self.inspector_tokens().secondary)
                    .child(self.selection_details())
            })
            .child(crate::ui_test::probe(
                "status-summary",
                text.when(compact, |d| d.flex_shrink_0()),
            ))
            .when(
                !workbench && !workset_actions && (info.can_collect() || panorama),
                |bar| bar.child(self.render_selection_actions(false, compact, cx)),
            )
            .when(panorama && checked > 0, |bar| {
                bar.child(crate::ui_test::probe(
                    "panorama-clear",
                    IconButton::new(
                        "panorama-clear",
                        icon("close"),
                        self.t("取消选择", "Clear selection"),
                    )
                    .button_size(ButtonSize::ExtraSmall)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.run_file_action(FileAction::DeselectAll, window, cx)
                    })),
                ))
            })
            .when(panorama, |bar| bar.child(self.scene_undo(cx)))
            .when(self.settings.bool("enableDevTools"), |d| {
                let label = self
                    .t(
                        "已载入 {entries} 项 · 活跃任务 {tasks} · 窗口 {windows}",
                        "Loaded: {entries} · Active tasks: {tasks} · Windows: {windows}",
                    )
                    .replace("{entries}", &pane.entries.len().to_string())
                    .replace("{tasks}", &running.to_string())
                    .replace("{windows}", &cx.windows().len().to_string());
                d.child(crate::ui_test::probe(
                    "performance-status",
                    div().min_w_0().truncate().child(label),
                ))
            })
            .when(running > 0 && !self.settings.bool("enableDevTools"), |d| {
                d.child(
                    MaterialTooltip::plain(
                        "status-task-tooltip",
                        self.t("{count} 个任务进行中", "{count} tasks running")
                            .replace("{count}", &running.to_string()),
                    )
                    .trigger(crate::ui_test::probe(
                        "status-task",
                        div()
                            .flex()
                            .flex_shrink_0()
                            .gap_2()
                            .items_center()
                            .child(icon("sync").size(px(14.)))
                            .child(if compact {
                                running.to_string()
                            } else {
                                self.t("{count} 个任务进行中", "{count} tasks running")
                                    .replace("{count}", &running.to_string())
                            }),
                    )),
                )
            })
            .map(|bar| crate::ui_test::probe("status-bar", bar))
            .into_any_element()
    }
}
