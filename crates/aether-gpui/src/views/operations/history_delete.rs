use super::*;

impl Explorer {
    pub(crate) fn request_history_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy {
            return;
        }
        self.pending_history_delete = None;
        self.show_dialog(Dialog::DeleteHistory, window, cx);
        self.dialog_busy = true;
        let query = self.history_query.clone();
        let store = self.services.store.clone();
        self.job(
            move || {
                store
                    .prepare_history_deletion(&query)
                    .map_err(crate::i18n::UiError::from)
            },
            |this, result, _| {
                if this.dialog != Some(Dialog::DeleteHistory) {
                    return;
                }
                this.dialog_busy = false;
                match result {
                    Ok(deletion) => this.pending_history_delete = Some(deletion),
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
    }

    pub(crate) fn render_history_delete(&self) -> AnyElement {
        let count = self
            .pending_history_delete
            .as_ref()
            .map(|deletion| deletion.len());
        let scope = if super::history::filter_active(&self.history_query) {
            self.t("当前筛选范围内", "matching the current filters")
        } else {
            self.t("全部", "all")
        };
        div().flex().flex_col().gap_3()
            .child(div().id("history-delete-summary").role(accesskit::Role::Label)
                .child(count.map(|count| {
                    if self.language == crate::i18n::Language::Chinese {
                        format!("将删除{scope}的 {count} 条操作历史。")
                    } else { format!("Delete {count} history records ({scope}).") }
                }).unwrap_or_else(|| self.t("正在读取记录…", "Reading history…")))
                .map(|d| crate::ui_test::probe("history-delete-summary", d)))
            .child(self.t("文件本身不会删除。历史记录删除后无法恢复，也无法再通过这些记录撤销操作。",
                "Your files are kept. Deleted history cannot be restored or used to undo these operations."))
            .into_any_element()
    }

    pub(crate) fn confirm_history_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(deletion) = self
            .pending_history_delete
            .clone()
            .filter(|deletion| !deletion.is_empty())
        else {
            return;
        };
        let store = self.services.store.clone();
        self.dialog_busy = true;
        self.dialog_error = None;
        let handle = window.window_handle();
        self.job(
            move || {
                store
                    .delete_history_confirmed(&deletion)
                    .map_err(crate::i18n::UiError::from)
            },
            move |this, result, cx| {
                this.dialog_busy = false;
                match result {
                    Ok(count) => {
                        this.dialog = None;
                        this.pending_history_delete = None;
                        this.history_expanded = None;
                        this.show_notice(
                            this.t(
                                "已删除 {count} 条历史记录",
                                "Deleted {count} history records",
                            )
                            .replace("{count}", &count.to_string()),
                            cx,
                        );
                        this.refresh_history(cx);
                        let focus = this.workspace_focus.clone();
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
