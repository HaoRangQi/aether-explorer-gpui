use super::*;
use aether_core::settings::toolbar::ToolbarItem;

impl Explorer {
    pub(super) fn render_sidebar_toolbar(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = location_title(&self.tab().pane().location);
        let tokens = theme::tokens();
        let count = self.tab().pane().projected.indices.len();
        let compact = f32::from(window.viewport_size().width) < 1100.;
        let searching = self.search_input.focus_handle(cx).is_focused(window)
            || !self.tab().browser().query.is_empty();
        let title_row = div()
            .id("skin-directory-title")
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
        let navigation = div()
            .id("navigation-row")
            .min_h(theme::text_size(54.))
            .px_3()
            .gap_1()
            .border_y_1()
            .border_color(tokens.divider)
            .flex()
            .items_center()
            .child(
                IconButton::new("back", icon("arrow_back"), self.t("后退", "Back"))
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(self.tab().browser().history_index == 0)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.navigate_history(-1, window, cx)),
                    ),
            )
            .child(
                IconButton::new("forward", icon("arrow_forward"), self.t("前进", "Forward"))
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(
                        self.tab().browser().history_index + 1
                            >= self.tab().browser().history.len(),
                    )
                    .on_click(
                        cx.listener(|this, _, window, cx| this.navigate_history(1, window, cx)),
                    ),
            )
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
            .child(self.render_address(cx))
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
                    "vertical_split",
                    "双栏布局",
                    "Dual pane layout",
                    false,
                    Some(self.tab().is_dual()),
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
            .child(title_row)
            .child(navigation)
            .when(searching && compact, |d| {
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
