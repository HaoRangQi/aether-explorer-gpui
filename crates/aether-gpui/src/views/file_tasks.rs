use crate::{
    app::{Dialog, Explorer},
    state::{
        LoadState, Page,
        transfer_target::{
            FileTaskKind, ResultReveal, SubmittedFileTask, TargetCandidate, TargetOrigin,
        },
    },
    views::chrome::notice::NoticeAction,
};
use aether_core::{
    EntryKey, ItemOutcome, Location, OperationEffect, OperationResult, RequestKey, UndoState,
    operations::{
        OperationPlan, execute_recorded_operation, execute_recorded_operation_with_archive,
    },
    platform::ClipboardSnapshot,
};
use aether_platform::{NativeAtomicFs, NativeTrash};
use gpui_kit::{prelude::*, *};
use std::{collections::HashSet, path::PathBuf, sync::Arc};

pub(crate) mod summary;

pub(crate) fn locatable_output(effect: &OperationEffect) -> bool {
    effect.outcome.succeeded()
        && effect.outcome != ItemOutcome::Trashed
        && effect.undo_state != UndoState::Succeeded
        && effect.destination_after.is_some()
        && effect.actual_destination.is_some()
}

impl Explorer {
    pub(crate) fn submit_recorded_plan(
        &mut self,
        plan: OperationPlan,
        clipboard: Option<ClipboardSnapshot>,
        created_target: Option<(u64, PathBuf)>,
        cx: &mut Context<Self>,
    ) -> bool {
        self.submit_recorded_plan_with_trays(plan, clipboard, created_target, Vec::new(), cx)
    }

    pub(crate) fn submit_recorded_plan_with_trays(
        &mut self,
        plan: OperationPlan,
        clipboard: Option<ClipboardSnapshot>,
        created_target: Option<(u64, PathBuf)>,
        tray_items: Vec<aether_core::file_trays::FileTrayItem>,
        cx: &mut Context<Self>,
    ) -> bool {
        let moving_trays = !tray_items.is_empty()
            && matches!(
                plan.operation(),
                aether_core::operations::FileOperation::Move { .. }
            );
        let tray_events = self.services.tray_events.clone();
        let title = match plan.operation() {
            aether_core::operations::FileOperation::Copy { sources, .. } => {
                format!("{} {}", self.t("复制", "Copy"), sources.len())
            }
            aether_core::operations::FileOperation::Move { sources, .. } => {
                format!("{} {}", self.t("移动", "Move"), sources.len())
            }
            aether_core::operations::FileOperation::Rename { .. } => self.t("重命名", "Rename"),
            aether_core::operations::FileOperation::CreateFile { .. } => {
                self.t("新建文件", "Create file")
            }
            aether_core::operations::FileOperation::CreateDirectory { .. } => {
                self.t("新建文件夹", "Create folder")
            }
            aether_core::operations::FileOperation::Trash { sources } => format!(
                "{} {}",
                self.t("移到废纸篓", "Move to Trash"),
                sources.len()
            ),
            aether_core::operations::FileOperation::Delete { sources } => format!(
                "{} {}",
                self.t("永久删除", "Delete permanently"),
                sources.len()
            ),
            aether_core::operations::FileOperation::Compress { .. } => self.t("压缩", "Compress"),
            aether_core::operations::FileOperation::Extract { .. } => self.t("解压缩", "Extract"),
        };
        let paths = crate::views::archive::task_paths(&plan);
        let encoder = if matches!(
            plan.operation(),
            aether_core::operations::FileOperation::Compress { .. }
        ) {
            let Some(encoder) = self.archive_ui.manual.clone() else {
                self.dialog_error = Some(self.t(
                    "请重新打开压缩窗口并选择有效的压缩提供方。",
                    "Open compression again and choose an available archive provider.",
                ));
                cx.notify();
                return false;
            };
            Some(encoder)
        } else {
            None
        };
        let title = crate::views::archive::provider_task_title(
            &title,
            encoder.as_ref().map(|encoder| encoder.provenance()),
        );
        let confirmed = plan.confirm();
        let id = confirmed.id().to_owned();
        let store = self.services.store.clone();
        let days = self.settings.number("aiOpsHistoryRetentionDays") as u32;
        let max = self.settings.number("maxHistorySessions") as usize;
        let history_title = title.clone();
        match self
            .services
            .submit_task_with_paths(id.clone(), title, paths, move |context| {
                let mut result = if let Some(encoder) = &encoder {
                    execute_recorded_operation_with_archive(&store, &confirmed, &NativeAtomicFs, &NativeTrash, context, "manual", &history_title, encoder.as_ref())
                } else { execute_recorded_operation(
                    &store,
                    &confirmed,
                    &NativeAtomicFs,
                    &NativeTrash,
                    context,
                    "manual",
                    &history_title,
                ) };
                if moving_trays {
                    if let Ok(result) = result.as_mut() {
                        let operation = result.operation_id.clone();
                        if let Err(error) = store.reconcile_file_tray_move(&operation, &tray_items) {
                            result.warnings.push(aether_core::AppError::internal(format!(
                                "文件已处理，但暂存引用清理失败；请检查操作历史后手动移出 / Tray cleanup failed: {error}"
                            )).with_code("tray.cleanup_failed"));
                        }
                    }
                    let _ = tray_events.send(());
                }
                let _ = store.purge_history(days, max);
                result
            }) {
            Ok(true) => {
                self.submitted_file_tasks.insert(
                    id,
                    SubmittedFileTask {
                        clipboard,
                        created_target,
                        ..Default::default()
                    },
                );
                if self.dialog != Some(Dialog::TransferTarget)
                    || self
                        .transfer_target
                        .draft
                        .as_ref()
                        .is_none_or(|draft| !draft.creating)
                {
                    self.dialog_busy = false;
                    self.show_notice(
                        self.t(
                            "任务已开始，可以继续浏览文件",
                            "Task started. You can keep browsing.",
                        ),
                        cx,
                    );
                }
                true
            }
            Ok(false) => false,
            Err(error) => {
                self.dialog_busy = false;
                if let Some(draft) = self.transfer_target.draft.as_mut() {
                    draft.creating = false;
                }
                self.dialog_error = Some(crate::i18n::display_error(error));
                cx.notify();
                false
            }
        }
    }

