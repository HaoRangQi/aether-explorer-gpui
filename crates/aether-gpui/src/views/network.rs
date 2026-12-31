use crate::app::{Dialog, Explorer};
use crate::state::remotes::RemoteWork;
use crate::views::dialogs::RemoteEditor;
use aether_core::{
    ConnectionId, Location,
    ai::ApprovedInputs,
    remote::{RemoteAuth, RemoteConnection, RemoteProtocol},
    secrets::{SecretChange, SecretString},
};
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
        use super::ai_settings::Scope;
        match self.ai_settings.scope {
            Scope::Software => return self.run_software_action(window, cx),
            Scope::Find => return self.organize_search(cx),
            Scope::Folders => return self.submit_folders(window, cx),
            Scope::Organize => (),
        }
        if self.ai_plan.is_some() {
            return self.submit_reviewed_plan(window, cx);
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
                let settings =
                    super::ai_settings::checked_provider_settings(&store, &service, &provider)?;
                let inputs = ApprovedInputs::capture(&sources, &targets)
                    .map_err(crate::i18n::UiError::from)?;
                service
                    .generate(&provider, &inputs, &instruction, &cancel)
                    .map(|plan| (plan, settings))
                    .map_err(crate::i18n::UiError::from)
            },
            move |this, result, cx| {
                if this.ai_generation != generation {
                    return;
                }
                this.dialog_busy = false;
                if this.dialog != Some(Dialog::AI) {
                    return;
                }
                match result {
                    Ok((plan, settings)) => {
                        // 其他窗口更换提供商后，重新同意过的模型可能属于新一版设置。
                        // 收藏编号时必须沿用刚刚核对的版本，不能把旧提供商写回去。
                        this.receive_workbench_settings(settings, cx);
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
        if protocol == RemoteProtocol::Sftp {
            config.auth_method = self.remote_draft.connection.auth_method;
            config.private_key_path = if config.auth_method == RemoteAuth::PrivateKey {
                let value = self.input("remote-key", cx);
                let path = std::path::PathBuf::from(&value);
                if !path.is_absolute() || value.contains(['\0', '\n', '\r']) {
                    return Err(self.t(
                        "请输入私钥文件的绝对路径。",
                        "Enter the absolute path to the private key.",
                    ));
                }
                // 原路径可能不是 UTF-8，未编辑时沿用已保存的原始路径。
                Some(
                    config
                        .private_key_path
                        .filter(|old| old.to_string_lossy() == value)
                        .unwrap_or(path),
                )
            } else {
                None
            };
        }
        config
            .validate()
            .map_err(|error| crate::i18n::app_error(&error))?;
        Ok(config)
    }

    pub(in crate::views) fn clear_saved_remote_secret(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::state::remotes::SecretIntent;
        let RemoteEditor::Edit(saved) = &self.remote_editor else {
            return;
        };
        if self.dialog_busy || saved.secret_id.is_none() {
            return;
        }
        if self.remote_draft.secret != SecretIntent::Clear {
            self.remote_draft.secret = SecretIntent::Clear;
            cx.notify();
            return;
        }
        // 只针对原记录和原修订清除凭据，不发送网络请求或顺带保存表单。
        let original = saved.as_ref().clone();
        self.remote_draft.invalidate();
        let (generation, _) = self.remote_draft.begin(RemoteWork::Save);
        self.dialog_busy = true;
        self.dialog_error = None;
        self.form["password"].update(cx, |input, cx| input.set_value("", window, cx));
        let service = self.services.remote.clone();
        self.job(
            move || {
                service
                    .save(original, SecretChange::Clear)
                    .map_err(crate::i18n::UiError::from)
            },
            move |this, result, cx| {
                if !this.remote_draft.accepts(generation) || this.dialog != Some(Dialog::Remote) {
                    return;
                }
                this.remote_draft.work = None;
                this.dialog_busy = false;
                match result {
                    Ok(updated) => {
                        this.remote_connections.retain(|c| c.id != updated.id);
                        this.remote_connections.push(updated.clone());
                        this.remote_editor = RemoteEditor::Edit(Box::new(updated));
                        this.sort_connections();
                        this.notify_connection_change(cx);
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
        cx.notify();
    }

    pub fn connect_remote(&mut self, test_only: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || !self.remote_editor.is_form() {
            return;
        }
        self.remote_draft.secret = crate::state::remotes::SecretIntent::Keep;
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
        let password = if checking_key || config.auth_method == RemoteAuth::Agent {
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
