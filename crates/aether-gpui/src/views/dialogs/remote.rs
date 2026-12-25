use super::*;
use aether_core::remote::{RemoteConnection, RemoteProtocol};

#[derive(Default)]
pub(crate) enum RemoteEditor {
    #[default]
    New,
    List,
    Edit(Box<RemoteConnection>),
    Delete(Box<RemoteConnection>),
}

impl RemoteEditor {
    pub(super) fn is_form(&self) -> bool {
        matches!(self, Self::New | Self::Edit(_))
    }
}

impl Explorer {
    pub(crate) fn reset_remote_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.remote_editor = RemoteEditor::New;
        self.remote_draft.invalidate();
        self.dialog_error = None;
        for field in [
            "remote-name",
            "host",
            "username",
            "password",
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
        let scheme = match config.protocol {
            RemoteProtocol::Smb => "smb",
            RemoteProtocol::Sftp => "sftp",
            RemoteProtocol::Ftp => "ftp",
            RemoteProtocol::WebDavHttp => "http",
            RemoteProtocol::WebDavHttps => "https",
        };
        let address = if config.protocol == RemoteProtocol::Smb {
            match config.smb_url() {
                Ok(url) => url,
                Err(error) => {
                    self.dialog_error = Some(crate::i18n::app_error(&error));
                    cx.notify();
                    return;
                }
            }
        } else {
            format!("{scheme}://{}", config.host)
        };
        self.reset_remote_form(window, cx);
        for (field, value) in [
            ("remote-name", config.name.clone()),
            ("host", address),
            ("username", config.username.clone()),
            (
                "port",
                if config.protocol == RemoteProtocol::Smb {
                    String::new()
                } else {
                    config.port.to_string()
                },
            ),
            (
                "remote-path",
                if config.protocol == RemoteProtocol::Smb {
                    String::new()
                } else {
                    config.base_path.clone()
                },
            ),
        ] {
            self.form[field].update(cx, |input, cx| input.set_value(value, window, cx));
        }
        self.remote_editor = RemoteEditor::Edit(Box::new(config));
        cx.notify();
    }

    pub(super) fn saved_remote_button(&self, cx: &mut Context<Self>) -> AnyElement {
        MaterialButton::new("saved-remotes")
            .variant(ButtonVariant::Text)
            .icon(icon("dns"))
            .disabled(self.dialog_busy)
            .child(format!(
                "{} ({})",
                self.t("已保存的连接", "Saved connections"),
                self.remote_connections.len()
            ))
            .on_click(cx.listener(|this, _, window, cx| {
                this.reset_remote_form(window, cx);
                this.remote_editor = RemoteEditor::List;
            }))
            .map(|button| crate::ui_test::probe("saved-remotes", button))
            .into_any_element()
    }

    pub(super) fn saved_remotes(&self, cx: &mut Context<Self>) -> AnyElement {
        if let RemoteEditor::Delete(config) = &self.remote_editor {
            return div().flex().flex_col().gap_2()
                .child(format!("{} · {}:{}", config.name, config.host, config.port))
                .child(self.t("仅移除本机保存的连接，不会删除服务器上的文件或卸载共享。", "Removes this saved connection only. Server files and mounted shares are unaffected."))
                .into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .gap_2()
            .children(
                self.remote_connections
                    .iter()
                    .enumerate()
                    .map(|(index, config)| {
                        let edit = config.clone();
                        let delete = config.clone();
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(div().truncate().child(config.name.clone()))
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(12.))
                                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(format!(
                                                "{}:{}{}",
                                                config.host, config.port, config.base_path
                                            )),
                                    ),
                            )
                            .child(
                                MaterialButton::new(("edit-remote", index))
                                    .variant(ButtonVariant::Tonal)
                                    .child(self.t("编辑", "Edit"))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.edit_remote(edit.clone(), window, cx)
                                    }))
                                    .map(|button| {
                                        crate::ui_test::probe(("edit-remote", index), button)
                                    }),
                            )
                            .child(
                                MaterialButton::new(("remove-remote", index))
                                    .variant(ButtonVariant::Text)
                                    .tone(ButtonTone::Danger)
                                    .child(self.t("移除", "Remove"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.remote_editor =
                                            RemoteEditor::Delete(Box::new(delete.clone()));
                                        cx.notify();
                                    }))
                                    .map(|button| {
                                        crate::ui_test::probe(("remove-remote", index), button)
                                    }),
                            )
                    }),
            )
            .into_any_element()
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
                this.remote_editor = RemoteEditor::New;
                match result {
                    Ok(id) => {
                        this.remote_connections.retain(|old| old.id != id);
                        this.notify_connection_change(cx);
                        this.dialog = None;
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
