use super::*;
use crate::state::transfer_target::{
    TargetCandidate, TargetOrigin, TransferDraft, directory_names, resolve_path,
};
use aether_core::ConflictStrategy;

impl Explorer {
    fn transfer_direction(
        &self,
        draft: &TransferDraft,
        target: &TargetCandidate,
    ) -> impl IntoElement {
        let (source, destination) = match draft.source_directory.as_deref() {
            Some(path) => directory_names(path, &target.path),
            None => (
                self.t("多个来源", "Multiple folders"),
                target
                    .path
                    .file_name()
                    .unwrap_or(target.path.as_os_str())
                    .to_string_lossy()
                    .into_owned(),
            ),
        };
        let endpoint = |slot, name: String| match slot {
            Some(slot) => format!(
                "{}{}",
                self.pane_label(slot),
                self.t("「{name}」", " “{name}”").replace("{name}", &name)
            ),
            None => name,
        };
        let from = endpoint(draft.source_slot, source);
        let to = endpoint(
            match target.origin {
                TargetOrigin::Pane(slot) => Some(slot),
                _ => None,
            },
            destination,
        );
        div()
            .id("transfer-direction")
            .role(accesskit::Role::Group)
            .aria_label(format!("{from} → {to}"))
            .flex()
            .items_center()
            .min_w_0()
            .gap_2()
            .text_size(px(15.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_ellipsis_middle()
                    .child(from),
            )
            .child(div().flex_shrink_0().child("→"))
            .child(div().min_w_0().truncate().text_ellipsis_middle().child(to))
    }

    pub(crate) fn transfer_target_title(&self, action: bool) -> String {
        let Some(draft) = self.transfer_target.draft.as_ref() else {
            return String::new();
        };
        let verb = if draft.moving {
            self.t("移动", "Move")
        } else {
            self.t("复制", "Copy")
        };
        if action {
            format!("{verb} {} {}", draft.sources.len(), self.t("项", "items"))
        } else {
            format!("{verb}{}", self.t("到…", " to…"))
        }
    }

    pub(crate) fn render_transfer_target(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(draft) = self.transfer_target.draft.as_ref() else {
            return div().into_any_element();
        };
        let filtered = draft.filtered();
        let has_path = resolve_path(&draft.query, &self.paths.home).is_some();
        let selected = draft.target.as_ref().map(|target| &target.path);
        let mut body = div()
            .id("transfer-target-body")
            .flex()
            .flex_col()
            .gap_2()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.close_dialog(window, cx);
                    cx.stop_propagation();
                } else if this.form["transfer-target"]
                    .focus_handle(cx)
                    .is_focused(window)
                    && matches!(event.keystroke.key.as_str(), "up" | "down")
                {
                    if let Some(draft) = this.transfer_target.draft.as_mut() {
                        let count = draft.filtered().len();
                        if count > 0 {
                            draft.highlighted = if event.keystroke.key == "down" {
                                (draft.highlighted + 1) % count
                            } else {
                                (draft.highlighted + count - 1) % count
                            };
                        }
                    }
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .when_some(draft.target.as_ref(), |body, target| {
                body.child(self.transfer_direction(draft, target))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!(
                                "{} {}",
                                draft.sources.len(),
                                self.t("个已选项目", "selected items")
                            )),
                    )
                    .child(
                        MaterialButton::new("transfer-sources-toggle")
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::Small)
                            .labeled(if draft.expanded {
                                self.t("收起路径", "Hide paths")
                            } else {
                                self.t("完整路径", "Show paths")
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(draft) = this.transfer_target.draft.as_mut() {
                                    draft.expanded = !draft.expanded;
                                }
                                cx.notify();
                            }))
                            .map(|button| crate::ui_test::probe("transfer-sources-toggle", button)),
                    ),
            )
            .when(draft.expanded, |body| {
                body.child(
                    div()
                        .id("transfer-sources")
                        .max_h(px(100.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .text_size(px(12.))
                        .when_some(selected, |body, target| {
                            let label = format!("{} · {}", self.t("目标", "To"), target.display());
                            body.child(
                                div()
                                    .id("transfer-destination-path")
                                    .role(accesskit::Role::Label)
                                    .aria_label(label.clone())
                                    .flex_none()
                                    .w_full()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(label),
                            )
                        })
                        .children(draft.sources.iter().enumerate().map(|(index, (path, _))| {
                            let label = format!("{} · {}", self.t("来源", "From"), path.display());
                            div()
                                .id(("transfer-source-path", index))
                                .role(accesskit::Role::Label)
                                .aria_label(label.clone())
                                .flex_none()
                                .w_full()
                                .child(label)
                        })),
                )
            })
            .child(crate::ui_test::probe(
                "transfer-target-input",
                TextField::new("transfer-target-input", &self.form["transfer-target"])
                    .label(self.t(
                        "筛选目录或输入路径（可选）",
                        "Filter folders or enter a path (optional)",
                    ))
                    .outlined()
                    .w_full()
                    .disabled(draft.creating)
                    .supporting_text(self.t(
                        "筛选最近、收藏与已打开目录；支持 ~/ 路径",
                        "Filters recent, favorite and open folders; supports ~/ paths",
                    )),
            ));
        let candidates = div()
            .id("transfer-candidates")
            .max_h(px(156.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_1()
            .children(filtered.iter().enumerate().map(|(position, index)| {
                let candidate = draft.candidates[*index].clone();
                let chosen = selected == Some(&candidate.path);
                let heading = candidate
                    .path
                    .file_name()
                    .unwrap_or(candidate.path.as_os_str())
                    .to_string_lossy()
                    .into_owned();
                let parent = candidate
                    .path
                    .parent()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default();
                let group = if candidate.historical_identity_missing {
                    self.t("最近 · 待确认", "Recent · verify")
                } else {
                    match candidate.origin {
                        TargetOrigin::Pane(slot) => self.pane_label(slot),
                        TargetOrigin::Recent => self.t("最近目标", "Recent"),
                        TargetOrigin::Favorite => self.t("收藏目录", "Favorites"),
                        TargetOrigin::Open => self.t("已打开", "Open"),
                        TargetOrigin::Explicit => self.t("指定目录", "Chosen folder"),
                    }
                };
                crate::ui_test::probe(
                    ("transfer-candidate", *index),
                    MaterialButton::new(("transfer-candidate", *index))
                        .variant(if chosen || position == draft.highlighted {
                            ButtonVariant::Tonal
                        } else {
                            ButtonVariant::Text
                        })
                        .w_full()
                        .disabled(draft.creating)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .w_full()
                                .min_w_0()
                                .child(icon("folder_open").size(px(20.)))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .child(div().text_size(px(13.)).truncate().child(heading))
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                                .truncate()
                                                .child(parent),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                        .child(group),
                                ),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.choose_transfer_target(candidate.clone(), cx)
                        })),
                )
            }));
        body = body
            .child(candidates)
            .when(draft.loading, |body| {
                body.child(
                    div()
                        .text_size(px(12.))
                        .child(self.t("正在读取常用位置…", "Loading destinations…")),
                )
            })
            .when(filtered.is_empty() && !draft.loading && !has_path, |body| {
                body.child(
                    div()
                        .text_size(px(12.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t(
                            "没有匹配的已知目录，可输入路径或选择其他位置。",
                            "No known folder matches. Enter a path or browse.",
                        )),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        MaterialButton::new("transfer-browse")
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::Small)
                            .disabled(draft.creating)
                            .icon(icon("folder_open"))
                            .child(self.t("其他位置…", "Other location…"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.browse_transfer_target(window, cx)
                            }))
                            .map(|button| crate::ui_test::probe("transfer-browse", button)),
                    )
                    .when(has_path, |row| {
                        row.child(
                            MaterialButton::new("transfer-use-path")
                                .variant(ButtonVariant::Tonal)
                                .button_size(ButtonSize::Small)
                                .disabled(draft.creating)
                                .child(self.t("检查此路径", "Check path"))
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.transfer_target_enter(cx)),
                                )
                                .map(|button| crate::ui_test::probe("transfer-use-path", button)),
                        )
                    }),
            );
        if let Some(target) = &draft.target {
            let identity_known = target.identity.is_some();
            body = body.child(
                div()
                    .p_3()
                    .rounded(px(12.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(self.t("目标文件夹", "Destination")),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .text_ellipsis_middle()
                            .child(target.path.display().to_string()),
                    )
                    .when(target.historical_identity_missing, |body| body.child(
                        div().text_size(px(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(self.t("此历史记录没有目录身份。请核对路径；本次确认将使用当前位置的文件夹。", "This history entry has no folder identity. Verify the path; confirming uses the folder currently at this location."))
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div().flex_1().min_w_0().child(crate::ui_test::probe(
                                    "transfer-folder-input",
                                    TextField::new(
                                        "transfer-folder-input",
                                        &self.form["transfer-folder"],
                                    )
                                    .label(self.t("新建子文件夹", "New subfolder"))
                                    .outlined()
                                    .density(TextFieldDensity::Compact)
                                    .w_full()
                                    .disabled(draft.creating || !identity_known),
                                )),
                            )
                            .child(
                                MaterialButton::new("transfer-create-folder")
                                    .variant(ButtonVariant::Text)
                                    .button_size(ButtonSize::Small)
                                    .disabled(self.dialog_busy || draft.creating || !identity_known)
                                    .child(self.t("新建", "Create"))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.create_transfer_folder(cx)
                                        }),
                                    )
                                    .map(|button| {
                                        crate::ui_test::probe("transfer-create-folder", button)
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(self.t(
                                "创建后取消传送，也会保留新文件夹。",
                                "A created folder is kept if you cancel the transfer.",
                            )),
                    ),
            );
        }
        // 保留已出现的策略选择，重预检时不能移除当前键盘焦点所在的按钮。
        if draft.conflicts_seen
            || self.operation_conflict
            || self.operation_plan.as_ref().is_some_and(|plan| {
                plan.items().iter().any(|item| {
                    item.destination_identity.is_some() && item.source != item.destination
                })
            })
        {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.t("本批同名项目的处理", "Name conflicts in this batch"))
                    .child(
                        div().flex().flex_wrap().gap_2().children(
                            [
                                (ConflictStrategy::Abort, "停止并提示", "Stop"),
                                (ConflictStrategy::KeepBoth, "保留两者", "Keep both"),
                                (ConflictStrategy::Skip, "跳过", "Skip"),
                                (ConflictStrategy::Replace, "替换", "Replace"),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(index, (strategy, zh, en))| {
                                MaterialButton::new(("target-conflict", index))
                                    .variant(if self.conflict == strategy {
                                        ButtonVariant::Tonal
                                    } else {
                                        ButtonVariant::Outlined
                                    })
                                    .button_size(ButtonSize::Small)
                                    .aria_selected(self.conflict == strategy)
                                    .accessibility_label(self.t(zh, en))
                                    .child(self.t(zh, en))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.conflict = strategy;
                                        if let Some(target) = this
                                            .transfer_target
                                            .draft
                                            .as_ref()
                                            .and_then(|draft| draft.target.clone())
                                        {
                                            this.choose_transfer_target(target, cx);
                                        }
                                    }))
                                    .map(|button| {
                                        crate::ui_test::probe(("target-conflict", index), button)
                                    })
                            }),
                        ),
                    )
                    .child(div().text_size(px(12.)).text_color(color(if self.conflict == ConflictStrategy::Replace {ColorRole::ERROR} else {ColorRole::ON_SURFACE_VARIANT}))
                        .child(match self.conflict {
                            ConflictStrategy::Abort => self.t("还没有写入。选“保留两者”可为传入的同名项目自动改名。", "Nothing has been written. Keep both renames incoming items that share a name."),
                            ConflictStrategy::Skip => self.t("同名项目不处理，继续传送其他项目。", "Leave conflicting items untouched and transfer the rest."),
                            ConflictStrategy::KeepBoth => self.t("目标里的原件保留，传入的同名项目自动改名。", "Keep existing items and rename incoming items that share a name."),
                            ConflictStrategy::Replace => self.t("将覆盖目标里的同名项目，无法撤销。", "This overwrites matching items at the destination and cannot be undone."),
                        }
                        ),
                    ),
            );
        }
        if self
            .operation_plan
            .as_ref()
            .is_some_and(|plan| plan.requires_large_batch_confirmation)
        {
            body = body.child(div().text_color(color(ColorRole::ERROR)).child(self.t(
                "超过 5,000 项，请核对来源和目标后确认。",
                "More than 5,000 items. Review sources and destination before confirming.",
            )));
        }
        body.into_any_element()
    }
}
