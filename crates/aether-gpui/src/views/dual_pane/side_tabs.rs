//! 栏内标签沿用浏览器、列链和原生导航；外层窗口标签仍管理整组目录。
use super::*;

use aether_core::settings::worksets::TAB_LIMIT;

struct PaneTab {
    tab: u64,
    pane: u64,
    source: usize,
}

impl Explorer {
    pub(super) fn tab_drop_area(
        &self,
        area: Stateful<Div>,
        browser: usize,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let id = self.tab().id;
        let full = self.tab().side_tabs(browser).len() >= TAB_LIMIT;
        area.drag_over::<PaneTab>(move |style, drag, _, _| {
            if !full && drag.tab == id && drag.source != browser {
                style
                    .border_color(color(ColorRole::PRIMARY))
                    .bg(color(ColorRole::PRIMARY).opacity(0.09))
            } else {
                style
            }
        })
        .on_drop(cx.listener(move |this, drag: &PaneTab, window, cx| {
            cx.stop_propagation();
            if this.tab().id != drag.tab || this.dialog.is_some() {
                return;
            }
            let Some(source) = this
                .tab()
                .browsers
                .iter()
                .position(|b| b.active_pane == drag.pane)
            else {
                return;
            };
            if let Some(pane) = this.tab_mut().move_side_tab(source, browser) {
                this.pointer.panes.borrow_mut().clear();
                this.pointer.rows.borrow_mut().clear();
                this.activate_file_pane(pane, window, cx);
                this.focus.focus(window, cx);
                cx.notify();
            }
        }))
    }

    pub(in crate::views) fn new_pane_tab(
        &mut self,
        slot: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .tab()
            .side_tabs(self.tab().visible_browsers()[slot])
            .len()
            >= TAB_LIMIT
        {
            return;
        }
        let browser = self.tab_mut().add_side_tab(slot);
        self.select_side_tab(browser, window, cx);
        self.load_pane(self.tab().active_pane(), cx);
    }

    pub(super) fn pane_tab_add(&self, slot: usize, cx: &Context<Self>) -> AnyElement {
        let id = ("side-tab-add", slot);
        let full = self
            .tab()
            .side_tabs(self.tab().visible_browsers()[slot])
            .len()
            >= TAB_LIMIT;
        crate::ui_test::probe(
            id,
            IconButton::new(
                id,
                icon("add").color(self.scene_tokens().secondary),
                self.t("在此栏新建标签", "New tab in this pane"),
            )
            .button_size(ButtonSize::ExtraSmall)
            .w(px(26.))
            .min_w_0()
            .disabled(full)
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.new_pane_tab(slot, window, cx);
            })),
        )
    }

    pub(in crate::views) fn single_browser(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let browser = self.tab().active_browser;
        if self.tab().side_tabs(browser).len() == 1 {
            return self.render_browser(browser, cx);
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(self.pane_tab_row(0, true, cx))
            .child(self.render_browser(browser, cx))
            .into_any_element()
    }

    fn select_side_tab(&mut self, browser: usize, window: &mut Window, cx: &mut Context<Self>) {
        let pane = self.tab_mut().show_side_tab(browser);
        self.pointer.panes.borrow_mut().clear();
        if self.tab().layout.current() == PaneLayout::Single {
            self.reproject(cx);
            self.search_generation += 1;
            self.typeahead.clear();
            self.tab_mut().activate_pane(pane);
            self.sync_file_pane(window, cx);
        } else {
            self.activate_file_pane(pane, window, cx);
        }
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

    pub(super) fn pane_tab_row(&self, slot: usize, add: bool, cx: &Context<Self>) -> AnyElement {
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
            let drag = PaneTab {
                tab: tab.id,
                pane: tab.browsers[browser].active_pane,
                source: current,
            };
            let badge = title.clone();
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
                .when(closable, |d| {
                    d.on_drag(drag, move |_, _, _, cx| {
                        cx.new(|_| crate::views::interaction::DragBadge(badge.clone()))
                    })
                })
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
            .when(!add, |d| d.min_w_0().w_full())
            .gap_1()
            .h(px(if add { 40. } else { 32. }))
            .px_2()
            .child(items)
            .when(add, |d| d.child(self.pane_tab_add(slot, cx)))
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
