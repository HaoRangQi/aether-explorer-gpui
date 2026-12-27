use super::*;

impl Explorer {
    pub(crate) fn render_file_trays(&self, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.file_trays;
        let collecting = state.collecting.as_ref().map(Vec::len);
        let busy = self.dialog_busy;
        if state.first_collection() {
            return div()
                .flex().flex_col().gap_3()
                .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" { this.close_dialog(window,cx); cx.stop_propagation(); }
                }))
                .child(self.t("先把文件和文件夹放在一起，原件留在原处。到了目标目录，再打开暂存区复制或移动。", "Collect files and folders without moving them. Open the tray at your destination to copy or move them."))
                .child(div().flex().flex_col().gap_2().rounded(px(16.)).p_3().bg(color(ColorRole::SURFACE_CONTAINER))
                    .children(self.dialog_selection.iter().take(3).map(|entry| {
                        div().flex().items_center().gap_2()
                            .child(icon(if entry.is_dir {"folder"} else {"description"}).size(px(18.)))
                            .child(div().flex_1().truncate().child(entry.path.file_name().unwrap_or(entry.path.as_os_str()).to_string_lossy().into_owned()))
                    }))
                    .when(self.dialog_selection.len() > 3, |d| d.child(self.t("另有 {count} 项", "And {count} more").replace("{count}", &(self.dialog_selection.len()-3).to_string()))))
                .child(crate::ui_test::probe("tray-name", TextField::new("tray-name", &self.form["tray-name"]).outlined().w_full().disabled(busy)
                    .label(self.t("暂存区名称（留空使用“我的暂存区”）", "Tray name (defaults to My tray)"))))
                .into_any_element();
        }
        let left = div()
            .id("tray-list")
            .w(px(164.))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_1()
            .when(state.trays.is_empty(), |list| {
                list.child(
                    div()
                        .p_3()
                        .text_size(px(13.))
                        .child(self.t("还没有暂存区", "No file trays yet")),
                )
            })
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
                                .disabled(busy || state.loading)
                                .on_change(cx.listener(move |this, checked, _, cx| {
                                    if *checked == CheckboxState::Checked {
                                        this.file_trays.selected.insert(checked_id.clone());
                                    } else {
                                        this.file_trays.selected.remove(&checked_id);
                                    }
                                    this.file_trays.focused = Some(checked_id.clone());
                                    this.file_trays.destructive = None;
                                    this.file_trays.renaming = false;
                                    cx.notify();
                                })),
                        ))
                    })
                    .child(crate::ui_test::probe(
                        ("tray-focus", index),
                        MaterialButton::new(("tray-focus", index))
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::Small)
                            .disabled(busy)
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
                                this.file_trays.focused = Some(id.clone());
                                this.file_trays.destructive = None;
                                this.file_trays.renaming = false;
                                cx.notify();
                            })),
                    ))
            }));
        let mut right = div().flex_1().min_w_0().h_full().flex().flex_col().gap_2();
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
                            .child(tray.name.clone()),
                    )
                    .child(crate::ui_test::probe(
                        "tray-rename",
                        IconButton::new(
                            "tray-rename",
                            icon("edit"),
                            self.t("重命名暂存区", "Rename tray"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(busy)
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
                        .disabled(busy || tray.items.is_empty())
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
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.file_trays.destructive = Some(true);
                            cx.notify();
                        })),
                    )),
            );
            right = right.child(
                div()
                    .id("tray-items")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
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
                                .disabled(busy)
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        this.remove_tray_item(id.clone(), window, cx)
                                    },
                                )),
                            ))
                    })),
            );
        }
        div().flex().flex_col().gap_3()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" { this.close_dialog(window,cx);cx.stop_propagation(); }
            }))
            .child(div().text_size(px(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(if let Some(count)=collecting {
                format!("{} {count} {}", self.t("已选", "Selected"),self.t("项，选择一个区后加入；不会复制或移动原件。", "items. Choose a tray to add references; originals stay in place."))
            } else if state.collected {
                self.t("已暂存，原件仍在原处。在目标目录打开暂存区，即可复制或移动。", "Saved to the tray. Originals are unchanged. Open the tray at your destination to copy or move them.")
            } else { self.t("勾选多个区可统一传送。移出、清空或删除区均不删除原文件。", "Select trays to transfer together. Removing references never deletes originals.") }))
            .child(div().flex().gap_2().items_center()
                .child(div().flex_1().min_w_0().child(crate::ui_test::probe("tray-name",TextField::new("tray-name", &self.form["tray-name"]).outlined().w_full().disabled(busy)
                    .label(if state.renaming {self.t("暂存区新名称", "New tray name")}else{self.t("新建暂存区", "New file tray")}))))
                .child(crate::ui_test::probe("tray-save-name",MaterialButton::new("tray-save-name").variant(ButtonVariant::Tonal).flex_shrink_0().disabled(busy)
                    .child(if state.renaming {self.t("保存", "Save")}else{self.t("新建", "Create")})
                    .on_click(cx.listener(|this,_,window,cx|this.save_file_tray_name(window,cx))))))
            .child(div().flex().gap_3().h(px(232.)).min_h_0().child(left).child(right))
            .when_some(state.destructive, |body,delete|body.child(div().flex().items_center().gap_2().rounded(px(10.)).p_2().bg(color(ColorRole::ERROR_CONTAINER))
                .child(div().flex_1().text_size(px(12.)).child(if delete {self.t("删除此区及其引用？原文件会保留。", "Delete this tray and its references? Originals are kept.")}else{self.t("清空此区的引用？原文件会保留。", "Clear this tray? Originals are kept.")}))
                .child(crate::ui_test::probe("tray-confirm-clear",MaterialButton::new("tray-confirm-clear").variant(ButtonVariant::Text).disabled(busy).child(self.t("确认", "Confirm"))
                    .on_click(cx.listener(|this,_,window,cx|this.confirm_clear_tray(window,cx)))))))
            .when(collecting.is_none(), |body|body.child(div().flex().flex_col().gap_1().text_size(px(12.))
                .child(format!("{} {} · {} {}",state.selected.len(),self.t("个区", "trays"),state.unique_count(),self.t("项（跨区重复只处理一次）", "items (duplicates handled once)")))
                .child(div().truncate().text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(state.target.as_ref().map(|path|format!("{} {} · {}",self.t("目标：", "To:"),path.file_name().unwrap_or(path.as_os_str()).to_string_lossy(),path.display())).unwrap_or_else(||self.t("请在本地目标目录打开暂存区", "Open trays from a local destination folder"))))))
            .when(state.loading,|body|body.child(div().text_size(px(12.)).child(self.t("正在核对引用…", "Checking references…"))))
            .when(state.items().iter().any(|item| state.issues.contains_key(&item.id)), |body|body.child(div().text_size(px(12.)).text_color(color(ColorRole::ERROR)).child(self.t("所选区有不可用或已变化的引用，请查看标记区中的原因，移出后可继续。", "Some selected references are unavailable or changed. Open the marked tray for details and remove them to continue."))))
            .into_any_element()
    }
}
