use crate::app::{Dialog, Explorer};
use crate::state::remotes::RemoteWork;
use crate::views::dialogs::RemoteEditor;
use aether_core::{
    ConnectionId, Location, OperationResult, TaskState,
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
    pub fn generate_ai(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
            let local = plan.is_local();
            let paths = plan.affected_paths();
            let confirmed = plan.confirm();
            let prefix = if local { "organize" } else { "ai" };
            let task_id = format!("{prefix}:{}", uuid::Uuid::new_v4());
            let submitted_id = task_id.clone();
            let context_store = self.services.store.clone();
            let title = crate::views::archive::provider_task_title(
                &self.t("智能整理", "Smart Organize"),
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
                    self.dialog_error = Some(crate::i18n::tr("已有相同的 AI 任务正在运行"))
                }
                Err(error) => self.dialog_error = Some(crate::i18n::display_error(error)),
            }
            cx.notify();
            return;
        }
        if !self.uses_ai_instruction() {
            self.preview_local_rule(cx);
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
        let targets = self.organize_root().into_iter().collect::<Vec<_>>();
        let instruction = self.input("instruction", cx);
        if instruction.trim().is_empty() {
            self.dialog_error = Some(crate::i18n::tr("请描述想怎样整理文件"));
            cx.notify();
            return;
        }
        let service = self.services.ai.clone();
        let Some(provider) = self.organize_provider().cloned() else {
            return;
        };
        let store = self.services.store.clone();
        let cancel = self.ai_cancel.clone();
        self.ai_generation += 1;
        let generation = self.ai_generation;
        self.dialog_busy = true;
        self.dialog_error = None;
        self.job(
            move || {
                // 不把已授权的选区转交给另一窗口刚改过的模型或地址。
                if store.load_settings()?.string("aiActiveProvider") != provider.id
                    || !service.providers()?.contains(&provider)
                {
                    return Err("AI 提供商已变更，请重新打开智能整理并核对模型。".into());
                }
                let inputs = ApprovedInputs::capture(&sources, &targets)
                    .map_err(crate::i18n::UiError::from)?;
                service
                    .generate(&provider, &inputs, &instruction, &cancel)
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
    pub(crate) fn notify_connection_change(&mut self, cx: &mut Context<Self>) {
        // 本窗口的保存也会使先前发出的连接列表读取过期。
        self.connections_generation = self.connections_generation.wrapping_add(1);
        let profile = self.paths.data.clone();
        let source = cx.entity_id();
        let windows = cx.global::<super::native::Windows>().0.clone();
        cx.defer(move |cx| {
            for (_, weak) in windows {
                if weak.entity_id() == source {
                    continue;
                }
                let _ = weak.update(cx, |other, cx| {
                    if other.paths.data == profile {
                        other.bootstrap_connections(cx);
                    }
                });
            }
        });
    }

    pub(crate) fn sort_connections(&mut self) {
        self.remote_connections.sort_by(|a, b| {
            b.activity_at_ms
                .cmp(&a.activity_at_ms)
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.id.cmp(&b.id))
        });
    }

    pub(crate) fn remember_remote_open(&self, id: String, revision: u64, cx: &mut Context<Self>) {
        let service = self.services.remote.clone();
        let saved_id = id.clone();
        self.job(
            move || Ok(service.record_open(&saved_id, revision)?),
            move |this, result, cx| match result {
                Ok(Some(time)) => {
                    if let Some(row) = this.remote_connections.iter_mut().find(|row| {
                        row.id == id && row.revision == revision && row.activity_at_ms < time
                    }) {
                        row.activity_at_ms = time;
                        this.sort_connections();
                        this.notify_connection_change(cx);
                    }
                }
                Ok(None) => (),
                Err(error) => this.error = Some(error),
            },
            cx,
        );
    }

    pub(crate) fn remote_protocol(&self, cx: &App) -> RemoteProtocol {
        self.input("host", cx)
            .trim()
            .split_once("://")
            .and_then(|(scheme, _)| RemoteProtocol::from_scheme(scheme))
            .unwrap_or(self.remote_draft.connection.protocol)
    }

    fn remote_config(&self, cx: &App) -> Result<RemoteConnection, String> {
        let protocol = self.remote_protocol(cx);
        let mut config = RemoteConnection::from_address(
            &self.input("remote-name", cx),
            protocol,
            &self.input("host", cx),
        )
        .map_err(|_| {
            self.t(
                "请检查服务器地址。账号和密码请分开填写。",
                "Check the server address. Enter the username and password separately.",
            )
        })?;
        let port = self.input("port", cx);
        if !port.trim().is_empty() {
            config.port = port
                .trim()
                .parse::<u16>()
                .ok()
                .filter(|p| *p > 0)
                .ok_or_else(|| crate::i18n::tr("端口必须为 1–65535"))?;
        }
        config.username = self.input("username", cx);
        let path = self.input("remote-path", cx);
        if !path.is_empty() && !(protocol == RemoteProtocol::Smb && path == "/") {
            config.base_path = path;
        }
        if let RemoteEditor::Edit(saved) = &self.remote_editor {
            if saved.protocol != protocol {
                return Err(self.t(
                    "更换协议请新建连接。",
                    "Create a new connection to change the protocol.",
                ));
            }
            config = RemoteConnection {
                name: config.name,
                host: config.host,
                port: config.port,
                username: config.username,
                base_path: config.base_path,
                ..saved.as_ref().clone()
            };
        } else if protocol == RemoteProtocol::Smb
            && let Some(saved) = self.remote_connections.iter().find(|saved| {
                saved.protocol == protocol
                    && saved.host == config.host
                    && saved.port == config.port
                    && saved.base_path == config.base_path
                    && saved.username == config.username
            })
        {
            config.id = saved.id.clone();
            config.revision = saved.revision;
            config.created_at_ms = saved.created_at_ms;
        }
        config
            .validate()
            .map_err(|error| crate::i18n::app_error(&error))?;
        Ok(config)
    }

    pub fn connect_remote(&mut self, test_only: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || !self.remote_editor.is_form() {
            return;
        }
        self.remote_draft.tested = false;
        let config = match self.remote_config(cx) {
            Ok(config) => config,
            Err(error) => {
                self.dialog_error = Some(error);
                cx.notify();
                return;
            }
        };
        if config.protocol == RemoteProtocol::Smb {
            if !test_only {
                self.connect_smb(config, window, cx);
            }
            return;
        }
        let service = self.services.remote.clone();
        let trust = self.remote_draft.host_key.take();
        let checking_key = config.protocol == RemoteProtocol::Sftp && trust.is_none();
        let (generation, cancel) = self.remote_draft.begin(if test_only || checking_key {
            RemoteWork::Test
        } else {
            RemoteWork::Save
        });
        let password = if checking_key {
            String::new()
        } else {
            let value = self.input("password", cx);
            if !test_only {
                self.form["password"].update(cx, |input, cx| input.set_value("", window, cx));
            }
            value
        };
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
                            .detect_host_key(&config, &cancel)
                            .map(|key| (None, Some(key)))
                            .map_err(crate::i18n::UiError::from);
                    }
                }
                // 草稿未通过时，保留已保存的配置与凭据。
                let change = || {
                    if password.is_empty() {
                        SecretChange::Keep
                    } else {
                        SecretChange::Set(SecretString::new(&password))
                    }
                };
                service
                    .test_draft(&config, change(), &cancel)
                    .map_err(crate::i18n::UiError::from)?;
                if test_only {
                    return Ok((None, None));
                }
                cancel.check().map_err(crate::i18n::UiError::from)?;
                let config = service
                    .save(config, change())
                    .map_err(crate::i18n::UiError::from)?;
                Ok((Some(config), None))
            },
            move |this, result, cx| {
                if !this.remote_draft.accepts(generation) || this.dialog != Some(Dialog::Remote) {
                    return;
                }
                this.remote_draft.work = None;
                this.dialog_busy = false;
                match result {
                    Ok((Some(config), _)) => {
                        let location = Location::Remote {
                            connection: ConnectionId(config.id.clone()),
                            path: config.base_path.clone(),
                        };
                        this.remote_connections
                            .retain(|saved| saved.id != config.id);
                        this.remote_connections.push(config);
                        this.sort_connections();
                        this.notify_connection_change(cx);
                        this.remote_editor = RemoteEditor::New;
                        this.page = crate::state::Page::Files;
                        this.tab_mut().navigate(location, true);
                        this.dialog = None;
                        this.load_active(cx);
                    }
                    Ok((_, Some(key))) => this.remote_draft.host_key = Some(key),
                    Ok((None, None)) => this.remote_draft.tested = true,
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
    }
}