    pub fn consume_task_events(&mut self, cx: &mut Context<Self>) {
        let finished = self.services.tasks.finished_file_tasks(&self.seen_terminal);
        let refresh = !finished.is_empty();
        for task in finished {
            self.seen_terminal.insert(task.id.clone());
            let context = self.submitted_file_tasks.remove(&task.id);
            let Some(result) = task.result else {
                continue;
            };
            let Some(context) = context else {
                continue;
            };
            let kind = if context.undo_session.is_some() {
                FileTaskKind::Undo
            } else {
                FileTaskKind::Apply
            };
            if let Some(snapshot) = context.clipboard {
                let moved = result
                    .effects
                    .iter()
                    .filter(|effect| effect.outcome == ItemOutcome::Moved)
                    .filter_map(|effect| effect.source.clone())
                    .collect::<Vec<_>>();
                if !moved.is_empty()
                    && let Err(error) = self
                        .native_clipboard
                        .borrow_mut()
                        .consume_moved(&snapshot, &moved)
                {
                    self.error = Some(crate::i18n::display_error(error));
                }
            }
            if let Some((session, path)) = context.created_target {
                if self.transfer_target.session == session
                    && self.dialog == Some(Dialog::TransferTarget)
                {
                    self.dialog_busy = false;
                    if let Some(draft) = self.transfer_target.draft.as_mut() {
                        draft.creating = false;
                    }
                    let identity = result
                        .effects
                        .iter()
                        .find(|effect| effect.outcome.succeeded())
                        .and_then(|effect| effect.destination_after.clone());
                    if let Some(identity) = identity {
                        self.choose_transfer_target(
                            TargetCandidate {
                                path,
                                identity: Some(identity),
                                origin: TargetOrigin::Explicit,
                                historical_identity_missing: false,
                            },
                            cx,
                        );
                    } else {
                        self.dialog_error = Some(
                            result
                                .effects
                                .iter()
                                .find_map(|effect| effect.error.as_ref())
                                .map(crate::i18n::app_error)
                                .unwrap_or_else(|| "文件夹未创建，请检查任务详情。".into()),
                        );
                    }
                }
            } else {
                let mut counts = summary::ResultSummary::new(&result.effects, kind);
                let organizing = task.id.starts_with("organize:")
                    || task.id.starts_with("ai:")
                    || task.id.starts_with("rename:");
                // 目标变化等预检失败只有 warning，不会生成文件 effect。
                if organizing
                    && counts.failed == 0
                    && counts.cancelled == 0
                    && matches!(
                        task.state,
                        aether_core::TaskState::Failed | aether_core::TaskState::Partial
                    )
                {
                    if result
                        .warnings
                        .iter()
                        .any(|e| e.kind == aether_core::AppErrorKind::Cancelled)
                    {
                        counts.cancelled = 1;
                    } else {
                        counts.failed = 1;
                    }
                }
                let retained = result
                    .effects
                    .iter()
                    .any(|effect| effect.outcome == ItemOutcome::CopiedCrossDevice);
                let mut message = if task.id.starts_with("organize:")
                    && task.state == aether_core::TaskState::Succeeded
                    && !result.effects.is_empty()
                    && result.effects.iter().all(|effect| {
                        matches!(
                            effect.outcome,
                            ItemOutcome::Moved | ItemOutcome::Renamed | ItemOutcome::Created
                        )
                    }) {
                    summary::organize_message(&result, self.language)
                } else {
                    counts.message(self.language, kind, false)
                };
                if retained {
                    message.push_str(&self.t(" · 跨卷源保留", " · sources kept"));
                }
                if result.effects.iter().any(|effect| {
                    effect
                        .error
                        .as_ref()
                        .is_some_and(|error| error.code == "PartiallyDeleted")
                }) {
                    message.push_str(&self.t(
                        " · 部分已删除，剩余项目保留",
                        " · Partially deleted; remaining items kept",
                    ));
                }
                self.show_notice(message, cx);
                let action = if !organizing
                    && counts.failed == 0
                    && result.effects.iter().any(locatable_output)
                {
                    NoticeAction::ShowResult(Arc::new(result.clone()))
                } else {
                    NoticeAction::History
                };
                if let Some(notice) = self.notice.current.as_mut() {
                    notice.action = Some(action);
                    if counts.failed > 0 {
                        let reason = summary::errors(&result, kind)
                            .first()
                            .map(|error| crate::i18n::app_error(error));
                        notice.failure = Some(format!(
                            "{}{}",
                            counts.failure(self.language),
                            reason
                                .map(|reason| format!(
                                    "：{}",
                                    reason.lines().next().unwrap_or(&reason)
                                ))
                                .unwrap_or_default()
                        ));
                    }
                }
            }
            let errors = summary::errors(&result, kind);
            if !errors.is_empty() {
                let message = errors
                    .iter()
                    .map(|error| crate::i18n::app_error(error))
                    .collect::<Vec<_>>()
                    .join("；");
                self.undo_error = context.undo_session.map(|id| (id, message.clone()));
                self.error = Some(message);
            } else if task.state == aether_core::TaskState::Succeeded
                && let Some((id, message)) = &self.undo_error
                && context.undo_session.as_ref() == Some(id)
            {
                // 只收起这次重试已解决的错误，不覆盖其他操作的新提示。
                if self.error.as_ref() == Some(message) {
                    self.error = None;
                }
                self.undo_error = None;
            }
        }
        if self.try_finish_quit(cx) {
            return;
        }
        if refresh {
            self.load_pane_contents(self.tab().active_pane(), true, cx);
            if self.page == Page::History {
                self.refresh_history(cx);
            }
        }
    }

