//! 只从宿主审阅框提交，不依赖建议来源的生成服务。
use crate::app::{Dialog, Explorer};
use aether_core::{OperationResult, plans};
use aether_platform::{NativeAtomicFs, NativeTrash};
use gpui_kit::*;

impl Explorer {
    pub(super) fn open_rename_review(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some()
            || self.plugin_workbench.task.as_deref() != Some(id)
            || !self
                .plugin_workbench
                .owned_tasks
                .iter()
                .any(|owned| owned == id)
        {
            return;
        }
        let Some(review) = self.services.tasks.task(id).and_then(|t| t.rename_review) else {
            return;
        };
        if let Err(error) = self.services.store.validate_rename_review(&review) {
            self.plugin_workbench.task_error = Some(crate::i18n::display_error(error));
            cx.notify();
            return;
        }
        self.invalidate_ai();
        self.release_organizer();
        self.ai_settings.scope = super::ai_settings::Scope::Organize;
        self.ai_settings.history = false;
        self.show_dialog(Dialog::RenameReview, window, cx);
        self.ai_plan = Some(review.plan.clone());
        self.plugin_workbench.rename_review = Some((id.to_owned(), review));
        cx.notify();
    }

    pub(super) fn submit_reviewed_plan(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(plan) = self.ai_plan.as_ref() else {
            return;
        };
        if self.dialog_busy
            || plan.included_operations().next().is_none()
            || (plan.plugin().is_some() != (self.dialog == Some(Dialog::RenameReview)))
        {
            return;
        }
        let encoder = if crate::views::archive::ai_uses_archive(plan) {
            let Some(encoder) = self.archive_ui.ai.clone() else {
                self.dialog_error = Some(self.t(
                    "压缩提供方不可用，请选择后重新生成计划。",
                    "Archive provider unavailable. Choose one and generate the plan again.",
                ));
                cx.notify();
                return;
            };
            Some(encoder)
        } else {
            None
        };
        let model = plan.is_model();
        let plugin = plan.plugin();
        let paths = plan.affected_paths();
        let confirmed = plan.clone().confirm();
        let task_id = if let Some(provider) = plugin {
            let Some((task, review)) = self
                .plugin_workbench
                .rename_review
                .as_ref()
                .filter(|(_, r)| r.plan.plugin() == Some(provider))
            else {
                return;
            };
            if let Err(error) = self.services.store.validate_rename_review(review) {
                if error.code == "plugins.rename_review_expired" {
                    self.plugin_workbench.rename_review = None;
                }
                self.dialog_error = Some(crate::i18n::display_error(error));
                cx.notify();
                return;
            }
            format!("rename:{task}")
        } else {
            let prefix = if model { "ai" } else { "organize" };
            format!("{prefix}:{}", uuid::Uuid::new_v4())
        };
        let submitted_id = task_id.clone();
        let context_store = self.services.store.clone();
        let title = crate::views::archive::provider_task_title(
            &if plugin.is_some() {
                self.t("批量改名", "Batch rename")
            } else {
                self.t("智能整理", "Smart Organize")
            },
            plugin.or_else(|| encoder.as_ref().map(|encoder| encoder.provenance())),
        );
        let submit =
            self.services
                .submit_task_with_paths(task_id.clone(), title, paths, move |context| {
                    let results = if let Some(encoder) = &encoder {
                        plans::execute_recorded_plan_with_archive(
                            &context_store,
                            &confirmed,
                            &NativeAtomicFs,
                            &NativeTrash,
                            context,
                            encoder.as_ref(),
                        )
                    } else {
                        plans::execute_recorded_plan(
                            &context_store,
                            &confirmed,
                            &NativeAtomicFs,
                            &NativeTrash,
                            context,
                        )
                    }?;
                    let state = plans::batch_state(&results);
                    Ok(OperationResult {
                        operation_id: task_id,
                        state,
                        effects: results
                            .iter()
                            .flat_map(|result| result.effects.clone())
                            .collect(),
                        warnings: results
                            .into_iter()
                            .flat_map(|result| result.warnings)
                            .collect(),
                    })
                });
        self.dialog_busy = false;
        match submit {
            Ok(true) => {
                self.submitted_file_tasks.insert(
                    submitted_id,
                    crate::state::transfer_target::SubmittedFileTask {
                        clipboard: None,
                        created_target: None,
                        ..Default::default()
                    },
                );
                if plugin.is_some() {
                    self.dismiss_plugin_results();
                }
                self.close_dialog(window, cx);
                self.show_notice(
                    self.t(
                        "整理已开始，可在操作历史查看进度",
                        "Organizing files. See History for progress.",
                    ),
                    cx,
                );
            }
            Ok(false) => {
                self.dialog_error = Some(self.t(
                    "此计划已提交，请查看操作历史。",
                    "Already submitted. See History.",
                ))
            }
            Err(error) => self.dialog_error = Some(crate::i18n::display_error(error)),
        }

        cx.notify();
    }
}
