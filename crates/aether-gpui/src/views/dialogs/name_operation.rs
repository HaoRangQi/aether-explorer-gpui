use super::*;
use aether_core::{AppErrorKind, ConflictStrategy, operations::prepare_operation};

impl Explorer {
    pub(super) fn submit_name_operation(
        &mut self,
        operation: FileOperation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(dialog @ (Dialog::Rename | Dialog::NewFile)) = self.dialog else {
            return;
        };
        if aether_platform_macos::updater::installation_pending() {
            self.dialog_error = Some(self.t(
                "更新即将安装，请稍候",
                "An update is about to install. Please wait.",
            ));
            cx.notify();
            return;
        }
        self.operation_generation = self.operation_generation.wrapping_add(1);
        let generation = self.operation_generation;
        self.pending_operation = Some(operation.clone());
        self.operation_plan = None;
        self.clipboard_snapshot = None;
        self.operation_conflict = false;
        self.dialog_error = None;
        self.dialog_busy = true;
        let handle = window.window_handle();
        self.job(
            // 名称输入已完整指定操作；同名目标始终先停止，避免继承旧任务的替换策略。
            move || Ok(prepare_operation(operation, ConflictStrategy::Abort)),
            move |this, result, cx| {
                if this.dialog != Some(dialog) || this.operation_generation != generation {
                    return;
                }
                this.dialog_busy = false;
                match result {
                    Ok(Ok(plan)) => {
                        this.operation_plan = Some(plan);
                        if this.execute_plan(cx) {
                            this.dialog = None;
                            this.pending_operation = None;
                            let focus = this.focus.clone();
                            let _ = handle.update(cx, |_, window, cx| focus.focus(window, cx));
                        }
                    }
                    Ok(Err(error)) => {
                        this.operation_conflict = error.kind == AppErrorKind::Conflict;
                        this.dialog_error = Some(match error.kind {
                            AppErrorKind::Conflict => this.t(
                                "同一文件夹中已有这个名称，请换一个名称。",
                                "This folder already contains that name. Choose another name.",
                            ),
                            AppErrorKind::InvalidPath => this.t(
                                "请输入有效名称，不能留空或包含路径分隔符。",
                                "Enter a valid name without path separators.",
                            ),
                            AppErrorKind::PermissionDenied if dialog == Dialog::NewFile => this.t(
                                "没有权限在这个文件夹中新建文件，请检查文件夹访问权限。",
                                "You do not have permission to create a file here. Check folder access.",
                            ),
                            AppErrorKind::PermissionDenied => this.t(
                                "没有权限重命名这个项目，请检查文件夹访问权限。",
                                "You do not have permission to rename this item. Check folder access.",
                            ),
                            AppErrorKind::NotFound | AppErrorKind::SourceChanged
                                if dialog == Dialog::NewFile => this.t(
                                "目标文件夹已发生变化，请关闭窗口并重新选择。",
                                "The destination folder has changed. Close this dialog and select it again.",
                            ),
                            AppErrorKind::NotFound | AppErrorKind::SourceChanged => this.t(
                                "这个项目已发生变化，请关闭窗口并重新选择。",
                                "This item has changed. Close this dialog and select it again.",
                            ),
                            _ => error.to_string(),
                        });
                        let focus = this.form["name"].focus_handle(cx).clone();
                        let _ = handle.update(cx, |_, window, cx| focus.focus(window, cx));
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
        cx.notify();
    }
}
