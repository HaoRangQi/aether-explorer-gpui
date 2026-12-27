use super::*;

impl Explorer {
    fn tray_sources(&self, compact: bool) -> AnyElement {
        let entries = &self.dialog_selection;
        let limit = if compact { 1 } else { 3 };
        let secondary = color(ColorRole::ON_SURFACE_VARIANT);
        let mut list = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .rounded(px(14.))
            .px_3()
            .py_1()
            .bg(color(ColorRole::SURFACE_CONTAINER));
        for (index, entry) in entries.iter().take(limit).enumerate() {
            let source = entry.path.parent().map(|path| {
                path.file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy()
                    .into_owned()
            });
            let detail = if entry.is_dir {
                self.t("文件夹", "Folder")
            } else {
                crate::state::projection::format_size(entry.size_bytes)
            };
            let item = div()
                .flex()
                .items_center()
                .gap_3()
                .py_2()
                .min_w_0()
                .when(index > 0, |row| {
                    row.border_t_1()
                        .border_color(crate::theme::tokens().divider)
                })
                .child(self.file_icon_element(entry, 26.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .truncate()
                                .font_weight(FontWeight::MEDIUM)
                                .child(entry.display_name.clone()),
                        )
                        .when_some(source, |row, name| {
                            row.child(
                                div()
                                    .truncate()
                                    .text_size(px(12.))
                                    .text_color(secondary)
                                    .child(
                                        self.t("来自 {folder}", "From {folder}")
                                            .replace("{folder}", &name),
                                    ),
                            )
                        }),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(12.))
                        .text_color(secondary)
                        .child(detail),
                );
            list = list.child(crate::ui_test::probe(("tray-source", index), item));
        }
        if entries.len() > limit {
            list = list.child(
                div().pb_1().text_size(px(12.)).text_color(secondary).child(
                    self.t("另有 {count} 项", "And {count} more")
                        .replace("{count}", &(entries.len() - limit).to_string()),
                ),
            );
        }
        list.into_any_element()
    }

    pub(crate) fn render_file_trays(&self, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.file_trays;
        let collecting = state.collecting.as_ref().map(Vec::len);
        let busy = self.dialog_busy;
        let editing = busy || state.loading || state.editing();
        if state.collected {
            let name = state
                .focused_tray()
                .map(|tray| tray.name.clone())
                .unwrap_or_default();
            return div().flex().flex_col().gap_3()
                .child(div().flex().gap_2().items_center()
                    .child(icon("check_circle").color(color(ColorRole::PRIMARY)))
                    .child(div().flex_1().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(name)))
                .child(div().text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t(
                    "原件仍在原处。到目标目录打开暂存区，再选择复制或移动。",
                    "Originals are unchanged. Open the tray at your destination to copy or move them.",
                ))).into_any_element();
        }
        if state.first_collection() {
            let name = TextField::new("tray-name", &self.form["tray-name"])
                .outlined()
                .w_full()
                .disabled(busy)
                .leading_icon(icon("inventory_2"))
                .label(self.t("新暂存区名称（可选）", "New tray name (optional)"))
                .float_label(true)
                .placeholder(self.t("我的暂存区", "My tray"));
            return div().flex().flex_col().gap_4()
                .child(self.tray_sources(false))
                .child(crate::ui_test::probe("tray-name", name))
                .child(div().flex().items_center().gap_2().text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(icon("info").size(px(16.)))
                    .child(div().flex_1().child(self.t("原件留在原处。到目标文件夹打开暂存区，再复制或移动。", "Originals stay in place. Open the tray in the destination folder to copy or move them."))))
                .into_any_element();
        }
        let left = div()
            .id("tray-list")
            .size_full()
            .pr(px(10.))
            .overflow_y_scroll()
            .track_scroll(&state.list_scroll)
            .flex()
            .flex_col()
            .gap_1()
            .children(state.trays.iter().enumerate().map(|(index, tray)| {
                let id = tray.id.clone();
                let checked_id = id.clone();
                let focused = state.focused.as_ref() == Some(&id);
                let invalid = tray
                    .items
                    .iter()
                    .filter(|item| state.issues.contains_key(&item.id))
                    .count();
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .min_w_0()
                    .rounded(px(10.))
                    .bg(color(if focused {
                        ColorRole::SECONDARY_CONTAINER
                    } else {
                        ColorRole::SURFACE_CONTAINER_LOW
                    }))
                    .when(collecting.is_none(), |row| {
                        row.child(crate::ui_test::probe(
                            ("tray-check", index),
                            MaterialCheckbox::new(("tray-check", index), tray.name.clone())
                                .checked(state.selected.contains(&id))
                                .disabled(editing)
                                .on_change(cx.listener(move |this, checked, _, cx| {
                                    if *checked == CheckboxState::Checked {
                                        this.file_trays.selected.insert(checked_id.clone());
                                    } else {
                                        this.file_trays.selected.remove(&checked_id);
                                    }
                                    this.file_trays.focus_tray(checked_id.clone());
                                    cx.notify();
                                })),
                        ))
                    })
                    .child(crate::ui_test::probe(
                        ("tray-focus", index),
                        MaterialButton::new(("tray-focus", index))
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::Small)
                            .disabled(editing)
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .child(div().truncate().child(tray.name.clone()))
                                    .child(div().text_size(px(11.)).child(format!(
                                        "{} {}",
                                        tray.items.len(),
                                        self.t("项", "items")
                                    )))
                                    .when(invalid > 0, |row| {
                                        row.child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(color(ColorRole::ERROR))
                                                .child(format!(
                                                    "{invalid} {}",
                                                    self.t("项需处理", "need attention")
                                                )),
                                        )
                                    }),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.file_trays.focus_tray(id.clone());
                                cx.notify();
                            })),
                    ))
            }));
        let left = div()
            .relative()
            .w(px(174.))
            .flex_shrink_0()
            .h_full()
            .child(left)
            .child(crate::views::scrollbars::always(
                Scrollbar::vertical(&state.list_scroll).id("tray-list-scroll"),
                "tray-list-gutter",
            ));
        let mut right = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap_2()
            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
            .rounded(px(14.))
            .px_3()
            .py_2();
        if let Some(tray) = state.focused_tray() {
            right = right.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_1()
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.t("暂存内容", "Contents")),
                    )
                    .child(crate::ui_test::probe(
                        "tray-rename",
                        IconButton::new(
                            "tray-rename",
                            icon("edit"),
                            self.t("重命名暂存区", "Rename tray"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(editing)
                        .on_click(
                            cx.listener(|this, _, window, cx| this.edit_file_tray_name(window, cx)),
                        ),
                    ))
                    .child(crate::ui_test::probe(
                        "tray-clear",
                        IconButton::new(
                            "tray-clear",
                            icon("clear_all"),
                            self.t("清空暂存区", "Clear tray"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(editing || tray.items.is_empty())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.file_trays.destructive = Some(false);
                            cx.notify();
                        })),
                    ))
                    .child(crate::ui_test::probe(
                        "tray-delete",
                        IconButton::new(
                            "tray-delete",
                            icon("delete_outline"),
                            self.t("删除暂存区", "Delete tray"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(editing)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.file_trays.destructive = Some(true);
                            cx.notify();
                        })),
                    )),
            );
            let items = div()
                .id("tray-items")
                .size_full()
                .pr(px(10.))
                .overflow_y_scroll()
                .track_scroll(&state.items_scroll)
                .flex()
                .flex_col()
                .gap_1()
                .when(tray.items.is_empty(), |list| {
                    list.child(div().py_4().text_size(px(13.)).child(self.t(
                        "在文件列表选中项目，再选择“加入暂存区…”",
                        "Select files, then choose Add to file tray…",
                    )))
                })
                .children(tray.items.iter().enumerate().map(|(index, item)| {
                    let id = item.id.clone();
                    let path = crate::app::location_display(&item.location);
                    let name = crate::state::location_title(&item.location);
                    let parent = item
                        .location
                        .local_path()
                        .ok()
                        .and_then(|path| path.parent())
                        .map(|path| {
                            path.file_name()
                                .unwrap_or(path.as_os_str())
                                .to_string_lossy()
                                .into_owned()
                        })
                        .unwrap_or_default();
                    let issue = state.issues.get(&id);
                    div()
                        .flex()
                        .flex_shrink_0()
                        .items_start()
                        .gap_1()
                        .min_w_0()
                        .py_1()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .text_size(px(12.))
                                .child(
                                    MaterialTooltip::plain(("tray-path", index), path).trigger(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .min_w_0()
                                            .child(
                                                div()
                                                    .truncate()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .child(name),
                                            )
                                            .child(
                                                div()
                                                    .truncate()
                                                    .text_color(color(
                                                        ColorRole::ON_SURFACE_VARIANT,
                                                    ))
                                                    .child(parent),
                                            ),
                                    ),
                                )
                                .when_some(issue, |row, issue| {
                                    row.child(
                                        div()
                                            .text_color(color(ColorRole::ERROR))
                                            .child(issue.clone()),
                                    )
                                }),
                        )
                        .child(crate::ui_test::probe(
                            ("tray-remove", index),
                            IconButton::new(
                                ("tray-remove", index),
                                icon("close"),
                                self.t("移出暂存区", "Remove reference"),
                            )
                            .button_size(ButtonSize::ExtraSmall)
                            .disabled(editing)
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.remove_tray_item(id.clone(), window, cx)
                                },
                            )),
                        ))
                }));
            right = right.child(div().relative().flex_1().min_h_0().child(items).child(
                crate::views::scrollbars::always(
                    Scrollbar::vertical(&state.items_scroll).id("tray-items-scroll"),
                    "tray-items-gutter",
                ),
            ));
        }
        let instruction = if let Some(count) = collecting {
            self.t(
                "选择暂存区，加入 {count} 项。原件不会移动。",
                "Choose a tray for {count} items. Originals stay in place.",
            )
            .replace("{count}", &count.to_string())
        } else if state.trays.is_empty() {
            self.t(
                "先选中文件，再点“加入暂存区…”。",
                "Select files, then choose Add to tray…",
            )
        } else {
            self.t("勾选要传送的暂存区", "Select trays to transfer")
        };
        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(instruction),
            )
            .when(!state.creating && !state.renaming, |row| {
                row.child(crate::ui_test::probe(
                    "tray-new",
                    MaterialButton::new("tray-new")
                        .variant(ButtonVariant::Text)
                        .button_size(ButtonSize::Small)
                        .icon(icon("add"))
                        .disabled(editing)
                        .labeled(self.t("新建暂存区", "New file tray"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.file_trays.creating = true;
                            this.form["tray-name"]
                                .update(cx, |input, cx| input.set_value("", window, cx));
                            this.form["tray-name"].focus_handle(cx).focus(window, cx);
                            cx.notify();
                        })),
                ))
            });
        let compact =
            state.trays.len() <= 2 && state.focused_tray().is_none_or(|t| t.items.len() <= 2);
        let mut body = div()
            .flex()
            .flex_col()
            .gap_3()
            .when(collecting.is_some() && !editing, |body| {
                body.child(self.tray_sources(true))
            })
            .child(header);
        if state.renaming || state.creating {
            body = body.child(self.tray_name_editor(cx));
        }
        if !state.trays.is_empty() {
            body = body.child(
                div()
                    .flex()
                    .gap_2()
                    .h(px(if compact { 166. } else { 232. }))
                    .min_h_0()
                    .child(left)
                    .child(right),
            );
        }
        if let Some(delete) = state.destructive {
            body = body.child(self.tray_clear_confirmation(delete, cx));
        }
        if collecting.is_none() && !state.trays.is_empty() {
            let target = state
                .target
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| {
                    self.t(
                        "请在本地目标目录打开暂存区",
                        "Open trays from a local destination folder",
                    )
                });
            let count = format!(
                "{} {} · {} {}",
                state.selected.len(),
                self.t("个区", "trays"),
                state.unique_count(),
                self.t("项", "items")
            );
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_t_1()
                    .border_color(color(ColorRole::OUTLINE_VARIANT))
                    .pt_3()
                    .child(icon("folder_open").size(px(18.)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis_start()
                            .child(target),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(count),
                    ),
            );
        }
        if state.loading {
            body = body.child(
                div()
                    .text_size(px(12.))
                    .child(self.t("正在核对引用…", "Checking references…")),
            );
        } else if collecting.is_none()
            && state
                .items()
                .iter()
                .any(|item| state.issues.contains_key(&item.id))
        {
            body = body.child(div().text_size(px(12.)).text_color(color(ColorRole::ERROR)).child(self.t(
                "所选区有不可用或已变化的引用，请查看标记区中的原因，移出后可继续。",
                "Some selected references are unavailable or changed. Open the marked tray for details and remove them to continue.",
            )));
        }
        body.into_any_element()
    }

    fn tray_name_editor(&self, cx: &mut Context<Self>) -> Div {
        let (label, action) = if self.file_trays.renaming {
            (
                self.t("暂存区新名称", "New tray name"),
                self.t("保存", "Save"),
            )
        } else {
            (
                self.t("新建暂存区", "New file tray"),
                self.t("新建", "Create"),
            )
        };
        let input = TextField::new("tray-name", &self.form["tray-name"])
            .outlined()
            .w_full()
            .disabled(self.dialog_busy)
            .label(label);
        let save = MaterialButton::new("tray-save-name")
            .variant(ButtonVariant::Tonal)
            .flex_shrink_0()
            .disabled(self.dialog_busy)
            .labeled(action)
            .on_click(cx.listener(|this, _, window, cx| this.save_file_tray_name(window, cx)));
        let cancel = IconButton::new("tray-cancel-name", icon("close"), self.t("取消", "Cancel"))
            .disabled(self.dialog_busy)
            .on_click(cx.listener(|this, _, window, cx| {
                this.file_trays.creating = false;
                this.file_trays.renaming = false;
                this.tray_focus.focus(window, cx);
                this.dialog_error = None;
                cx.notify();
            }));
        div()
            .flex()
            .gap_2()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(crate::ui_test::probe("tray-name", input)),
            )
            .child(crate::ui_test::probe("tray-save-name", save))
            .child(cancel)
    }

    fn tray_clear_confirmation(&self, delete: bool, cx: &mut Context<Self>) -> Div {
        let message = if delete {
            self.t(
                "删除此区及其引用？原文件会保留。",
                "Delete this tray and its references? Originals are kept.",
            )
        } else {
            self.t(
                "清空此区的引用？原文件会保留。",
                "Clear this tray? Originals are kept.",
            )
        };
        let cancel = MaterialButton::new("tray-cancel-clear")
            .variant(ButtonVariant::Text)
            .disabled(self.dialog_busy)
            .labeled(self.t("取消", "Cancel"))
            .on_click(cx.listener(|this, _, window, cx| {
                this.file_trays.destructive = None;
                this.tray_focus.focus(window, cx);
                this.dialog_error = None;
                cx.notify();
            }));
        let confirm = MaterialButton::new("tray-confirm-clear")
            .variant(ButtonVariant::Text)
            .disabled(self.dialog_busy)
            .labeled(self.t("确认", "Confirm"))
            .on_click(cx.listener(|this, _, window, cx| this.confirm_clear_tray(window, cx)));
        div()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(10.))
            .p_2()
            .bg(color(ColorRole::ERROR_CONTAINER))
            .child(div().flex_1().text_size(px(12.)).child(message))
            .child(cancel)
            .child(crate::ui_test::probe("tray-confirm-clear", confirm))
    }
}
