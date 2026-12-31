use super::*;
mod form;
mod history;
use aether_core::remote::{RemoteConnection, RemoteProtocol};
pub(in crate::views) use history::protocol_icon;

#[derive(Default)]
pub(crate) enum RemoteEditor {
    #[default]
    New,
    List,
    Edit(Box<RemoteConnection>),
    Delete(Box<RemoteConnection>),
}

impl RemoteEditor {
    pub(crate) fn is_form(&self) -> bool {
        matches!(self, Self::New | Self::Edit(_))
    }
}

impl Explorer {
    pub(crate) fn reset_remote_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.remote_editor = RemoteEditor::New;
        self.remote_draft.advanced = false;
        self.assets.dialog_scroll.set_offset(Point::default());
        self.remote_draft.connection.protocol = RemoteProtocol::Sftp;
        self.remote_draft.connection.auth_method = aether_core::remote::RemoteAuth::Password;
        self.remote_draft.invalidate();
        self.dialog_error = None;
        for field in [
            "remote-name",
            "host",
            "username",
            "password",
            "remote-key",
            "port",
            "remote-path",
        ] {
            self.form[field].update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }

    pub(crate) fn edit_remote(
        &mut self,
        config: RemoteConnection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reset_remote_form(window, cx);
        self.remote_draft.connection.protocol = config.protocol;
        self.remote_draft.connection.auth_method = config.auth_method;
        for (field, value) in [
            ("remote-name", config.name.clone()),
            ("host", config.host.clone()),
            ("username", config.username.clone()),
            (
                "remote-key",
                config
                    .private_key_path
                    .as_deref()
                    .map(|path| path.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            ),
            (
                "port",
                if config.port == config.protocol.default_port() {
                    String::new()
                } else {
                    config.port.to_string()
                },
            ),
            (
                "remote-path",
                if config.base_path == "/" {
                    String::new()
                } else {
                    config.base_path.clone()
                },
            ),
        ] {
            self.form[field].update(cx, |input, cx| input.set_value(value, window, cx));
        }
        self.remote_editor = RemoteEditor::Edit(Box::new(config));
        self.remote_draft.advanced = true;
        self.form["host"].focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    pub(super) fn remote_back_available(&self) -> bool {
        !self.dialog_busy
            && !self.remote_connections.is_empty()
            && !matches!(self.remote_editor, RemoteEditor::List)
    }

    pub(super) fn show_saved_remotes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reset_remote_form(window, cx);
        self.remote_editor = RemoteEditor::List;
        self.form["remote-search"]
            .focus_handle(cx)
            .focus(window, cx);
    }

    pub(super) fn remote_content(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.remote_editor {
            RemoteEditor::List => self.saved_remotes(cx),
            RemoteEditor::Delete(config) => self.remove_summary(config),
            _ => self.remote_form(cx),
        }
    }

    pub(super) fn remove_remote(&mut self, config: RemoteConnection, cx: &mut Context<Self>) {
        let service = self.services.remote.clone();
        self.dialog_busy = true;
        let (generation, _) = self
            .remote_draft
            .begin(crate::state::remotes::RemoteWork::Delete);
        self.job(
            move || {
                service
                    .delete(&config)
                    .map_err(crate::i18n::UiError::from)?;
                Ok(config.id)
            },
            move |this, result, cx| {
                if !this.remote_draft.accepts(generation) {
                    return;
                }
                this.remote_draft.work = None;
                this.dialog_busy = false;
                this.remote_editor = RemoteEditor::List;
                this.assets.dialog_scroll.set_offset(Point::default());
                match result {
                    Ok(id) => {
                        this.remote_connections.retain(|old| old.id != id);
                        this.notify_connection_change(cx);
                        if this.remote_connections.is_empty() {
                            this.dialog = None;
                        }
                        this.show_notice(this.t("已移除连接", "Connection removed"), cx);
                    }
                    Err(error) => {
                        this.dialog_error = Some(error);
                        this.bootstrap_connections(cx);
                    }
                }
            },
            cx,
        );
    }
}