    pub(crate) fn activate_notice_action(
        &mut self,
        action: NoticeAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_notice(cx);
        match action {
            NoticeAction::History => self.open_history(cx),
            NoticeAction::ShowResult(result) => {
                self.reveal_operation_result((*result).clone(), window, cx)
            }
            NoticeAction::PermissionSettings => {
                self.page = crate::state::Page::Settings;
                self.settings_section = 5;
                self.workspace_focus.focus(window, cx);
                self.check_file_access(None, cx);
                cx.notify();
            }
        }
    }

    pub(crate) fn reveal_operation_result(
        &mut self,
        result: OperationResult,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() {
            return;
        }
        let parents = result
            .effects
            .iter()
            .filter(|effect| locatable_output(effect))
            .filter_map(|effect| {
                effect
                    .actual_destination
                    .as_deref()
                    .and_then(|path| path.parent())
                    .map(|path| path.to_owned())
            })
            .collect::<HashSet<_>>();
        if parents.len() != 1 {
            self.open_history(cx);
            return;
        }
        let mut tab = crate::state::Tab::new(Location::Local(parents.into_iter().next().unwrap()));
        tab.pane_mut().reveal_hidden = true;
        self.insert_tab(tab, window, cx);
        let tab = self.tab();
        let key = RequestKey {
            tab_id: tab.id,
            pane_id: tab.pane().id,
            generation: tab.pane().generation,
        };
        self.tab_mut().pane_mut().result_reveal = Some(ResultReveal { key, result });
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_result_reveal(&mut self, key: RequestKey, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.accepts(key)) else {
            return;
        };
        let Some(pane) = tab.panes.iter_mut().find(|pane| {
            pane.id == key.pane_id
                && matches!(pane.loading, LoadState::Ready | LoadState::Partial(_))
        }) else {
            return;
        };
        if pane
            .result_reveal
            .as_ref()
            .is_none_or(|pending| pending.key != key)
        {
            return;
        }
        let pending = pane.result_reveal.take().unwrap();
        let mut changed = 0;
        for effect in pending
            .result
            .effects
            .iter()
            .filter(|effect| locatable_output(effect))
        {
            let (Some(path), Some(identity)) =
                (&effect.actual_destination, &effect.destination_after)
            else {
                continue;
            };
            if let Some(entry) = pane
                .entries
                .iter()
                .find(|entry| &entry.path == path && entry.identity.as_ref() == Some(identity))
            {
                pane.selection
                    .selected_mut()
                    .insert(EntryKey(Location::Local(path.clone())));
                pane.selection.focused = Some(entry.key.clone());
            } else {
                changed += 1;
            }
        }
        if let Some(key) = pane.selection.focused.clone() {
            pane.pending_anchor = Some(crate::state::ScrollAnchor { key, offset: 0. });
        }
        if changed > 0 {
            self.show_notice(self.t("部分输出已变化或不可见，未选中其他文件；可在历史查看原位置。", "Some outputs changed or are hidden. Check history for their recorded locations."), cx);
        }
    }
}
