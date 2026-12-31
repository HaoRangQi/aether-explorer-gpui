use super::*;
use crate::state::remotes::SecretIntent;
use RemoteProtocol::*;
use aether_core::remote::RemoteAuth;

pub(super) fn protocol_name(protocol: RemoteProtocol) -> &'static str {
    match protocol {
        Sftp => "SFTP",
        Smb => "SMB",
        WebDavHttps => "WebDAV HTTPS",
        WebDavHttp => "WebDAV HTTP",
        Ftp => "FTP",
    }
}

impl Explorer {
    fn select_protocol(
        &mut self,
        protocol: RemoteProtocol,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy
            || !matches!(self.remote_editor, RemoteEditor::New)
            || protocol == self.remote_protocol(cx)
        {
            return;
        }
        let host = self.input("host", cx);
        if let Some((_, address)) = host.trim().split_once("://") {
            self.form["host"].update(cx, |input, cx| {
                input.set_value(address.to_string(), window, cx)
            });
        }
        self.remote_draft.connection.protocol = protocol;
        self.remote_draft.connection.auth_method = RemoteAuth::Password;
        self.remote_draft.invalidate();
        self.dialog_error = None;
        for field in ["port", "password", "remote-key"] {
            self.form[field].update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }

    pub(super) fn remote_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let protocol = self.remote_protocol(cx);
        let address = self.input("host", cx);
        let endpoint = if address.contains([':', '/']) {
            RemoteConnection::from_address("", protocol, &address).ok()
        } else {
            None
        };
        let port = endpoint
            .as_ref()
            .map_or(protocol.default_port(), |c| c.port);
        let path = endpoint
            .map(|c| c.base_path)
            .unwrap_or_else(|| "/".to_owned());
        let busy = self.dialog_busy;
        let mut hint = match protocol {
            Smb => self.t("填服务器名可选择共享，也可直接填 smb://server/share。", "Enter a server to choose a share, or paste smb://server/share."),
            Sftp => self.t("只读浏览。首次连接前，请核对服务器的 SSH 指纹。", "Read-only access. Verify the SSH fingerprint before connecting."),
            WebDavHttps => self.t("只读浏览。可直接粘贴完整的 HTTPS 目录地址。", "Read-only access. You can paste the full HTTPS folder address."),
            Ftp | WebDavHttp => self.t("此协议不加密账号、密码和文件内容。请只在可信网络使用。", "This protocol sends credentials and files unencrypted. Use a trusted network only."),
        };
        let tested = self.remote_draft.tested;
        if tested {
            hint = self.t(
                "连接测试成功，尚未保存。",
                "Connection successful. Changes not saved.",
            );
        }
        let editing = matches!(self.remote_editor, RemoteEditor::Edit(_));
        let advanced = self.remote_draft.advanced;
        let port_text = self.input("port", cx);
        let path_text = self.input("remote-path", cx);
        let shown_port = if port_text.is_empty() {
            port.to_string()
        } else {
            port_text
        };
        let shown_path = if path_text.is_empty() {
            path.clone()
        } else {
            path_text
        };
        let saved_secret =
            matches!(&self.remote_editor, RemoteEditor::Edit(c) if c.secret_id.is_some());
        let auth = if protocol == Sftp {
            self.remote_draft.connection.auth_method
        } else {
            RemoteAuth::Password
        };
        let field = |id: &'static str, key: &'static str, label: String| {
            TextField::new(id, &self.form[key])
                .disabled(busy)
                .label(label)
                .outlined()
                .float_label(true)
                .w_full()
                .min_w_0()
        };
        let row = || div().w_full().flex().items_center().gap_3();
        let half = || div().flex_1().min_w_0();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                field(
                    "remote-host",
                    "host",
                    self.t("服务器名称或完整地址", "Server name or full address"),
                )
                .leading_icon(icon("dns"))
                .placeholder(match protocol {
                    Smb => "smb://server/share",
                    Sftp => "sftp://files.example.com",
                    WebDavHttps => "https://cloud.example.com/dav",
                    WebDavHttp => "http://server/dav",
                    Ftp => "ftp://files.example.com",
                })
                .map(|field| crate::ui_test::probe("remote-host", field)),
            )
            .when(!editing, |form| {
                form.child(
                    ConnectedButtonGroup::new("remote-protocol", self.t("连接协议", "Protocol"))
                        .options(
                            [Sftp, Smb, WebDavHttps, WebDavHttp, Ftp]
                                .map(|p| (p.scheme(), protocol_name(p))),
                        )
                        .selected(protocol.scheme())
                        .required(true)
                        .segmented()
                        .disabled(busy)
                        .on_change(cx.listener(|this, scheme: &SharedString, window, cx| {
                            if let Some(protocol) = RemoteProtocol::from_scheme(scheme) {
                                this.select_protocol(protocol, window, cx);
                            }
                        }))
                        .map(|group| crate::ui_test::probe("remote-protocol", group)),
                )
            })
            .when(protocol == Sftp, |form| {
                form.child(
                    ConnectedButtonGroup::new("remote-auth", self.t("认证方式", "Authentication"))
                        .options([
                            ("password", tr("密码")),
                            ("key", self.t("私钥", "Private key")),
                            ("agent", "SSH Agent".to_owned()),
                        ])
                        .selected(match auth {
                            RemoteAuth::Password => "password",
                            RemoteAuth::PrivateKey => "key",
                            RemoteAuth::Agent => "agent",
                        })
                        .required(true)
                        .segmented()
                        .disabled(busy)
                        .on_change(cx.listener(|this, value: &SharedString, window, cx| {
                            let auth = match value.as_ref() {
                                "key" => RemoteAuth::PrivateKey,
                                "agent" => RemoteAuth::Agent,
                                _ => RemoteAuth::Password,
                            };
                            if this.dialog_busy || auth == this.remote_draft.connection.auth_method
                            {
                                return;
                            }
                            this.remote_draft.connection.auth_method = auth;
                            this.remote_draft.invalidate();
                            this.dialog_error = None;
                            this.form["password"]
                                .update(cx, |input, cx| input.set_value("", window, cx));
                            cx.notify();
                        }))
                        .map(|group| crate::ui_test::probe("remote-auth", group)),
                )
            })
            .when(auth == RemoteAuth::PrivateKey, |form| {
                form.child(
                    field(
                        "remote-key-path",
                        "remote-key",
                        self.t("私钥文件的绝对路径", "Absolute path to private key"),
                    )
                    .leading_icon(icon("key"))
                    .map(|field| crate::ui_test::probe("remote-key-path", field)),
                )
            })
            .child(
                row()
                    .child(half().child(
                        field("remote-user", "username", tr("用户名")).leading_icon(icon("person")),
                    ))
                    .when(auth != RemoteAuth::Agent, |row| {
                        row.child(
                            half().child(
                                field(
                                    "remote-password",
                                    "password",
                                    if auth == RemoteAuth::PrivateKey {
                                        self.t("私钥口令（可选）", "Passphrase (optional)")
                                    } else {
                                        tr("密码")
                                    },
                                )
                                .leading_icon(icon("lock"))
                                .input_type(TextFieldInputType::Password)
                                .when(saved_secret, |f| {
                                    f.placeholder(self.t(
                                        "留空沿用已保存的凭据",
                                        "Leave blank to keep saved credentials",
                                    ))
                                })
                                .map(|field| crate::ui_test::probe("remote-password", field)),
                            ),
                        )
                    }),
            )
            .when(saved_secret, |form| {
                let confirm = self.remote_draft.secret == SecretIntent::Clear;
                form.child(
                    row()
                        .child(
                            MaterialButton::new("remote-forget")
                                .variant(ButtonVariant::Text)
                                .button_size(ButtonSize::Small)
                                .disabled(busy)
                                .child(if confirm {
                                    self.t(
                                        "确认清除已保存的凭据",
                                        "Confirm removal of saved credentials",
                                    )
                                } else {
                                    self.t("清除已保存的凭据…", "Forget saved credentials…")
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.clear_saved_remote_secret(window, cx)
                                }))
                                .map(|button| crate::ui_test::probe("remote-forget", button)),
                        )
                        .when(confirm, |row| {
                            row.child(
                                MaterialButton::new("remote-keep")
                                    .variant(ButtonVariant::Text)
                                    .button_size(ButtonSize::Small)
                                    .child(tr("取消"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.remote_draft.secret = SecretIntent::Keep;
                                        cx.notify();
                                    })),
                            )
                        }),
                )
            })
            .child(
                row()
                    .child(crate::ui_test::probe(
                        "remote-advanced",
                        MaterialButton::new("remote-advanced")
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::Small)
                            .disabled(busy)
                            .icon(icon(if advanced {
                                "expand_less"
                            } else {
                                "expand_more"
                            }))
                            .labeled(self.t("端口、目录与名称", "Port, path and name"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.remote_draft.advanced = !this.remote_draft.advanced;
                                cx.notify();
                            })),
                    ))
                    .when(!advanced, |row| {
                        row.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(12.))
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(format!(
                                    "{shown_port} · {shown_path} {}",
                                    self.input("remote-name", cx)
                                )),
                        )
                    }),
            )
            .when(advanced, |form| {
                form.child(
                    row()
                        .child(
                            div()
                                .w(px(98.))
                                .flex_shrink_0()
                                .child(crate::ui_test::probe(
                                    "remote-port",
                                    field("remote-port", "port", tr("端口"))
                                        .placeholder(port.to_string()),
                                )),
                        )
                        .child(
                            half().child(
                                field(
                                    "remote-path",
                                    "remote-path",
                                    if protocol == Smb {
                                        self.t("共享目录", "Share path")
                                    } else {
                                        tr("起始目录")
                                    },
                                )
                                .placeholder(
                                    if protocol == Smb && path == "/" {
                                        self.t("连接后选择", "Choose on connect")
                                    } else {
                                        path
                                    },
                                ),
                            ),
                        )
                        .child(
                            half().child(
                                field("remote-name", "remote-name", tr("连接名称")).placeholder(
                                    self.t("默认使用服务器名", "Defaults to server name"),
                                ),
                            ),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(
                        icon(if tested {
                            "check_circle"
                        } else if matches!(protocol, Ftp | WebDavHttp) {
                            "warning"
                        } else {
                            "info"
                        })
                        .size(px(18.)),
                    )
                    .when(editing, |d| {
                        d.child(
                            div()
                                .flex_shrink_0()
                                .font_weight(FontWeight::MEDIUM)
                                .child(protocol_name(protocol)),
                        )
                    })
                    .child(div().flex_1().child(hint)),
            )
            .when_some(self.remote_draft.host_key.as_ref(), |d, key| {
                d.child(
                    div()
                        .p_3()
                        .rounded(px(12.))
                        .bg(color(ColorRole::TERTIARY_CONTAINER))
                        .text_color(color(ColorRole::ON_TERTIARY_CONTAINER))
                        .child(format!(
                            "{} · {}\n{}\n{}",
                            self.t("SSH 指纹", "SSH fingerprint"),
                            key.algorithm,
                            key.fingerprint,
                            self.t(
                                "请与服务器管理员提供的指纹核对。",
                                "Check this fingerprint with the server administrator."
                            )
                        )),
                )
            })
            .into_any_element()
    }
}
