//! 标签、路径与操作都指向实际的浏览器；栏位仅决定排列、标识和传送方向。
use super::*;
use aether_core::skin_plugins::Shell;

impl Explorer {
    fn scene_pane(&mut self, slot: usize, label: String, cx: &mut Context<Self>) -> AnyElement {
        let browser = self.tab().visible_browsers()[slot];
        let index = self.tab().pane_for_browser(browser);
        let pane = &self.tab().panes[index];
        let active = browser == self.tab().active_browser;
        let transfer = self.shell() == Shell::Transfer;
        let t = self.scene_tokens();
        let (accent, ink) = if transfer && let Some(colors) = self.transfer_accent() {
            (colors.background, colors.ink)
        } else {
            (color(ColorRole::PRIMARY), color(ColorRole::ON_PRIMARY))
        };
        let count = pane.projected.indices.len();
        let path = location_display(&pane.location);
        let title = crate::state::location_title(&pane.location);
        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .h(px(46.))
            .flex_shrink_0()
            .cursor_pointer()
            .bg(if active {
                t.block.blend(accent.opacity(0.13))
            } else {
                t.block
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.activate_file_pane(index, window, cx);
                    if event.click_count == 2 {
                        this.begin_path_edit(true, window, cx);
                    } else {
                        this.focus.focus(window, cx);
                    }
                    cx.stop_propagation();
                }),
            )
            .child(
                div()
                    .rounded(px(6.))
                    .px_2()
                    .py_1()
                    .flex_shrink_0()
                    .bg(if active { accent } else { t.inset })
                    .text_color(if active { ink } else { t.secondary })
                    .text_size(theme::text_size(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label),
            )
            .when(transfer, |d| d.child(self.side_history(index, cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .truncate()
                            .text_size(theme::text_size(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(theme::text_size(11.))
                            .text_color(t.secondary)
                            .child(path),
                    ),
            )
            .child(
                div()
                    .text_color(t.secondary)
                    .text_size(theme::text_size(12.))
                    .child(count.to_string()),
            )
            .when(active, |d| {
                d.child(icon("check_circle").size(px(16.)).color(accent))
            })
            .when(!transfer, |d| d.child(self.pane_tab_add(slot, cx)));
        div()
            .id(("scene-pane", slot))
            .map(|d| self.tab_drop_area(d, browser, cx))
            .map(|area| Self::file_drop_area(area, Some(index), cx))
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .bg(t.panel)
            .text_color(t.text)
            .border_1()
            .rounded(px(self.geometry().panel_radius.into()))
            .border_color(if active { accent } else { t.divider })
            .when(transfer || self.tab().side_tabs(browser).len() > 1, |d| {
                d.child(self.pane_tab_row(slot, transfer, cx))
            })
            .child(crate::ui_test::probe(("scene-header", slot), header))
            .child(self.render_browser(browser, cx))
            .into_any_element()
    }

    pub(in crate::views) fn render_workset_panes(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let gap = px(f32::from(self.geometry().gap).max(6.));
        let bands = PaneLayout::LeftMain.bands();
        let main = self.scene_pane(0, self.t("主目录", "Main"), cx);
        let secondary = vec![
            self.scene_pane(1, self.t("参考", "Reference"), cx),
            self.scene_pane(2, self.t("交付", "Output"), cx),
        ];
        let right = self.pane_strip(bands.inner(1), false, gap, secondary, cx);
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .p(gap)
            .bg(theme::tokens().workspace)
            .child(self.pane_strip(bands.outer(), true, gap, vec![main, right], cx))
            .into_any_element()
    }

    pub(in crate::views) fn render_transfer_panes(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let gap = px(f32::from(self.geometry().gap).max(6.));
        let panes = vec![
            self.scene_pane(0, "A".into(), cx),
            self.scene_pane(1, "B".into(), cx),
        ];
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .p(gap)
            .bg(self.scene_tokens().workspace)
            .child(self.pane_strip(
                PaneLayout::SideBySide.bands().inner(0),
                true,
                gap,
                panes,
                cx,
            ))
            .into_any_element()
    }

    pub(super) fn transfer_axis(&self, cx: &Context<Self>) -> AnyElement {
        let nav = self.navigation_tokens();
        let tab = self.tab();
        let index = tab.active_pane();
        let right = tab.active_browser == tab.visible_browsers()[0];
        let selected = tab.pane().selection_info().indices.len();
        let target = tab.pane_for_browser(tab.visible_browsers()[usize::from(right)]);
        let destination = crate::state::location_title(&tab.panes[target].location);
        let transfer = |moving: bool| {
            let id = if moving { "axis-move" } else { "axis-copy" };
            let enabled = self.opposite_directory(index, moving).is_some();
            let symbol = match (moving, right) {
                (false, true) => "arrow_forward",
                (false, false) => "arrow_back",
                (true, _) => "drive_file_move",
            };
            crate::ui_test::probe(
                id,
                MaterialButton::new(id)
                    .button_size(ButtonSize::Small)
                    .variant(ButtonVariant::Tonal)
                    .disabled(!enabled)
                    .flex_col()
                    .h(px(60.))
                    .w(px(54.))
                    .px_0()
                    .gap_1()
                    .rounded(px(12.))
                    .when_some(
                        self.transfer_accent().filter(|_| !moving && enabled),
                        |b, c| b.bg(c.background).text_color(c.ink),
                    )
                    .child(icon(symbol))
                    .child(if moving {
                        self.t("移动", "Move")
                    } else {
                        self.t("复制", "Copy")
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.transfer_to_opposite(index, moving, window, cx)
                    })),
            )
        };
        div()
            .flex()
            .flex_col()
            .items_center()
            .flex_shrink_0()
            .w(px(68.))
            .py_3()
            .gap_2()
            .bg(nav.block)
            .text_color(nav.text)
            .rounded(px(14.))
            .text_size(theme::text_size(13.))
            .child(div().font_weight(FontWeight::BOLD).child(if right {
                "A → B"
            } else {
                "B → A"
            }))
            .child(
                MaterialTooltip::plain("axis-target", destination.clone()).trigger(
                    div()
                        .w(px(58.))
                        .text_center()
                        .truncate()
                        .text_color(nav.secondary)
                        .text_size(theme::text_size(11.))
                        .child(destination),
                ),
            )
            .child(div().w(px(1.)).flex_1().bg(nav.divider))
            .child(transfer(false))
            .child(transfer(true))
            .child(crate::ui_test::probe(
                "axis-swap",
                IconButton::new(
                    "axis-swap",
                    icon("swap_horiz").color(nav.text),
                    self.t("互换左右栏", "Swap panes"),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.tab_mut().swap_sides();
                    this.pointer.marquee = None;
                    cx.notify();
                })),
            ))
            .child(
                IconButton::new(
                    "axis-undo",
                    icon("undo").color(nav.secondary),
                    self.t("撤销上次文件操作", "Undo last file operation"),
                )
                .disabled(self.undo_pending || self.dialog.is_some())
                .on_click(cx.listener(|this, _, _, cx| this.undo_latest_file_operation(cx))),
            )
            .child(div().w(px(1.)).flex_1().bg(nav.divider))
            .child(
                self.t("{count} 项", "{count} items")
                    .replace("{count}", &selected.to_string()),
            )
            .into_any_element()
    }
}
