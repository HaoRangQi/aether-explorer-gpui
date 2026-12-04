use crate::app::{Dialog, Explorer};
use aether_core::{
    CancelToken, ConnectionId, Location, OperationResult, TaskState,
    ai::{ApprovedInputs, ProviderConfig},
    remote::{RemoteConnection, RemoteProtocol},
    secrets::{SecretChange, SecretString},
};
use aether_platform_macos::{MacAtomicFs, MacTrash};
use gpui_kit::*;

impl Explorer {
    pub fn save_provider(&mut self, cx: &mut Context<Self>) {
        let name = self.input("provider-name", cx);
        let url = self.input("provider-url", cx);
        let model = self.input("provider-model", cx);
        let key = self.input("provider-key", cx);
        let mut provider = self
            .provider_editing
            .clone()
            .unwrap_or_else(|| ProviderConfig::new(name.clone(), self.provider_kind));
        provider.name = name;
        provider.kind = self.provider_kind;
        let clear = self.provider_clear_secret;
        if !url.is_empty() {
            provider.base_url = url;
        }
        provider.model = model;
        let service = self.services.ai.clone();
        self.dialog_busy = true;
        self.job(
            move || {
                service
                    .save_provider(
                        provider,
                        if clear {
                            SecretChange::Clear
                        } else if key.is_empty() {
                            SecretChange::Keep
                        } else {
                            SecretChange::Set(SecretString::new(key))
                        },
                    )
                    .map_err(|e| e.to_string())
            },
            |this, result, cx| {
                this.dialog_busy = false;
                match result {
                    Ok(provider) => {
                        this.ai_providers.push(provider);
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
            move || service.providers().map_err(|e| e.to_string()),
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
            let confirmed = plan.confirm();
            let task_id = format!("ai:{}", uuid::Uuid::new_v4());
            let submitted_id = task_id.clone();
            let context_store = self.services.store.clone();
            let submit =
                self.services
                    .submit_task(task_id.clone(), "AI 文件整理", move |context| {
                        let results = aether_core::ai::execute_recorded_plan(
                            &context_store,
                            &confirmed,
                            &MacAtomicFs,
                            &MacTrash,
                            context,
                        )?;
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
                    });
            self.dialog_busy = false;
            match submit {
                Ok(true) => {
                    self.submitted_file_tasks.insert(
                        submitted_id,
                        crate::state::transfer_target::SubmittedFileTask {
                            clipboard: None,
                            created_target: None,
                        },
                    );
                    self.dialog = None;
                    self.show_notice("AI 任务已开始，可在操作历史查看进度".into(), cx);
                }
                Ok(false) => self.dialog_error = Some("已有相同的 AI 任务正在运行".into()),
                Err(error) => self.dialog_error = Some(error.to_string()),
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
            self.dialog_error = Some("请描述想怎样整理文件".into());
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
                let providers = service.providers().map_err(|e| e.to_string())?;
                let provider = providers
                    .iter()
                    .find(|p| p.id == active && p.enabled)
                    .ok_or("请先在设置中选择已启用的 AI 提供商".to_string())?;
                let inputs =
                    ApprovedInputs::capture(&sources, &targets).map_err(|e| e.to_string())?;
                service
                    .generate(provider, &inputs, &instruction, &cancel)
                    .map_err(|e| e.to_string())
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
                    Ok(plan) => this.ai_plan = Some(plan),
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn connect_remote(&mut self, cx: &mut Context<Self>) {
        let host = self.input("host", cx);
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
                    self.dialog_error = Some("端口必须为 1–65535".into());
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
                        service.accept_host_key(&key).map_err(|e| e.to_string())?;
                    } else {
                        return service
                            .detect_host_key(&config, &CancelToken::new())
                            .map(|key| (None, Some(key)))
                            .map_err(|e| e.to_string());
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
                    .map_err(|e| e.to_string())?;
                service
                    .test(&config, &CancelToken::new())
                    .map_err(|e| e.to_string())?;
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
