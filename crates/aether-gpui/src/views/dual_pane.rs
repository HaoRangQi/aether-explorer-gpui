use crate::{
    app::{Explorer, location_display},
    state::pane_layout::{Bands, PaneLayout},
    state::transfer_target::{TargetCandidate, TargetOrigin},
    theme,
    views::icon,
};
use aether_core::Location;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::{
    motion::{self, MotionToken},
    prelude::*,
};
mod picker;
pub(super) use picker::label as layout_label;
mod resize;
pub(super) use resize::PaneResize;
mod scenes;
mod side_tabs;
mod split;

impl Explorer {
    pub(super) fn pane_label(&self, slot: usize) -> String {
        if self.native_workset_layout() {
            return match slot {
                0 => self.t("主目录", "Main"),
                1 => self.t("参考", "Reference"),
                _ => self.t("交付", "Output"),
            };
        }
        if self.tab().layout.current() == PaneLayout::SideBySide
            && self.shell() != aether_core::skin_plugins::Shell::Transfer
        {
            return if slot == 0 {
                self.t("左栏", "Left pane")
            } else {
                self.t("右栏", "Right pane")
            };
        }
        self.t("{slot} 栏", "Pane {slot}")
            .replace("{slot}", split::SLOT_NAMES[slot])
    }

    pub(super) fn active_slot(&self) -> Option<usize> {
        let visible = self.tab().visible_browsers();
        visible
            .iter()
            .position(|&browser| browser == self.tab().active_browser)
    }

    // 标题不在目录列表命中区内。右键也要先切到所指目录，再交给共享菜单。
    fn pane_header(&self, slot: usize, cx: &Context<Self>) -> Stateful<Div> {
        let browser = self.tab().visible_browsers()[slot];
        let index = self.tab().pane_for_browser(browser);
        let path = location_display(&self.tab().panes[index].location);
        let label = format!("{} · {path}", self.pane_label(slot));
        div()
            .id(("split-header", slot))
            .role(accesskit::Role::Group)
            .aria_label(if self.tab().active_browser == browser {
                format!("{} · {label}", self.t("当前", "Active"))
            } else {
                label
            })
            .cursor_pointer()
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
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, window, cx| {
                    this.activate_file_pane(index, window, cx);
                    this.focus.focus(window, cx);
                }),
            )
    }

    pub(super) fn native_workset_layout(&self) -> bool {
        self.shell() == aether_core::skin_plugins::Shell::Workset
            && self.tab().layout.current() == PaneLayout::LeftMain
    }

    pub(super) fn activate_drop_pane(
        &mut self,
        fallback: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.tab().visible_browsers().len() > 1 {
            let index = self
                .pointer
                .panes
                .borrow()
                .iter()
                .find_map(|(index, bounds)| {
                    bounds.contains(&window.mouse_position()).then_some(*index)
                });
            // 窗格标题或 Miller 留白取所在栏；栏间空隙不应落到之前的活动目录。
            let Some(index) = index.or(fallback) else {
                return false;
            };
            self.activate_file_pane(index, window, cx);
            return self.tab().active_pane() == index;
        }
        true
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

    pub(super) fn pane_destinations(
        &self,
        index: usize,
        moving: bool,
    ) -> impl Iterator<Item = TargetCandidate> + '_ {
        let tab = self.tab();
        let visible = tab.visible_browsers();
        let source = tab
            .panes
            .get(index)
            .filter(|pane| self.dialog.is_none() && visible.contains(&pane.browser_index));
        visible
            .iter()
            .enumerate()
            .filter_map(move |(slot, &browser)| {
                let pane = source?;
                if pane.browser_index == browser {
                    return None;
                }
                let Location::Local(target) = &tab.panes[tab.pane_for_browser(browser)].location
                else {
                    return None;
                };
                let info = pane.selection_info();
                if !info.can_collect()
                    || (moving && !info.movable)
                    || info.indices.iter().any(|&i| {
                        let path = &pane.entries[i].path;
                        path.parent() == Some(target.as_path()) || target.starts_with(path)
                    })
                {
                    return None;
                }
                Some(TargetCandidate::new(
                    target.clone(),
                    TargetOrigin::Pane(slot),
                ))
            })
    }

    pub(super) fn opposite_directory(&self, index: usize, moving: bool) -> Option<TargetCandidate> {
        if !self.tab().is_dual() {
            return None;
        }
        self.pane_destinations(index, moving).next()
    }

    pub(crate) fn transfer_to_opposite(
        &mut self,
        index: usize,
        moving: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.opposite_directory(index, moving) else {
            return;
        };
        self.activate_file_pane(index, window, cx);
        self.open_transfer_target(moving, window, cx);
        self.choose_transfer_target(target, cx);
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
                let side = self.pane_label(side_index);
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
                let tabs = self.tab().side_tabs(browser).len() > 1;
                let panel = div()
                    .id(("dual-side", side_index))
                    .map(|d| self.tab_drop_area(d, browser, cx))
                    .map(|area| Self::file_drop_area(area, Some(index), cx))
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
                        self.pane_header(side_index, cx)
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
                    .when(tabs, |d| d.child(self.pane_tab_row(side_index, false, cx)))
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
                                    .child(self.pane_tab_add(side_index, cx))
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
            .p_2()
            .child(self.pane_strip(
                PaneLayout::SideBySide.bands().inner(0),
                true,
                px(8.),
                sides,
                cx,
            ))
            .into_any_element()
    }
}
