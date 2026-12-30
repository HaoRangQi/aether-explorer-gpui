//! AI 设置的审阅和资源准备；持久化与撤回规则归 core Store。
use super::dialogs::DialogButtonLabel;
use crate::app::{Dialog, Explorer};
use aether_core::{Settings, storage::SettingsChange};
use gpui_kit::*;
use std::{collections::HashSet, path::PathBuf};
mod assets;
mod content;
mod folders;
mod instruction;
mod organize;
mod overview;
mod recipes;
mod review;
mod search;
mod software;

// 只发送给审阅时显示的模型。相同 ID 也可能已在另一窗口换了地址或模型。
pub(super) fn checked_provider_settings(
    store: &aether_core::Store,
    service: &aether_core::ai::AiService,
    provider: &aether_core::ai::ProviderConfig,
) -> Result<Settings, crate::i18n::UiError> {
    let settings = store.load_settings()?;
    if !provider.enabled
        || settings.string("aiActiveProvider") != provider.id
        || !service.providers()?.contains(provider)
    {
        return Err("AI 提供商已变更，请重新打开智能操作并核对模型。".into());
    }
    Ok(settings)
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Scope {
    #[default]
    Organize,
    Find,
    Folders,
    Software,
}

#[derive(Default)]
pub(crate) struct AiSettingsUi {
    organizer: organize::Organizer,
    pub scope: Scope,
    search: search::Search,
    folders: folders::Browser,
    quick: Option<software::Quick>,
    pub history: bool,
    pub records: Vec<SettingsChange>,
    preview: Option<assets::PreparedSettings>,
    pub committing: bool,
    pub drafts: HashSet<&'static str>,
    pub pending: Option<Settings>,
    pub input_rows: usize,
    pub input_resize: Option<(Pixels, usize)>,
}

impl Explorer {
    pub(crate) fn active_instruction(&self) -> &Entity<gpui_kit::base::input::TextareaState> {
        if self.ai_settings.scope == Scope::Software {
            &self.software_instruction
        } else {
            &self.ai_instruction
        }
    }

    pub(crate) fn invalidate_ai(&mut self) {
        self.ai_cancel.cancel();
        self.ai_cancel = aether_core::CancelToken::new();
        self.ai_generation += 1;
        self.ai_plan = None;
        self.plugin_workbench.rename_review = None;
        self.ai_settings.organizer.clear_review();
        self.ai_settings.folders.clear_review();
        self.archive_ui.ai = None;
        self.ai_settings.preview = None;
        self.ai_settings.quick = None;
        self.dialog_busy = false;
        self.dialog_error = None;
    }

    fn switch_ai_scope(&mut self, scope: Scope, cx: &mut Context<Self>) {
        if self.ai_settings.committing {
            return;
        }
        if self.ai_settings.scope == Scope::Find {
            self.discard_stale_search_scope(cx);
        }
        self.ai_settings.folders = Default::default();
        self.invalidate_ai();
        self.ai_settings.scope = scope;
        self.assets.dialog_scroll.set_offset(Point::default());
        self.ai_settings.organizer.consent = None;
        self.ai_settings.history = false;
        match scope {
            Scope::Organize => self.preview_local_rule(cx),
            Scope::Find => self.search_changed(cx),
            Scope::Folders => self.open_folder_tools(),
            Scope::Software => self.bootstrap_providers(cx),
        }
        cx.notify();
    }

    pub(crate) fn ai_has_plan(&self) -> bool {
        self.ai_plan.is_some() || self.ai_settings.preview.is_some()
    }

    fn previewing_settings_undo(&self) -> bool {
        self.ai_settings
            .preview
            .as_ref()
            .is_some_and(|p| p.plan.is_undo())
    }

    pub(crate) fn ai_file_sources(&self) -> Vec<PathBuf> {
        self.ai_settings
            .organizer
            .sources
            .iter()
            .map(|file| file.path.clone())
            .collect()
    }

    pub(crate) fn settings_edit_in_progress(&self) -> bool {
        self.settings_dirty
            || self.settings_saving
            || !self.ai_settings.drafts.is_empty()
            || matches!(self.dialog, Some(Dialog::Preference(_)))
    }

    pub(crate) fn generate_ai_settings(&mut self, cx: &mut Context<Self>) {
        if self.dialog_busy {
            return;
        }
        if self.settings_edit_in_progress()
            || cx
                .global::<super::native::Windows>()
                .0
                .iter()
                .any(|(_, weak)| {
                    if weak.entity_id() == cx.entity_id() {
                        return false;
                    }
                    weak.upgrade().is_some_and(|entity| {
                        let other = entity.read(cx);
                        other.paths.data == self.paths.data && other.settings_edit_in_progress()
                    })
                })
        {
            self.dialog_error = Some(self.t(
                "请先完成其他窗口中的设置编辑。",
                "Finish editing settings in the other window first.",
            ));
            cx.notify();
            return;
        }
        if let Some(mut prepared) = self.ai_settings.preview.take() {
            let store = self.services.store.clone();
            let confirmed = prepared.plan.clone().confirm();
            self.dialog_busy = true;
            self.ai_settings.committing = true;
            self.dialog_error = None;
            self.job(move || {
                let saved = store.apply_settings_plan(&confirmed,&prepared.assets).map_err(crate::i18n::UiError::from)?;
                prepared.retain();
                Ok(saved)
            }, |this,result,cx| {
                this.dialog_busy = false;
                this.ai_settings.committing = false;
                match result {
                    Ok(saved) => {
                        this.broadcast_ai_settings(saved,cx);
                        this.ai_settings.history = true;
                        this.refresh_settings_changes(cx);
                        this.show_notice(this.t("设置已更新，备份已保存，可在设置记录中撤回。", "Settings updated and backed up. Undo is available in settings history."),cx);
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
            },cx);
            return;
        }
        let instruction = self.input("instruction", cx);
        if instruction.trim().is_empty() {
            self.dialog_error = Some(self.t(
                "请描述要调整的软件设置。",
                "Describe the application settings to change.",
            ));
            cx.notify();
            return;
        }
        let Some(provider) = self.organize_provider().cloned() else {
            return;
        };
        self.invalidate_ai();
        self.ai_settings.history = false;
        self.dialog_busy = true;
        let generation = self.ai_generation;
        let cancel = self.ai_cancel.clone();
        let service = self.services.ai.clone();
        let store = self.services.store.clone();
        let thumbnails = self.services.thumbnails.clone();
        let data = self.paths.data.clone();
        self.job(
            move || {
                let settings = checked_provider_settings(&store, &service, &provider)?;
                let plan = service
                    .generate_settings(&provider, &settings, &instruction, &cancel)
                    .map_err(crate::i18n::UiError::from)?;
                assets::prepare(plan, &store, &thumbnails, &data, &cancel)
            },
            move |this, result, _| this.finish_settings_preview(generation, result),
            cx,
        );
    }

    pub(crate) fn refresh_settings_changes(&mut self, cx: &mut Context<Self>) {
        let store = self.services.store.clone();
        self.job(
            move || {
                store
                    .settings_changes(100)
                    .map_err(crate::i18n::UiError::from)
            },
            |this, result, _| match result {
                Ok(records) => this.ai_settings.records = records,
                Err(error) => this.dialog_error = Some(error),
            },
            cx,
        );
    }

    pub(crate) fn preview_settings_undo(&mut self, id: String, cx: &mut Context<Self>) {
        self.invalidate_ai();
        self.ai_settings.scope = Scope::Software;
        self.dialog_busy = true;
        let generation = self.ai_generation;
        let cancel = self.ai_cancel.clone();
        let store = self.services.store.clone();
        let thumbnails = self.services.thumbnails.clone();
        let data = self.paths.data.clone();
        self.job(
            move || {
                let plan = store
                    .preview_settings_undo(&id)
                    .map_err(crate::i18n::UiError::from)?;
                assets::prepare(plan, &store, &thumbnails, &data, &cancel)
            },
            move |this, result, _| this.finish_settings_preview(generation, result),
            cx,
        );
    }

    fn finish_settings_preview(
        &mut self,
        generation: u64,
        result: Result<assets::PreparedSettings, String>,
    ) {
        if self.ai_generation != generation || self.dialog != Some(Dialog::AI) {
            return;
        }
        self.dialog_busy = false;
        match result.and_then(|mut preview| {
            if preview.preview.is_none() {
                preview.sample = Some(
                    self.appearance_sample(preview.plan.changes())
                        .map_err(crate::i18n::display_error)?,
                );
            }
            Ok(preview)
        }) {
            Ok(preview) => {
                self.ai_settings.preview = Some(preview);
                self.ai_settings.history = false;
            }
            Err(error) => self.dialog_error = Some(error),
        }
    }

    fn accept_ai_settings(&mut self, settings: Settings, cx: &mut Context<Self>) {
        self.apply_workbench_settings(settings, cx);
    }

    fn broadcast_ai_settings(&mut self, settings: Settings, cx: &mut Context<Self>) {
        self.accept_ai_settings(settings.clone(), cx);
        self.broadcast_settings(settings, cx);
    }

    pub(crate) fn broadcast_settings(&self, settings: Settings, cx: &mut Context<Self>) {
        let profile = self.paths.data.clone();
        let source = cx.entity_id();
        let windows = cx.global::<super::native::Windows>().0.clone();
        cx.defer(move |cx| {
            for (_, weak) in windows {
                if weak.entity_id() == source {
                    continue;
                }
                let _ = weak.update(cx, |other, cx| {
                    if other.paths.data != profile {
                        return;
                    }
                    other.receive_workbench_settings(settings.clone(), cx);
                });
            }
        });
    }

    pub(crate) fn reconcile_settings_draft(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(settings) = self.ai_settings.pending.take() else {
            return false;
        };
        self.accept_ai_settings(settings, cx);
        self.error = Some(self.t(
            "其他窗口已更新设置，请重新检查并调整此项。",
            "Settings changed in another window. Review this field and adjust it again.",
        ));
        true
    }

    pub(crate) fn open_settings_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_dialog(Dialog::AI, window, cx);
        self.invalidate_ai();
        self.ai_settings.scope = Scope::Software;
        self.ai_settings.history = true;
        self.refresh_settings_changes(cx);
    }

    pub(crate) fn export_settings_change(&mut self, id: String, cx: &mut Context<Self>) {
        self.native_dialog(
            aether_platform::dialogs::save_file(None, "Aether-settings-before.json"),
            cx,
            move |this, result, cx| match result {
                Ok(Some(path)) => {
                    let store = this.services.store.clone();
                    this.job(
                        move || {
                            let contents = serde_json::to_vec_pretty(
                                &store
                                    .settings_change_backup(&id)
                                    .map_err(crate::i18n::UiError::from)?,
                            )
                            .map_err(crate::i18n::UiError::from)?;
                            let parent = path.parent().ok_or("请选择备份保存目录。")?.to_owned();
                            let name = path.file_name().ok_or("请输入备份文件名。")?.to_owned();
                            let plan = aether_core::operations::prepare_operation(
                                aether_core::operations::FileOperation::CreateFile {
                                    parent,
                                    name,
                                    contents,
                                },
                                aether_core::ConflictStrategy::Replace,
                            )
                            .map_err(crate::i18n::UiError::from)?
                            .confirm();
                            let result = aether_core::operations::execute_operation(
                                &plan,
                                &aether_platform::NativeAtomicFs,
                                &aether_platform::NativeTrash,
                                &aether_core::OperationContext::default(),
                            );
                            if result
                                .effects
                                .iter()
                                .any(|effect| effect.outcome.succeeded())
                            {
                                Ok(())
                            } else {
                                Err("设置备份未能导出，请重试。".into())
                            }
                        },
                        |this, result, cx| match result {
                            Ok(()) => this.show_notice(
                                this.t("变更前配置已导出。", "Previous settings exported."),
                                cx,
                            ),
                            Err(error) => this.dialog_error = Some(error),
                        },
                        cx,
                    );
                }
                Ok(None) => {}
                Err(error) => this.dialog_error = Some(crate::i18n::display_error(error)),
            },
        );
    }
}
