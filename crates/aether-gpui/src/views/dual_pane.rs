use crate::{
    app::{Explorer, location_display},
    state::transfer_target::TargetCandidate,
    theme,
    views::icon,
};
use aether_core::Location;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::{
    motion::{self, MotionToken},
    prelude::*,
};
use std::path::PathBuf;
mod scenes;
mod side_tabs;

impl Explorer {
    pub(super) fn activate_drop_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab().visible_browsers().len() > 1 {
            let index = self
                .pointer
                .panes
                .borrow()
                .iter()
                .find_map(|(index, bounds)| {
                    bounds.contains(&window.mouse_position()).then_some(*index)
                });
            if let Some(index) = index {
                self.activate_file_pane(index, window, cx);
            }
        }
    }

    pub(crate) fn activate_file_pane(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if index >= self.tab().panes.len()
            || index == self.tab().active_pane()
            || !self
                .tab()
                .visible_browsers()
                .contains(&self.tab().panes[index].browser_index)
        {
            return;
        }
        self.typeahead.clear();
        if self.tab().panes[index].browser_index != self.tab().active_browser {
            // 离开时提交尚在 debounce 中的查询，避免换栏丢掉这次搜索。
            self.reproject(cx);
            self.search_generation += 1;
        }
        self.tab_mut().activate_pane(index);
        self.sync_file_pane(window, cx);
    }

    fn sync_file_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.pointer.marquee = None;
        self.path_editing = false;
        let query = self.tab().browser().query.clone();
        let location = location_display(&self.tab().pane().location);
        self.search_input
            .update(cx, |input, cx| input.set_value(query, window, cx));
        self.path_input
            .update(cx, |input, cx| input.set_value(location, window, cx));
        self.preview_generation += 1;
        self.preview_attachment = None;
        self.preview_details = None;
        self.native_preview = None;
        self.preview_text = None;
        self.load_preview(window, cx);
        self.refresh_sidebar_tags(cx);
        cx.notify();
    }

    pub(super) fn opposite_directory(&self, index: usize, moving: bool) -> Option<PathBuf> {
        if !self.tab().is_dual() || self.dialog.is_some() {
            return None;
        }
        let pane = self.tab().panes.get(index)?;
        if !self.tab().visible_browsers().contains(&pane.browser_index) {
            return None;
        }
        let target = self
            .tab()
            .visible_browsers()
            .iter()
            .copied()
            .find(|&i| i != pane.browser_index)?;
        let other = &self.tab().panes[self.tab().pane_for_browser(target)];
        let Location::Local(target) = &other.location else {
            return None;
        };
        let info = pane.selection_info();
        if !info.can_collect()
            || (moving && !info.movable)
            || info
                .indices
                .iter()
                .any(|&i| pane.entries[i].path.parent() == Some(target.as_path()))
        {
            return None;
        }
        Some(target.clone())
    }

    pub(crate) fn transfer_to_opposite(
        &mut self,
        index: usize,
        moving: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = self.opposite_directory(index, moving) else {
            return;
        };
        self.activate_file_pane(index, window, cx);
        self.open_transfer_target(moving, window, cx);
        self.choose_transfer_target(
            TargetCandidate {
                path,
                identity: None,
                group: "对侧目录",
                historical_identity_missing: false,
            },
            cx,
        );
    }

    pub(super) fn render_dual_panes(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // 轮廓和焦点立即换边，两栏表头共用同一条可反向的颜色过渡。
        let pair = [
            self.tab().visible_browsers()[0],
            self.tab().visible_browsers()[1],
        ];
        let target = f32::from(self.tab().active_browser == pair[1]);
        let right = if self.assets.reduced_motion {
            target
        } else {
            motion::token_value("dual-focus", target, MotionToken::FastEffects, window, cx)
                .clamp(0., 1.)
        };
        let sides = (0..2)
            .map(|side_index| {
                let emphasis = if side_index == 0 { 1. - right } else { right };
                let browser = pair[side_index];
                let index = self.tab().pane_for_browser(browser);
                let active = self.tab().active_browser == browser;
                let pane = &self.tab().panes[index];
                let path = location_display(&pane.location);
                let title = crate::state::location_title(&pane.location);
                let count = pane.projected.indices.len();
                let selected = pane.selection.targets().len();
                let copy_enabled = self.opposite_directory(index, false).is_some();
                let move_enabled = self.opposite_directory(index, true).is_some();
                let side = if side_index == 0 {
                    self.t("左栏", "Left pane")
                } else {
                    self.t("右栏", "Right pane")
                };
                let copy_label = if side_index == 0 {
                    self.t("复制到右栏", "Copy to right pane")
                } else {
                    self.t("复制到左栏", "Copy to left pane")
                };
                let move_label = if side_index == 0 {
                    self.t("移动到右栏", "Move to right pane")
                } else {
                    self.t("移动到左栏", "Move to left pane")
                };
                let panel = div()
                    .id(("dual-side", side_index))
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .overflow_hidden()
                    .border_1()
                    .rounded(px(12.))
                    .border_color(color(if active {
                        ColorRole::PRIMARY
                    } else {
                        ColorRole::OUTLINE_VARIANT
                    }))
                    .child(crate::ui_test::probe(
                        ("dual-pane-header", side_index),
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .px_3()
                            .py_2()
                            .flex_shrink_0()
                            .bg(color(ColorRole::SURFACE_CONTAINER_LOW)
                                .blend(color(ColorRole::SECONDARY_CONTAINER).opacity(emphasis)))
                            .text_color(
                                color(ColorRole::ON_SURFACE_VARIANT).blend(
                                    color(ColorRole::ON_SECONDARY_CONTAINER).opacity(emphasis),
                                ),
                            )
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, window, cx| {
                                    this.activate_file_pane(index, window, cx);
                                    this.focus.focus(window, cx);
                                    cx.stop_propagation();
                                }),
                            )
                            .child(
                                div()
                                    .text_size(theme::text_size(12.))
                                    .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                                    .truncate()
                                    .child(if active {
                                        format!("{} · {side} · {title}", self.t("当前", "Active"))
                                    } else {
                                        format!("{side} · {title}")
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(theme::text_size(12.))
                                    .truncate()
                                    .child(path),
                            ),
                    ))
                    .child(self.render_browser(browser, cx))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .px_3()
                            .h(px(36.))
                            .flex_shrink_0()
                            .border_t_1()
                            .border_color(color(ColorRole::OUTLINE_VARIANT))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(theme::text_size(12.))
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(if copy_enabled {
                                        let other = &self.tab().panes
                                            [self.tab().pane_for_browser(pair[1 - side_index])];
                                        let target = crate::state::location_title(&other.location);
                                        let direction = if side_index == 0 { "→" } else { "←" };
                                        format!(
                                            "{selected} {} {direction} {target}",
                                            self.t("项", "items")
                                        )
                                    } else if selected == 0 {
                                        format!("{} {}", count, self.t("项", "items"))
                                    } else {
                                        format!(
                                            "{} {} · {} {}",
                                            count,
                                            self.t("项", "items"),
                                            selected,
                                            self.t("已选", "selected")
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .child(crate::ui_test::probe(
                                        ("dual-copy", side_index),
                                        IconButton::new(
                                            ("dual-copy", side_index),
                                            icon("content_copy"),
                                            copy_label,
                                        )
                                        .button_size(ButtonSize::ExtraSmall)
                                        .disabled(!copy_enabled)
                                        .on_click(
                                            cx.listener(move |this, _, window, cx| {
                                                this.transfer_to_opposite(index, false, window, cx)
                                            }),
                                        ),
                                    ))
                                    .child(crate::ui_test::probe(
                                        ("dual-move", side_index),
                                        IconButton::new(
                                            ("dual-move", side_index),
                                            icon(if side_index == 0 {
                                                "arrow_forward"
                                            } else {
                                                "arrow_back"
                                            }),
                                            move_label,
                                        )
                                        .button_size(ButtonSize::ExtraSmall)
                                        .disabled(!move_enabled)
                                        .on_click(
                                            cx.listener(move |this, _, window, cx| {
                                                this.transfer_to_opposite(index, true, window, cx)
                                            }),
                                        ),
                                    )),
                            ),
                    );
                crate::ui_test::probe(("dual-pane", side_index), panel)
            })
            .collect::<Vec<_>>();
        div()
            .flex()
            .size_full()
            .min_h_0()
            .gap_2()
            .p_2()
            .children(sides)
            .into_any_element()
    }
}
