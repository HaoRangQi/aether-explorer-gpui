use super::{form::protocol_name, *};
use aether_core::{ConnectionId, Location};

const ROW_HEIGHT: f32 = 66.;

pub(in crate::views) fn protocol_icon(protocol: RemoteProtocol) -> &'static str {
    match protocol {
        RemoteProtocol::Smb => "folder_shared",
        RemoteProtocol::Sftp => "terminal",
        RemoteProtocol::Ftp => "dns",
        RemoteProtocol::WebDavHttp | RemoteProtocol::WebDavHttps => "cloud",
    }
}

fn endpoint(config: &RemoteConnection) -> String {
    let mut address = if config.host.contains(':') && !config.host.starts_with('[') {
        format!("[{}]", config.host)
    } else {
        config.host.clone()
    };
    if config.port != config.protocol.default_port() {
        address.push_str(&format!(":{}", config.port));
    }
    if !matches!(config.base_path.as_str(), "" | "/") {
        address.push('/');
        address.push_str(config.base_path.trim_start_matches('/'));
    }
    if !config.username.is_empty() {
        address = format!("{}@{address}", config.username);
    }
    address
}

fn matches_query(config: &RemoteConnection, query: &str) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    let text = format!(
        "{} {} {}://{} {} {}",
        config.name,
        protocol_name(config.protocol),
        config.protocol.scheme(),
        config.host,
        endpoint(config),
        config.port
    )
    .to_lowercase();
    query
        .split_whitespace()
        .all(|part| text.contains(&part.to_lowercase()))
}

impl Explorer {
    fn open_saved_remote(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || !matches!(self.remote_editor, RemoteEditor::List) {
            return;
        }
        let Some(row) = self
            .remote_connections
            .iter()
            .find(|c| c.id == id && c.enabled)
        else {
            return;
        };
        let location = Location::Remote {
            connection: ConnectionId(row.id.clone()),
            path: row.base_path.clone(),
        };
        self.close_dialog(window, cx);
        self.navigate(location, window, cx);
    }

    pub(in crate::views::dialogs) fn connect_search_result(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let query = self.input("remote-search", cx);
        let mut matches = self
            .remote_connections
            .iter()
            .filter(|c| matches_query(c, &query));
        if let Some(row) = matches.next()
            && matches.next().is_none()
        {
            self.open_saved_remote(&row.id.clone(), window, cx);
        }
    }

