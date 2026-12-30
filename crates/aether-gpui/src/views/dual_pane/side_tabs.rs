//! 传送侧标签沿用浏览器、列链和原生导航；外层窗口标签仍管理整组目录。
use super::*;

impl Explorer {
    fn select_side_tab(&mut self, browser: usize, window: &mut Window, cx: &mut Context<Self>) {
        let pane = self.tab_mut().show_side_tab(browser);
        self.pointer.panes.borrow_mut().clear();
        self.activate_file_pane(pane, window, cx);
        self.focus.focus(window, cx);
    }

    fn close_side_tab(&mut self, browser: usize, window: &mut Window, cx: &mut Context<Self>) {
        let active = self.tab().active_browser == browser;
        if !self.tab_mut().close_side_tab(browser) {
            return;
        }
        self.pointer.marquee = None;
        self.pointer.panes.borrow_mut().clear();
        self.pointer.rows.borrow_mut().clear();
        if active {
            self.typeahead.clear();
            self.search_generation += 1;
            self.sync_file_pane(window, cx);
            self.focus.focus(window, cx);
        }
        cx.notify();
    }

    pub(super) fn side_tabs(&self, slot: usize, cx: &Context<Self>) -> AnyElement {
        let tab = self.tab();
        let current = tab.visible_browsers()[slot];
        let browsers = tab.side_tabs(current);
        let colors = self.scene_tokens();
        let scroll = &tab.browsers[current].tabs_scroll;
        let mut items = div()
            .id(("side-tabs", slot))
            .role(accesskit::Role::TabList)
            .flex()
            .items_center()
            .gap_1()
            .min_w_0()
            .overflow_x_scroll()
            .track_scroll(scroll);
        let closable = browsers.len() > 1;
        for browser in browsers {
            let title =
                crate::state::location_title(&tab.panes[tab.pane_for_browser(browser)].location);
            let selected = browser == current;
            let fg = if selected {
                colors.text
            } else {
                colors.secondary
            };
            let item = div()
                .id(("side-tab", browser))
                .role(accesskit::Role::Tab)
                .aria_label(title.clone())
                .aria_selected(selected)
                .flex()
                .items_center()
                .flex_shrink_0()
                .gap_2()
                .h(px(30.))
                .max_w(px(174.))
                .pl_2()
                .pr_1()
                .rounded(px(7.))
                .cursor_pointer()
                .text_size(theme::text_size(13.))
                .text_color(fg)
                .when(selected, |d| {
                    d.bg(colors.text.opacity(0.09))
                        .font_weight(FontWeight::SEMIBOLD)
                })
                .hover(move |s| s.bg(colors.text.opacity(0.13)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_side_tab(browser, window, cx);
                }))
                .child(icon("folder").size(px(15.)).color(fg))
                .child(div().truncate().min_w_0().child(title))
                .when(!closable, |d| d.pr_3())
                .when(closable, |d| {
                    d.child(crate::ui_test::probe(
                        ("side-tab-close", browser),
                        IconButton::new(
                            ("side-tab-close", browser),
                            icon("close").color(fg),
                            self.t("关闭栏内标签", "Close pane tab"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.close_side_tab(browser, window, cx);
                            },
                        )),
                    ))
                });
            items = items.child(crate::ui_test::probe(("side-tab", browser), item));
        }
        div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap_1()
            .h(px(40.))
            .px_2()
            .child(items)
            .child(crate::ui_test::probe(
                ("side-tab-add", slot),
                IconButton::new(
                    ("side-tab-add", slot),
                    icon("add").color(colors.secondary),
                    self.t("在此栏新建标签", "New tab in this pane"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let browser = this.tab_mut().add_side_tab(slot);
                    this.select_side_tab(browser, window, cx);
                    this.load_pane(this.tab().active_pane(), cx);
                })),
            ))
            .into_any_element()
    }

    pub(super) fn side_history(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let history = self.tab().browser_for(index);
        let button = |delta| {
            let (id, symbol, label, disabled) = if delta < 0 {
                (
                    "side-back",
                    "arrow_back",
                    self.t("本栏后退", "Back in this pane"),
                    history.navigation.target(-1).is_none(),
                )
            } else {
                (
                    "side-forward",
                    "arrow_forward",
                    self.t("本栏前进", "Forward in this pane"),
                    history.navigation.target(1).is_none(),
                )
            };
            crate::ui_test::probe(
                (id, index),
                IconButton::new((id, index), icon(symbol), label)
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(disabled)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate_file_pane(index, window, cx);
                        this.navigate_history(delta, window, cx);
                    })),
            )
        };
        div()
            .flex()
            .flex_shrink_0()
            .child(button(-1))
            .child(button(1))
            .into_any_element()
    }
}
