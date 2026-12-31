use super::*;
use crate::state::transfer_target::TransferImpact;
use aether_core::ConflictStrategy;
use std::path::Path;

fn path_summary(label: String, path: &Path, symbol: &str) -> Div {
    div()
        .flex()
        .items_start()
        .gap_3()
        .min_w_0()
        .child(icon(symbol).size(px(24.)).color(color(ColorRole::PRIMARY)))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .truncate()
                        .child(
                            path.file_name()
                                .unwrap_or(path.as_os_str())
                                .to_string_lossy()
                                .into_owned(),
                        ),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .truncate()
                        .text_ellipsis_middle()
                        .child(
                            path.parent()
                                .map(|parent| parent.display().to_string())
                                .unwrap_or_default(),
                        ),
                ),
        )
}

impl Explorer {
    pub(super) fn transfer_summary(&self, impact: TransferImpact) -> Div {
        let counts = impact.counts(self.language);
        let effect = impact.consequence(self.conflict, self.language);
        let warning = self.conflict == ConflictStrategy::Replace && impact.has_conflicts();
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .id("transfer-counts")
                    .role(accesskit::Role::Group)
                    .aria_label(counts.clone())
                    .text_size(px(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(counts),
            )
            .child(
                div()
                    .id("transfer-effect")
                    .role(accesskit::Role::Group)
                    .aria_label(effect.clone())
                    .text_size(px(13.))
                    .text_color(color(if warning {
                        ColorRole::ERROR
                    } else {
                        ColorRole::ON_SURFACE_VARIANT
                    }))
                    .child(effect),
            )
    }

    pub(super) fn transfer_labels(&self) -> (String, String) {
        if self.operation_conflict {
            return (
                match self.pending_operation {
                    Some(FileOperation::Move { .. }) => {
                        self.t("移动时遇到同名项目", "Name conflicts while moving")
                    }
                    Some(FileOperation::Copy { .. }) => {
                        self.t("复制时遇到同名项目", "Name conflicts while copying")
                    }
                    _ => self.t("文件名已存在", "File name already exists"),
                },
                self.t("继续", "Continue"),
            );
        }
        let (title, title_en, action, action_en) = match self.pending_operation {
            Some(FileOperation::CreateFile { .. }) => {
                ("确认新建文件", "Create file", "新建文件", "Create file")
            }
            Some(FileOperation::CreateDirectory { .. }) => (
                "确认新建文件夹",
                "Create folder",
                "新建文件夹",
                "Create folder",
            ),
            Some(FileOperation::Copy { .. }) => ("确认复制", "Review copy", "复制", "Copy"),
            Some(FileOperation::Move { .. }) => ("确认移动", "Review move", "移动", "Move"),
            Some(FileOperation::Rename { .. }) => {
                ("确认重命名", "Review rename", "重命名", "Rename")
            }
            Some(FileOperation::Trash { .. }) => {
                ("移到废纸篓", "Move to Trash", "移到废纸篓", "Move to Trash")
            }
            Some(FileOperation::Delete { .. }) => (
                "永久删除？",
                "Delete permanently?",
                "永久删除",
                "Delete permanently",
            ),
            Some(FileOperation::Compress { .. }) => {
                ("确认压缩", "Review compression", "压缩", "Compress")
            }
            Some(FileOperation::Extract { .. }) => {
                ("确认解压缩", "Review extraction", "解压缩", "Extract")
            }
            None => (
                "确认文件操作",
                "Review file operation",
                "确认执行",
                "Confirm",
            ),
        };
        (self.t(title, title_en), self.t(action, action_en))
    }

    pub(super) fn transfer_content(&self, cx: &mut Context<Self>) -> AnyElement {
        let plan = self.operation_plan.as_ref();
        let extracting = matches!(self.pending_operation, Some(FileOperation::Extract { .. }));
        let direct = matches!(
            self.pending_operation,
            Some(FileOperation::Copy { .. } | FileOperation::Move { .. })
        );
        let impact = plan.filter(|_| direct).map(TransferImpact::from_plan);
        let has_conflict = self.operation_conflict
            || plan.is_some_and(|plan| {
                !extracting
                    && plan.items().iter().any(|item| {
                        item.destination_identity.is_some() && item.source != item.destination
                    })
            });
        let new_target = match &self.pending_operation {
            Some(FileOperation::CreateFile { parent, name, .. }) => {
                Some((parent.join(name), "description"))
            }
            Some(FileOperation::CreateDirectory { parent, name }) => {
                Some((parent.join(name), "folder"))
            }
            _ => None,
        };
        let mut items = div()
            .id("plan-items")
            .max_h(px(if direct { 196. } else { 280. }))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_3();
        if let Some((path, symbol)) = new_target {
            items = items.child(
                div()
                    .p_4()
                    .rounded(px(12.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .child(path_summary(
                        self.t("名称与保存位置", "Name and location"),
                        &path,
                        symbol,
                    )),
            );
        } else if let Some(plan) = plan {
            items = items.children(plan.items().iter().map(|item| {
                div()
                    .p_4()
                    .rounded(px(12.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .when_some(item.source.as_ref(), |row, path| {
                        row.child(path_summary(self.t("来源", "From"), path, "description"))
                    })
                    .when_some(item.destination.as_ref(), |row, path| {
                        row.child(path_summary(
                            self.t("保存到", "Save to"),
                            path,
                            "folder_open",
                        ))
                    })
            }));
        }
        div().flex().flex_col().gap_4()
            .when_some(impact, |body, impact| body.child(self.transfer_summary(impact)))
            .child(items)
            .when(self.dialog_busy, |body| body.child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("正在检查目标位置…", "Checking destination…"))))
            .when(plan.is_some_and(|plan| plan.requires_large_batch_confirmation), |body| {
                body.child(div().text_size(px(13.)).text_color(color(ColorRole::ERROR))
                    .child(self.t("此任务超过 5,000 项，确认后将逐项执行。", "This task contains over 5,000 items and will run after confirmation.")))
            })
            // Extraction plans contain the output directory rather than archive members.
            .when(has_conflict || extracting, |body| {
                body.child(div().flex().flex_col().gap_3()
                    .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child(if direct {
                        self.t("选择后立即应用到本批同名项目", "Choose to apply immediately to all conflicts")
                    } else if has_conflict {
                        self.t("目标位置已有同名项目", "The destination contains an item with the same name")
                    } else {
                        self.t("解压时的同名文件处理", "Name conflicts during extraction")
                    }))
                    .child(div().id("operation-conflict-choices").role(accesskit::Role::Group)
                        .aria_label(self.t("同名项目处理", "Name conflict handling")).flex().flex_wrap().gap_2()
                        .children([
                            (ConflictStrategy::Abort, "停止并提示", "Stop and notify"),
                            (ConflictStrategy::KeepBoth, "保留两者", "Keep both"),
                            (ConflictStrategy::Skip, "跳过", "Skip"),
                            (ConflictStrategy::Replace, "替换", "Replace"),
                        ].into_iter().enumerate().filter(|(_, (strategy, _, _))| !direct || *strategy != ConflictStrategy::Abort).map(|(index, (strategy, label, english))| {
                            MaterialButton::new(("conflict", index))
                                .variant(if self.conflict == strategy { ButtonVariant::Tonal } else { ButtonVariant::Outlined })
                                .button_size(ButtonSize::Small)
                                .disabled(self.dialog_busy || (strategy == ConflictStrategy::Replace && impact.is_some_and(|i| !i.can_replace())))
                                .child(self.t(label, english))
                                .on_click(cx.listener(move |this, _, window, cx| this.resolve_transfer_conflict(strategy, window, cx)))
                                .map(|button| crate::ui_test::probe(("conflict", index), button))
                        })))
                )
            })
            .into_any_element()
    }
}
