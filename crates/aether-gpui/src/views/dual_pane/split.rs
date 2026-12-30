//! 新增排列采用单行栏头，窄栏也能同时看到目录名与活动标记。
use super::*;
use crate::ui_test::probe;

pub(in crate::views) const SLOT_NAMES: [&str; 4] = ["A", "B", "C", "D"];

impl Explorer {
    pub(in crate::views) fn short_split_panes(&self) -> bool {
        let rows = self.tab().layout.current().bands().rows();
        rows > 1
            && !self.native_workset_layout()
            && self.pointer.viewport.borrow().size.height < px(186. * rows as f32)
    }

    pub(in crate::views) fn render_split_panes(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let bands = self.orient_layout(self.tab().layout.current()).bands();
        let rows = matches!(bands, Bands::Rows(_));
        let gap = if self.short_split_panes() {
            px(5.)
        } else {
            px(6.)
        };
        let mut slot = 0;
        let mut strips = Vec::new();
        for (band, &count) in bands.sizes().iter().enumerate() {
            let cells = (slot..slot + count)
                .map(|i| self.split_pane(i, cx))
                .collect();
            strips.push(self.pane_strip(bands.inner(band), rows, gap, cells, cx));
            slot += count;
        }
        div()
            .flex()
            .size_full()
            .min_h_0()
            .min_w_0()
            .p(gap)
            .child(self.pane_strip(bands.outer(), !rows, gap, strips, cx))
            .into_any_element()
    }

    fn split_pane(&mut self, slot: usize, cx: &mut Context<Self>) -> AnyElement {
        let tab = self.tab();
        let browser = tab.visible_browsers()[slot];
        let index = tab.pane_for_browser(browser);
        let pane = &tab.panes[index];
        let active = tab.active_browser == browser;
        let short = self.short_split_panes();
        let has_tabs = tab.side_tabs(browser).len() > 1;
        let inline_tabs = short && has_tabs;
        let tokens = self.scene_tokens();
        let accent = color(ColorRole::PRIMARY);
        let title = crate::state::location_title(&pane.location);
        let path = location_display(&pane.location);
        let count = pane.projected.indices.len();
        let selected = !pane.selection.targets().is_empty();
        let mut header = div()
            .id(("split-header", slot))
            .flex()
            .items_center()
            .flex_shrink_0()
            .h(px(if short { 30. } else { 36. }))
            .px_2()
            .gap(px(6.))
            .cursor_pointer()
            .bg(if active {
                tokens.block.blend(accent.opacity(0.1))
            } else {
                tokens.block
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
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.))
                    .size(px(19.))
                    .bg(if active { accent } else { tokens.inset })
                    .text_color(if active {
                        color(ColorRole::ON_PRIMARY)
                    } else {
                        tokens.secondary
                    })
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(SLOT_NAMES[slot]),
            )
            .when(inline_tabs, |d| {
                d.child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .child(self.pane_tab_row(slot, false, cx)),
                )
            })
            .when(!inline_tabs, |d| {
                d.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(tokens.text)
                        .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                        .text_size(theme::text_size(13.))
                        .child(title)
                        .id(("split-title", slot))
                        .tooltip(move |window, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(path.clone())
                                .build(window, cx)
                        }),
                )
            });
        if selected {
            for moving in [false, true] {
                let id = (if moving { "dual-move" } else { "dual-copy" }, slot);
                let enabled = self.pane_destinations(index, moving).next().is_some();
                let label = match (moving, tab.is_dual(), slot) {
                    (true, true, 0) => self.t("移动到下栏", "Move to lower pane"),
                    (true, true, _) => self.t("移动到上栏", "Move to upper pane"),
                    (false, true, 0) => self.t("复制到下栏", "Copy to lower pane"),
                    (false, true, _) => self.t("复制到上栏", "Copy to upper pane"),
                    (true, false, _) => self.t("移动到…", "Move to…"),
                    (false, false, _) => self.t("复制到…", "Copy to…"),
                };
                header = header.child(probe(
                    id,
                    IconButton::new(
                        id,
                        icon(if moving {
                            "drive_file_move"
                        } else {
                            "content_copy"
                        }),
                        label,
                    )
                    .button_size(ButtonSize::ExtraSmall)
                    .min_w_0()
                    .w(px(26.))
                    .disabled(!enabled)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if this.tab().is_dual() {
                            this.transfer_to_opposite(index, moving, window, cx);
                        } else {
                            this.activate_file_pane(index, window, cx);
                            this.open_transfer_target(moving, window, cx);
                        }
                    })),
                ));
            }
        } else {
            header = header.child(
                div()
                    .text_size(theme::text_size(11.))
                    .text_color(tokens.secondary)
                    .child(count.to_string()),
            );
        }
        if !selected || has_tabs {
            header = header.child(self.pane_tab_add(slot, cx));
        }
        probe(
            ("dual-pane", slot),
            div()
                .id(("split-pane", slot))
                .flex()
                .flex_1()
                .flex_col()
                .min_w_0()
                .min_h_0()
                .overflow_hidden()
                .border_1()
                .rounded(px(9.))
                .border_color(if active { accent } else { tokens.border })
                .map(|area| Self::file_drop_area(area, Some(index), cx))
                .map(|area| self.tab_drop_area(area, browser, cx))
                .capture_any_mouse_down(cx.listener(
                    move |this, event: &MouseDownEvent, window, cx| {
                        // Miller 最后一列右侧的留白没有目录命中框，也应把焦点交给这一栏。
                        if !matches!(event.button, MouseButton::Navigate(_))
                            && this.tab().active_browser != browser
                        {
                            this.activate_file_pane(index, window, cx);
                        }
                    },
                ))
                .child(probe(("dual-pane-header", slot), header))
                .when(has_tabs && !inline_tabs, |d| {
                    d.child(self.pane_tab_row(slot, false, cx))
                })
                .child(self.render_browser(browser, cx)),
        )
    }
}
