use crate::{
    app::{Dialog, Explorer},
    theme,
    views::icon,
};
use aether_core::{
    AppErrorKind, CancelToken, Location,
    operations::{FileOperation, prepare_permanent_delete},
};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;

impl Explorer {
    pub(crate) fn begin_permanent_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.settings.bool("enablePermanentDelete")
            || aether_platform::updater::installation_pending()
        {
            return;
        }
        let selected = self.selected();
        if selected.is_empty()
            || selected.iter().any(|entry| {
                !matches!(entry.key.0, Location::Local(_))
                    || !entry.capabilities.trash
                    || entry.identity.is_none()
            })
        {
            return;
        }
        let sources = selected
            .into_iter()
            .map(|entry| (entry.path, entry.identity.unwrap()))
            .collect::<Vec<_>>();
        self.show_dialog(Dialog::PermanentDelete, window, cx);
        self.operation_generation = self.operation_generation.wrapping_add(1);
        let generation = self.operation_generation;
        self.pending_operation = Some(FileOperation::Delete {
            sources: sources.iter().map(|(path, _)| path.clone()).collect(),
        });
        self.operation_plan = None;
        self.deletion_cancel.cancel();
        self.deletion_cancel = CancelToken::new();
        let cancel = self.deletion_cancel.clone();
        self.dialog_busy = true;
        self.job(move || Ok(prepare_permanent_delete(&sources, &cancel)), move |this, result, cx| {
            if this.dialog != Some(Dialog::PermanentDelete) || this.operation_generation != generation { return; }
            this.dialog_busy = false;
            match result {
                Ok(Ok(plan)) => this.operation_plan = Some(plan),
                Ok(Err(error)) => this.dialog_error = Some(match error.kind {
                    AppErrorKind::SourceChanged | AppErrorKind::NotFound => this.t("项目已发生变化，请关闭窗口并重新选择。", "Items changed. Close this dialog and select them again."),
                    AppErrorKind::PermissionDenied => this.t("无法完整检查所选内容，请先检查文件夹访问权限。", "Cannot inspect all selected contents. Check folder access first."),
                    AppErrorKind::Unsupported => this.t("所选内容含挂载卷或特殊文件，无法在这里永久删除。", "The selection includes a mounted volume or special file that cannot be permanently deleted here."),
                    AppErrorKind::ResourceLimit => this.t("所选内容超过 100,000 项或 128 层，请分批选择。", "The selection exceeds 100,000 items or 128 levels. Select a smaller group."),
                    AppErrorKind::InvalidPath => this.t("不能删除根目录；选择文件夹时，请勿同时选择其中的子项。", "Roots cannot be deleted. Select a folder without also selecting its descendants."),
                    _ => crate::i18n::app_error(&error),
                }),
                Err(error) => this.dialog_error = Some(error),
            }
            cx.notify();
        }, cx);
        cx.notify();
    }

    pub(crate) fn permanent_delete_ready(&self) -> bool {
        self.dialog == Some(Dialog::PermanentDelete)
            && !self.dialog_busy
            && self.settings.bool("enablePermanentDelete")
            && self.dialog_error.is_none()
            && self
                .operation_plan
                .as_ref()
                .is_some_and(|plan| plan.deletion_summary().is_some())
    }

    pub(crate) fn confirm_permanent_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.permanent_delete_ready() || aether_platform::updater::installation_pending() {
            return;
        }
        if let Some(plan) = self.operation_plan.take() {
            let retry = plan.clone();
            if self.submit_recorded_plan(plan, None, None, cx) {
                self.close_dialog(window, cx);
            } else {
                self.operation_plan = Some(retry);
            }
        }
    }

    pub(crate) fn render_permanent_delete(&self, _cx: &mut Context<Self>) -> AnyElement {
        let summary = self
            .operation_plan
            .as_ref()
            .and_then(|plan| plan.deletion_summary());
        let paths = match &self.pending_operation {
            Some(FileOperation::Delete { sources }) => sources.as_slice(),
            _ => &[],
        };
        let scope = match summary {
            Some(summary) => {
                let size = crate::state::projection::format_size(Some(summary.bytes));
                self.language.text(
                    &format!(
                        "已选 {} 项 · 含子项共 {} 项 · {size}",
                        paths.len(),
                        summary.items
                    ),
                    &format!(
                        "{} selected · {} including contents · {size}",
                        paths.len(),
                        summary.items
                    ),
                )
            }
            None => self.t(
                "正在检查所选项目及文件夹内容…",
                "Inspecting the selected items and folder contents…",
            ),
        };
        div().flex().flex_col().gap_3()
            .child(div().p_3().rounded(px(16.)).bg(color(ColorRole::ERROR_CONTAINER)).text_color(color(ColorRole::ON_ERROR_CONTAINER))
                .flex().items_start().gap_3().child(icon("delete_forever").size(px(24.)))
                .child(div().flex_1().child(self.t("这些项目将直接永久删除，不会移到废纸篓，无法撤销。", "These items will be permanently deleted, bypassing Trash. This cannot be undone."))))
            .child(div().id("delete-scope").role(accesskit::Role::Group).aria_label(scope.clone())
                .text_size(theme::text_size(14.)).font_weight(theme::font_weight(FontWeight::SEMIBOLD)).child(scope))
            .child(div().flex().flex_col().gap_2().children(paths.iter().map(|path| {
                div().p_2().rounded(px(10.)).bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .child(div().text_size(theme::text_size(14.)).font_weight(theme::font_weight(FontWeight::MEDIUM))
                        .child(path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()))
                    .child(div().text_size(theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(path.display().to_string()))
            })))
            .map(|body| crate::ui_test::probe("permanent-delete-review", body))
    }
}