    fn remote_identity(&self, config: &RemoteConnection) -> impl IntoElement + use<> {
        let detail = color(ColorRole::ON_SURFACE_VARIANT);
        let symbol = protocol_icon(config.protocol);
        div()
            .flex()
            .items_center()
            .flex_1()
            .min_w_0()
            .gap_3()
            .child(
                div()
                    .size(px(40.))
                    .flex_shrink_0()
                    .rounded(px(12.))
                    .bg(color(ColorRole::SECONDARY_CONTAINER))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        icon(symbol)
                            .size(px(22.))
                            .color(color(ColorRole::ON_SECONDARY_CONTAINER)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_size(px(15.))
                                    .child(config.name.clone()),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_color(detail)
                                    .text_size(px(12.))
                                    .child(protocol_name(config.protocol)),
                            ),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(13.))
                            .text_color(detail)
                            .child(endpoint(config)),
                    ),
            )
    }

    pub(super) fn remove_summary(&self, config: &RemoteConnection) -> AnyElement {
        div().flex().flex_col().gap_4().child(self.remote_identity(config))
            .child(self.t("仅移除本机保存的连接，不会删除服务器上的文件或卸载共享。", "Removes this saved connection only. Server files and mounted shares are unaffected."))
            .into_any_element()
    }

    fn saved_remote_row(
        &self,
        index: usize,
        config: &RemoteConnection,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let edit = config.clone();
        let delete = config.clone();
        let id = config.id.clone();
        let detail = color(ColorRole::ON_SURFACE_VARIANT);
        let label = |text: String| {
            format!(
                "{text} {} · {} · {}",
                config.name,
                protocol_name(config.protocol),
                endpoint(config)
            )
        };
        div()
            .flex()
            .items_center()
            .gap_1()
            .flex_shrink_0()
            .h(px(ROW_HEIGHT))
            .min_w_0()
            .when(index > 0, |d| {
                d.border_t_1()
                    .border_color(color(ColorRole::OUTLINE_VARIANT))
            })
            .child(self.remote_identity(config))
            .child(
                div()
                    .flex_shrink_0()
                    .ml_2()
                    .text_size(px(12.))
                    .text_color(detail)
                    .mr_2()
                    .child(crate::views::home::recent_time(
                        Some(config.activity_at_ms),
                        self.language,
                    )),
            )
            .child(
                MaterialButton::new(format!("connect-remote:{id}"))
                    .variant(ButtonVariant::Tonal)
                    .button_size(ButtonSize::Small)
                    .disabled(!config.enabled)
                    .accessibility_label(label(self.t("连接", "Connect")))
                    .child(if config.enabled {
                        self.t("连接", "Connect")
                    } else {
                        self.t("已停用", "Disabled")
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_saved_remote(&id, window, cx)
                    }))
                    .map(|b| crate::ui_test::probe(("connect-remote", index), b)),
            )
            .child(
                IconButton::new(
                    format!("edit-remote:{}", config.id),
                    icon("edit"),
                    label(self.t("编辑", "Edit")),
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.edit_remote(edit.clone(), window, cx)
                }))
                .map(|b| crate::ui_test::probe(("edit-remote", index), b)),
            )
            .child(
                IconButton::new(
                    format!("remove-remote:{}", config.id),
                    icon("delete_outline"),
                    label(self.t("移除", "Remove")),
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.remote_editor = RemoteEditor::Delete(Box::new(delete.clone()));
                    this.assets.dialog_scroll.set_offset(Point::default());
                    this.dialog_error = None;
                    cx.notify();
                }))
                .map(|b| crate::ui_test::probe(("remove-remote", index), b)),
            )
    }

    pub(super) fn saved_remotes(&self, cx: &mut Context<Self>) -> AnyElement {
        let query = self.input("remote-search", cx);
        let rows: Vec<_> = self
            .remote_connections
            .iter()
            .filter(|row| matches_query(row, &query))
            .collect();
        let scroll = &self.assets.remote_history_scroll;
        let height = px(ROW_HEIGHT * self.remote_connections.len().clamp(1, 4) as f32);
        let search = TextField::new("remote-search", &self.form["remote-search"])
            .label(self.t(
                "搜索名称、地址、账号或协议",
                "Search name, address, username or protocol",
            ))
            .leading_icon(icon("search"))
            .density(TextFieldDensity::Compact)
            .outlined()
            .w_full()
            .when(!query.is_empty(), |field| {
                field.trailing_icon(
                    IconButton::new(
                        "remote-search-clear",
                        icon("close"),
                        self.t("清除搜索", "Clear search"),
                    )
                    .button_size(ButtonSize::ExtraSmall)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.form["remote-search"]
                            .update(cx, |input, cx| input.set_value("", window, cx));
                        this.form["remote-search"]
                            .focus_handle(cx)
                            .focus(window, cx);
                    }))
                    .map(|b| crate::ui_test::probe("remote-search-clear", b)),
                )
            });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .min_w_0()
            .child(crate::ui_test::probe("remote-search", search))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .text_size(px(13.))
                    .child(format!(
                        "{} · {}",
                        self.t("已保存的连接", "Saved connections"),
                        rows.len()
                    ))
                    .child(
                        if rows.len() == 1 && !query.trim().is_empty() && rows[0].enabled {
                            self.t("按回车连接", "Press Return to connect")
                        } else {
                            self.t("最近使用或保存", "Recently used or saved")
                        },
                    ),
            )
            .child(
                div()
                    .relative()
                    .h(height)
                    .flex_shrink_0()
                    .child(
                        div()
                            .id("saved-remotes")
                            .h_full()
                            .overflow_y_scroll()
                            .track_scroll(scroll)
                            .pr_2()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .when(rows.is_empty(), |d| {
                                d.child(
                                    div()
                                        .py_4()
                                        .text_center()
                                        .child(if self.remote_connections.is_empty() {
                                            self.t("还没有保存的连接", "No saved connections yet")
                                        } else {
                                            self.t("没有匹配的连接", "No matching connections")
                                        })
                                        .map(|d| crate::ui_test::probe("remote-no-matches", d)),
                                )
                            })
                            .children(
                                rows.into_iter()
                                    .enumerate()
                                    .map(|(i, c)| self.saved_remote_row(i, c, cx)),
                            ),
                    )
                    .child(crate::views::scrollbars::on_hover(
                        Scrollbar::vertical(scroll).id("remote-history-scroll"),
                        "remote-history-area",
                    )),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn saved_rows_are_searchable_without_passwords_or_internal_ids() {
        let mut c = RemoteConnection::new("项目归档", RemoteProtocol::WebDavHttps, "::1");
        c.username = "Lin".into();
        c.base_path = "/Project Files".into();
        assert_eq!(endpoint(&c), "Lin@[::1]/Project Files");
        assert!(matches_query(&c, " WebDAV  项目 lin 443 files "));
        assert!(!matches_query(&c, "http://"));
        assert!(!matches_query(&c, &c.id));
        c.port = 9443;
        assert_eq!(endpoint(&c), "Lin@[::1]:9443/Project Files");
        assert!(matches_query(&c, "9443"));
        assert!(!matches_query(&c, "lin 445"));
    }
}
