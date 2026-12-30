use super::*;
use aether_core::settings::toolbar::ToolbarItem;
use aether_core::skin_plugins::Shell;

impl Explorer {
    fn workset_toolbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let tab = self.tab();
        let title = tab.workset_title();
        div()
            .h(px(52.))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::skin_begin_window_drag))
            .flex()
            .items_center()
            .px_4()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::BOLD)
                    .text_size(theme::text_size(19.))
                    .child(title),
            )
            .child(self.selection_actions(false, cx))
            .child(self.scene_undo(cx))
            .into_any_element()
    }

    pub(super) fn render_sidebar_toolbar(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shell = self.shell();
        let title = location_title(&self.tab().pane().location);
        let tokens = self.scene_tokens();
        let count = self.tab().pane().projected.indices.len();
        let width = self
            .skin_ui
            .toolbar_width
            .get()
            .unwrap_or_else(|| f32::from(window.viewport_size().width));
        // 保留旧宽窗内联搜索；嵌套工具栏不足以容纳路径和搜索时仍需换行。
        let compact =
            window.viewport_size().width < px(1100.) || width < 760. || self.sidebar.drawer_open;
        let workset = shell == Shell::Workset;
        let expanded = self.tab().visible_browsers().len() > 1;
        let searching = self.search_input.focus_handle(cx).is_focused(window)
            || !self.tab().browser().query.is_empty();
        let title_row = div()
            .id("skin-directory-title")
            .on_mouse_down(MouseButton::Left, cx.listener(Self::skin_begin_window_drag))
            .h(theme::text_size(76.))
            .flex_shrink_0()
            .px_6()
            .gap_3()
            .flex()
            .items_center()
            .bg(tokens.block)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::BOLD)
                    .text_size(theme::text_size(26.))
                    .child(title),
            )
            .child(
                div()
                    .text_size(theme::text_size(13.))
                    .text_color(tokens.secondary)
                    .child(
                        self.t("{count} 项", "{count} items")
                            .replace("{count}", &count.to_string()),
                    ),
            )
            .child(
                MaterialButton::new("file-trays")
                    .variant(ButtonVariant::Tonal)
                    .icon(icon("inventory_2"))
                    .child(self.t("暂存区", "File trays"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        let collect = this.tab().pane().selection_info().can_collect();
                        this.open_file_trays(collect, window, cx);
                    }))
                    .map(|d| crate::ui_test::probe("file-trays", d)),
            )
            .map(|d| crate::ui_test::probe("skin-directory-title", d));
        let transfer = shell == Shell::Transfer && expanded;
        let navigation = div()
            .id("navigation-row")
            .min_h(theme::text_size(54.))
            .px_3()
            .gap_1()
            .border_y_1()
            .border_color(tokens.divider)
            .flex()
            .items_center()
            .when(transfer, |row| {
                let active = if self.tab().visible_browsers()[0] == self.tab().active_browser {
                    "A"
                } else {
                    "B"
                };
                row.child(crate::ui_test::probe(
                    format!("active-side-{active}"),
                    div()
                        .px_2()
                        .py_1()
                        .rounded(px(6.))
                        .font_weight(FontWeight::BOLD)
                        .bg(tokens.inset)
                        .text_color(tokens.text)
                        .child(active),
                ))
            })
            .when(!transfer, |row| {
                row.child(
                    IconButton::new("back", icon("arrow_back"), self.t("后退", "Back"))
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(self.tab().browser().navigation.target(-1).is_none())
                        .on_click(
                            cx.listener(|this, _, window, cx| {
                                this.navigate_history(-1, window, cx)
                            }),
                        ),
                )
                .child(
                    IconButton::new("forward", icon("arrow_forward"), self.t("前进", "Forward"))
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(self.tab().browser().navigation.target(1).is_none())
                        .on_click(
                            cx.listener(|this, _, window, cx| this.navigate_history(1, window, cx)),
                        ),
                )
            })
            .child(
                IconButton::new(
                    "parent",
                    icon("arrow_upward"),
                    self.t("上一级", "Parent folder"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(|this, _, window, cx| {
                    let parent = match &this.tab().pane().location {
                        Location::Snapshot(folder) => folder.parent().map(Location::Snapshot),
                        _ => this
                            .local_directory()
                            .and_then(|p| p.parent().map(|p| Location::Local(p.to_owned()))),
                    };
                    if let Some(parent) = parent {
                        this.navigate(parent, window, cx);
                    }
                })),
            )
            .when(!searching || !compact || shell == Shell::Sidebar, |d| {
                d.child(self.render_address(cx))
            })
            .when(searching && compact && shell != Shell::Sidebar, |d| {
                d.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(self.render_directory_search(true, cx)),
                )
            })
            .when(searching && !compact, |d| {
                d.child(
                    div()
                        .w(px(224.))
                        .flex_shrink_0()
                        .child(self.render_directory_search(true, cx)),
                )
            })
            .child(crate::ui_test::probe(
                "skin-search",
                IconButton::new(
                    // 空输入在按下时失焦收起；不同身份避免抬起又激活打开按钮。
                    if searching {
                        "skin-search-close"
                    } else {
                        "skin-search-open"
                    },
                    icon(if searching { "close" } else { "search" }),
                    if searching {
                        self.t("关闭搜索", "Close search")
                    } else {
                        self.t("搜索当前目录", "Search directory")
                    },
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(move |this, _, window, cx| {
                    if searching {
                        this.close_directory_search(window, cx);
                    } else {
                        this.search_input.focus_handle(cx).focus(window, cx);
                        cx.notify();
                    }
                })),
            ))
            .child(self.render_view_switcher(None, window, cx))
            .child(
                self.toolbar_action_button(
                    "dual-layout",
                    if workset {
                        "view_quilt"
                    } else {
                        "vertical_split"
                    },
                    if workset {
                        "三栏工作区"
                    } else {
                        "双栏布局"
                    },
                    if workset {
                        "Three panes"
                    } else {
                        "Dual pane layout"
                    },
                    false,
                    Some(expanded),
                )
                .on_click(cx.listener(|this, _, _, cx| this.toggle_dual(cx)))
                .map(|d| crate::ui_test::probe("dual-layout", d)),
            )
            .child(self.render_toolbar_action(ToolbarItem::Preview, false, None, cx))
            .child(self.operation_menu(cx));
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .when(shell == Shell::Sidebar, |d| d.child(title_row))
            .when(
                workset && f32::from(window.viewport_size().height) >= 620.,
                |d| d.child(self.workset_toolbar(cx)),
            )
            .when(shell == Shell::Transfer, |d| d.bg(tokens.panel))
            .child(navigation)
            .when(searching && compact && shell == Shell::Sidebar, |d| {
                d.child(
                    div()
                        .px_4()
                        .pb_2()
                        .child(self.render_directory_search(true, cx)),
                )
            })
            .map(|d| crate::ui_test::probe("file-toolbar", d))
            .into_any_element()
    }
}
