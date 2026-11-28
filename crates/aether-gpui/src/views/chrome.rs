use crate::{
    app::Explorer,
    state::Page,
    theme,
    views::{
        icon,
        interaction::{DragBadge, FileDrag, TabDrag},
    },
};
use aether_core::{CollectionId, Location};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
pub(crate) mod sidebar;
mod toolbar;
impl Explorer {
    pub fn render_tabs(&self, cx: &mut Context<Self>) -> AnyElement {
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(index, tab)| (index, tab.title()))
            .collect();
        div()
            .h(px(48.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_2()
            .pl(px(86.))
            .pr_3()
            .child(
                div()
                    .w(px(146.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(super::expressive::brand_mark())
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(17.))
                            .child("Aether"),
                    ),
            )
            .child(
                div()
                    .id("tabs-strip")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap_1()
                    .overflow_x_scroll()
                    .children(tabs.into_iter().map(|(index, title)| {
                        let selected = self.active_tab == index && self.page == Page::Files;
                        let drag = TabDrag {
                            source: cx.entity().downgrade(),
                            id: self.tabs[index].id,
                            title: title.clone(),
                        };
                        let drop_location = self.tabs[index].pane().location.clone();
                        div()
                            .id(("tab", index))
                            .role(accesskit::Role::Tab)
                            .aria_label(title.clone())
                            .aria_selected(index == self.active_tab)
                            .on_drag(drag, |drag, _, _, cx| {
                                cx.new(|_| DragBadge(drag.title.clone()))
                            })
                            .on_drop(cx.listener(move |this, drag: &TabDrag, window, cx| {
                                this.receive_tab_drop(drag, index, window, cx)
                            }))
                            .on_drop(cx.listener(move |this, drag: &FileDrag, window, cx| {
                                if let Location::Local(path) = &drop_location {
                                    this.receive_file_drop(drag, Some(path.clone()), window, cx)
                                }
                            }))
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .h(px(34.))
                            .min_w(px(120.))
                            .max_w(px(220.))
                            .pl_3()
                            .pr_1()
                            .rounded(px(12.))
                            .cursor_pointer()
                            .text_size(px(13.))
                            .font_weight(if selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .bg(if selected {
                                theme::tokens().selected_bg
                            } else {
                                color(ColorRole::SURFACE_CONTAINER_LOW)
                            })
                            .text_color(if selected {
                                theme::tokens().selected_fg
                            } else {
                                theme::tokens().secondary
                            })
                            .hover(move |s| {
                                if selected {
                                    s.bg(theme::tokens().selected_bg)
                                } else {
                                    s.bg(theme::tokens().hover_bg)
                                        .text_color(theme::tokens().hover_fg)
                                }
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.activate_tab(index, window, cx)
                            }))
                            .child(icon("folder").size(px(17.)).color(if selected {
                                theme::tokens().selected_fg
                            } else {
                                color(ColorRole::ON_SURFACE_VARIANT)
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(title),
                            )
                            .child(
                                IconButton::new(("close-tab", index), icon("close"), "关闭标签")
                                    .button_size(ButtonSize::ExtraSmall)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        this.active_tab = index;
                                        this.request_close_tab(window, cx);
                                    })),
                            )
                    }))
                    .child(
                        IconButton::new("new-tab", icon("add"), self.t("新建标签", "New tab"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.new_tab(
                                    Location::Collection(CollectionId::Favorites),
                                    window,
                                    cx,
                                )
                            })),
                    )
                    .child(
                        div()
                            .id("tab-drop-end")
                            .flex_1()
                            .min_w(px(24.))
                            .h_full()
                            .on_drop(cx.listener(|this, drag: &TabDrag, window, cx| {
                                this.receive_tab_drop(drag, this.tabs.len(), window, cx)
                            })),
                    ),
            )
            .child(
                IconButton::new(
                    "toggle-sidebar",
                    icon("dock_to_left"),
                    self.t("侧边栏", "Sidebar"),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.sidebar_visible = !this.sidebar_visible;
                    cx.notify();
                })),
            )
            .into_any_element()
    }
    pub fn render_message(
        &self,
        message: String,
        error: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .px_5()
            .py_2()
            .bg(color(if error {
                ColorRole::ERROR_CONTAINER
            } else {
                ColorRole::SECONDARY_CONTAINER
            }))
            .text_color(color(if error {
                ColorRole::ON_ERROR_CONTAINER
            } else {
                ColorRole::ON_SECONDARY_CONTAINER
            }))
            .child(if error {
                icon("error").into_any_element()
            } else {
                super::expressive::complete_mark("notice-complete").into_any_element()
            })
            .child(div().flex_1().child(message))
            .child(
                IconButton::new(
                    if error {
                        "dismiss-error"
                    } else {
                        "dismiss-notice"
                    },
                    icon("close"),
                    "关闭",
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if error {
                        this.error = None
                    } else {
                        this.notice = None
                    }
                    cx.notify();
                })),
            )
            .into_any_element()
    }
    pub fn render_status(&self, _: &mut Context<Self>) -> AnyElement {
        let pane = self.tab().pane();
        let text = format!(
            "{} 项{}{}",
            pane.projected.indices.len(),
            if pane.selection.selected.is_empty() {
                String::new()
            } else {
                format!(" · 已选择 {} 项", pane.selection.selected.len())
            },
            match &pane.loading {
                crate::state::LoadState::Loading => " · 正在读取",
                crate::state::LoadState::Partial(_) => " · 部分内容不可用",
                _ => "",
            }
        );
        let running = self
            .services
            .tasks
            .snapshot()
            .iter()
            .filter(|t| !t.state.is_terminal())
            .count();
        div()
            .h(px(30.))
            .flex_shrink_0()
            .px_4()
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(12.))
            .text_color(theme::tokens().secondary)
            .border_t_1()
            .border_color(theme::tokens().divider)
            .child(text)
            .when(running > 0, |d| {
                d.child(
                    div()
                        .flex()
                        .gap_2()
                        .items_center()
                        .child(icon("sync").size(px(14.)))
                        .child(format!("{running} 个任务进行中")),
                )
            })
            .into_any_element()
    }
}
