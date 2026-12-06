use crate::app::{Dialog, Explorer};
use aether_core::{
    CancelToken, ConnectionId, Location, OperationResult, TaskState,
    ai::ApprovedInputs,
    remote::{RemoteConnection, RemoteProtocol},
    secrets::{SecretChange, SecretString},
};
use aether_platform::{NativeAtomicFs, NativeTrash};
use gpui_kit::*;
mod smb;

impl Explorer {
    pub fn save_provider(&mut self, cx: &mut Context<Self>) {
        let provider = self.provider_draft(cx);
        if provider.model.is_empty() {
            self.dialog_error = Some(crate::i18n::tr("请先选择一个模型。"));
            cx.notify();
            return;
        }
        let change = self.provider_secret_change(cx);
        let service = self.services.ai.clone();
        self.dialog_busy = true;
        self.job(
            move || {
                service
                    .save_provider(provider, change)
                    .map_err(crate::i18n::UiError::from)
            },
            |this, result, cx| {
                this.dialog_busy = false;
                match result {
                    Ok(provider) => {
                        this.ai_providers
                            .retain(|existing| existing.id != provider.id);
                        this.ai_providers.push(provider);
                        this.ai_providers.sort_by_key(|provider| {
                            provider.kind != aether_core::ai::ProviderKind::Ollama
                        });
                        this.provider_picker.invalidate();
                        this.dialog = None;
                        this.show_notice("AI 提供商已保存".into(), cx);
                        this.bootstrap_providers(cx);
                        this.reload_settings(cx);
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn bootstrap_providers(&self, cx: &mut Context<Self>) {
        let service = self.services.ai.clone();
        self.job(
            move || service.providers().map_err(crate::i18n::UiError::from),
            |this, result, _| match result {
                Ok(providers) => this.ai_providers = providers,
                Err(e) => this.error = Some(e),
            },
            cx,
        );
    }
    pub fn generate_ai(&mut self, cx: &mut Context<Self>) {
        if self.ai_settings.scope {
            self.generate_ai_settings(cx);
            return;
        }
        if let Some(plan) = self.ai_plan.take() {
            let encoder = if crate::views::archive::ai_uses_archive(&plan) {
                let Some(encoder) = self.archive_ui.ai.take() else {
                    self.ai_plan = Some(plan);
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
            let paths = plan.affected_paths();
            let confirmed = plan.confirm();
            let task_id = format!("ai:{}", uuid::Uuid::new_v4());
            let submitted_id = task_id.clone();
            let context_store = self.services.store.clone();
            let title = crate::views::archive::provider_task_title(
                &self.t("AI 文件整理", "AI file organization"),
                encoder.as_ref().map(|encoder| encoder.provenance()),
            );
            let submit = self.services.submit_task_with_paths(
                task_id.clone(),
                title,
                paths,
                move |context| {
                    let results = if let Some(encoder) = &encoder {
                        aether_core::ai::execute_recorded_plan_with_archive(
                            &context_store,
                            &confirmed,
                            &NativeAtomicFs,
                            &NativeTrash,
                            context,
                            encoder.as_ref(),
                        )
                    } else {
                        aether_core::ai::execute_recorded_plan(
                            &context_store,
                            &confirmed,
                            &NativeAtomicFs,
                            &NativeTrash,
                            context,
                        )
                    }?;
                    let state = if results
                        .iter()
                        .any(|result| result.state == TaskState::Failed)
                    {
                        TaskState::Failed
                    } else if results
                        .iter()
                        .any(|result| result.state == TaskState::Partial)
                    {
                        TaskState::Partial
                    } else if results
                        .iter()
                        .any(|result| result.state == TaskState::Cancelled)
                    {
                        TaskState::Cancelled
                    } else if results.is_empty() {
                        TaskState::Failed
                    } else {
                        TaskState::Succeeded
                    };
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
                },
            );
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
                    self.dialog = None;
                    self.show_notice("AI 任务已开始，可在操作历史查看进度".into(), cx);
                }
                Ok(false) => {
                    self.dialog_error = Some(crate::i18n::tr("已有相同的 AI 任务正在运行"))
                }
                Err(error) => self.dialog_error = Some(crate::i18n::display_error(error)),
            }
            cx.notify();
            return;
        }
        let sources = self.ai_file_sources();
        if sources.is_empty() {
            self.dialog_error = Some(self.t(
                "请打开包含文件的本地目录，或选择需要整理的项目。",
                "Open a local directory with files or select items to organize.",
            ));
            cx.notify();
            return;
        }
        let targets = self.local_directory().into_iter().collect::<Vec<_>>();
        let instruction = self.input("instruction", cx);
        if instruction.trim().is_empty() {
            self.dialog_error = Some(crate::i18n::tr("请描述想怎样整理文件"));
            cx.notify();
            return;
        }
        let service = self.services.ai.clone();
        let active = self.settings.string("aiActiveProvider").to_string();
        let cancel = self.ai_cancel.clone();
        self.ai_generation += 1;
        let generation = self.ai_generation;
        self.dialog_busy = true;
        self.dialog_error = None;
        self.job(
            move || {
                let providers = service.providers().map_err(crate::i18n::UiError::from)?;
                let provider = providers
                    .iter()
                    .find(|p| p.id == active && p.enabled)
                    .ok_or("请先在设置中选择已启用的 AI 提供商".to_string())?;
                let inputs = ApprovedInputs::capture(&sources, &targets)
                    .map_err(crate::i18n::UiError::from)?;
                service
                    .generate(provider, &inputs, &instruction, &cancel)
                    .map_err(crate::i18n::UiError::from)
            },
            move |this, result, _| {
                if this.ai_generation != generation {
                    return;
                }
                this.dialog_busy = false;
                if this.dialog != Some(Dialog::AI) {
                    return;
                }
                match result {
                    Ok(plan) => {
                        this.archive_ui.ai = None;
                        if crate::views::archive::ai_uses_archive(&plan) {
                            match this.services.plugins.archive_encoder() {
                                Ok(encoder) => {
                                    this.archive_ui.ai = Some(std::sync::Arc::new(encoder))
                                }
                                Err(error) => {
                                    this.dialog_error = Some(crate::i18n::app_error(&error))
                                }
                            }
                        }
                        this.ai_plan = Some(plan);
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn connect_remote(&mut self, cx: &mut Context<Self>) {
        let host = self.input("host", cx);
        if host.trim().to_ascii_lowercase().starts_with("smb://") {
            self.connect_smb(cx);
            return;
        }
        let (protocol, host) = if let Some(host) = host.strip_prefix("sftp://") {
            (RemoteProtocol::Sftp, host.to_owned())
        } else if let Some(host) = host.strip_prefix("ftp://") {
            (RemoteProtocol::Ftp, host.to_owned())
        } else if let Some(host) = host.strip_prefix("https://") {
            (RemoteProtocol::WebDavHttps, host.to_owned())
        } else if let Some(host) = host.strip_prefix("http://") {
            (RemoteProtocol::WebDavHttp, host.to_owned())
        } else {
            (RemoteProtocol::Sftp, host)
        };
        let mut config = RemoteConnection::new(self.input("remote-name", cx), protocol, host);
        if config.name.trim().is_empty() {
            config.name = config.host.clone();
        }
        let port = self.input("port", cx);
        if !port.is_empty() {
            match port.parse() {
                Ok(port) => config.port = port,
                Err(_) => {
                    self.dialog_error = Some(crate::i18n::tr("端口必须为 1–65535"));
                    cx.notify();
                    return;
                }
            }
        }
        config.username = self.input("username", cx);
        let base_path = self.input("remote-path", cx);
        if !base_path.is_empty() {
            config.base_path = base_path;
        }
        let password = self.input("password", cx);
        let service = self.services.remote.clone();
        let trust = self.remote_host_key.take();
        self.dialog_busy = true;
        self.dialog_error = None;
        self.job(
            move || {
                if config.protocol == RemoteProtocol::Sftp {
                    if let Some(key) = trust {
                        service
                            .accept_host_key(&key)
                            .map_err(crate::i18n::UiError::from)?;
                    } else {
                        return service
                            .detect_host_key(&config, &CancelToken::new())
                            .map(|key| (None, Some(key)))
                            .map_err(crate::i18n::UiError::from);
                    }
                }
                let config = service
                    .save(
                        config,
                        if password.is_empty() {
                            SecretChange::Keep
                        } else {
                            SecretChange::Set(SecretString::new(password))
                        },
                    )
                    .map_err(crate::i18n::UiError::from)?;
                service
                    .test(&config, &CancelToken::new())
                    .map_err(crate::i18n::UiError::from)?;
                Ok((Some(config), None))
            },
            |this, result, cx| {
                this.dialog_busy = false;
                match result {
                    Ok((Some(config), _)) => {
                        let location = Location::Remote {
                            connection: ConnectionId(config.id.clone()),
                            path: config.base_path.clone(),
                        };
                        this.remote_connections.push(config);
                        this.tab_mut().navigate(location, true);
                        this.dialog = None;
                        this.load_active(cx);
                    }
                    Ok((_, Some(key))) => this.remote_host_key = Some(key),
                    Ok(_) => {}
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
    }
}
