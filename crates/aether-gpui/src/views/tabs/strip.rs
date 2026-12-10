use super::*;
use crate::{
    theme,
    views::{glass::integration::TabForeground, icon, interaction::FileDrag},
};
use aether_core::Location;
use gpui_kit_material::{
    motion::{self, MotionToken},
    prelude::*,
};

fn record(bounds: Rc<RefCell<Bounds<Pixels>>>) -> impl IntoElement {
    canvas(
        move |value, _, _| {
            *bounds.borrow_mut() = value;
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full()
}
fn control(element: impl IntoElement, cx: &Context<Explorer>) -> impl IntoElement {
    div()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.tab_ui.pressed = None;
                this.tab_ui.suppress_click = false;
                cx.stop_propagation();
            }),
        )
        .child(element)
}
fn window_grip(element: Stateful<Div>, cx: &Context<Explorer>) -> impl IntoElement {
    element.on_mouse_down(
        MouseButton::Left,
        cx.listener(|this, event: &MouseDownEvent, window, cx| {
            let ids = this.tabs.iter().map(|tab| tab.id).collect();
            this.press_tab(ids, true, event.position, window);
            window.prevent_default();
            cx.stop_propagation();
        }),
    )
}
impl Explorer {
    pub(crate) fn render_tabs(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        #[cfg(target_os = "windows")]
        let window_controls = Some(super::window_controls::render(self, window, cx));
        #[cfg(not(target_os = "windows"))]
        let window_controls = None::<AnyElement>;
        self.tab_ui
            .bounds
            .borrow_mut()
            .retain(|(id, _)| self.tabs.iter().any(|tab| tab.id == *id));
        let dragged: Vec<u64> = cx
            .global::<Windows>()
            .1
            .as_ref()
            .filter(|session| session.source.entity_id() == cx.entity_id())
            .map(|session| session.ids.clone())
            .unwrap_or_default();
        let mut children = Vec::new();
        for index in 0..=self.tabs.len() {
            let width = motion::token_value(
                ("tab-insert-space", index),
                if self.tab_ui.indicator == Some(index) {
                    32.
                } else {
                    0.
                },
                MotionToken::FastSpatial,
                window,
                cx,
            );
            children.push(
                div()
                    .w(px(width))
                    .h(px(30.))
                    .flex_shrink_0()
                    .flex()
                    .justify_center()
                    .when(width > 1., |d| {
                        d.child(
                            div()
                                .w(px(3.))
                                .h_full()
                                .rounded_full()
                                .bg(color(ColorRole::PRIMARY)),
                        )
                    })
                    .into_any_element(),
            );
            let Some(tab) = self.tabs.get(index) else {
                break;
            };
            let id = tab.id;
            let title = if tab.home {
                self.t("首页", "Home")
            } else {
                tab.title()
            };
            let selected =
                self.active_tab == index && matches!(self.page, Page::Files | Page::Home);
            let glass = self.wallpaper_glass_mode() && selected && !dragged.contains(&id);
            let target_location = tab.pane().location.clone();
            let bounds = self.tab_ui.bounds.clone();
            let item = div()
                .id(("tab", id))
                .role(accesskit::Role::Tab)
                .aria_label(title.clone())
                .aria_selected(selected)
                .relative()
                .flex()
                .flex_shrink_0()
                .items_center()
                .h_full()
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                        this.press_tab(vec![id], false, event.position, window);
                        cx.stop_propagation();
                        window.prevent_default();
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, window, cx| {
                        this.tab_menu(id, window, cx);
                        cx.stop_propagation();
                    }),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    if std::mem::take(&mut this.tab_ui.suppress_click) {
                        return;
                    }
                    if let Some(index) = this.tabs.iter().position(|tab| tab.id == id) {
                        this.activate_tab(index, window, cx);
                    }
                }))
                .on_drop(cx.listener(move |this, drag: &FileDrag, window, cx| {
                    if let Location::Local(path) = &target_location {
                        this.receive_file_drop(drag, Some(path.clone()), window, cx);
                    }
                }))
                .child(
                    canvas(
                        move |value, _, _| {
                            let mut items = bounds.borrow_mut();
                            if let Some(item) = items.iter_mut().find(|(key, _)| *key == id) {
                                item.1 = value;
                            } else {
                                items.push((id, value));
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
                .child(
                    div()
                        .relative()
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
                        .opacity(if dragged.contains(&id) { 0.42 } else { 1. })
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .when(!glass, |d| {
                            d.bg(if selected {
                                theme::tokens().selected_bg
                            } else {
                                color(ColorRole::SURFACE_CONTAINER_LOW)
                            })
                            .hover(|s| s.bg(theme::tokens().hover_bg))
                        })
                        .text_color(if selected {
                            theme::tokens().selected_fg
                        } else {
                            theme::tokens().secondary
                        })
                        .when(glass, |d| {
                            d.child(
                                self.glass_probe(
                                    crate::views::glass::integration::Slot::ActiveTab,
                                    id,
                                ),
                            )
                        })
                        .child(self.glass_tab_foreground(
                            glass,
                            id,
                            TabForeground::Icon,
                            icon(if tab.home { "home" } else { "folder" }).size(px(17.)),
                        ))
                        .child(
                            self.glass_tab_foreground(
                                glass,
                                id,
                                TabForeground::Title,
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(title),
                            ),
                        )
                        .child(
                            self.glass_tab_foreground(
                                glass,
                                id,
                                TabForeground::Close,
                                div()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.tab_ui.pressed = None;
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .child(crate::ui_test::probe(
                                        ("close-tab", id),
                                        IconButton::new(
                                            ("close-tab", id),
                                            icon("close"),
                                            self.t("关闭标签", "Close tab"),
                                        )
                                        .button_size(ButtonSize::ExtraSmall)
                                        .on_click(
                                            cx.listener(move |this, _, window, cx| {
                                                cx.stop_propagation();
                                                if let Some(index) =
                                                    this.tabs.iter().position(|tab| tab.id == id)
                                                {
                                                    this.active_tab = index;
                                                    this.request_close_tab(window, cx);
                                                }
                                            }),
                                        ),
                                    )),
                            ),
                        ),
                );
            children.push(crate::ui_test::probe(("tab", index), item));
        }
        div()
            .relative()
            .h(px(48.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_2()
            .pl(px(86.))
            .pr_3()
            .children(window_controls)
            .child(window_grip(
                div()
                    .id("window-drag-handle")
                    .w(px(146.))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor(CursorStyle::OpenHand)
                    .child(crate::views::expressive::brand_mark())
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(17.))
                            .child("Aether"),
                    ),
                cx,
            ))
            .child(
                div()
                    .id("tabs-strip-region")
                    .role(accesskit::Role::TabList)
                    .aria_label(self.t("文件标签页", "File tabs"))
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(record(self.tab_ui.strip.clone()))
                    .child(
                        div()
                            .id("tabs-strip")
                            .size_full()
                            .flex()
                            .items_center()
                            .gap_1()
                            .overflow_x_scroll()
                            .track_scroll(&self.tab_ui.scroll)
                            .children(children)
                            .child(control(
                                div()
                                    .relative()
                                    .child(crate::ui_test::probe(
                                        "new-tab",
                                        IconButton::new(
                                            "new-tab",
                                            icon("add"),
                                            self.t(
                                                "新建标签（双击新建窗口）",
                                                "New tab (double-click for a new window)",
                                            ),
                                        )
                                        .on_click(
                                            cx.listener(|this, event: &ClickEvent, window, cx| {
                                                this.click_new_tab(event, window, cx);
                                            }),
                                        ),
                                    ))
                                    // Material 按钮阻断父层命中；上方透明层只观察按下。
                                    .child(
                                        div()
                                            .absolute()
                                            .top_0()
                                            .left_0()
                                            .size_full()
                                            .capture_any_mouse_down(cx.listener(
                                                |this, event: &MouseDownEvent, _, _| {
                                                    this.press_new_tab(event);
                                                },
                                            )),
                                    ),
                                cx,
                            ))
                            .child(window_grip(
                                div()
                                    .id("window-drag-blank")
                                    .flex_1()
                                    .min_w(px(24.))
                                    .h_full()
                                    .cursor(CursorStyle::OpenHand),
                                cx,
                            )),
                    ),
            )
            .child(control(
                crate::ui_test::probe(
                    "tab-window-menu",
                    IconButton::new(
                        "tab-window-menu",
                        icon("more_horiz"),
                        self.t("标签与窗口", "Tabs and windows"),
                    )
                    .on_click(
                        cx.listener(|this, _, window, cx| this.tab_menu(this.tab().id, window, cx)),
                    ),
                ),
                cx,
            ))
            .child(control(
                IconButton::new(
                    "toggle-sidebar",
                    icon(if self.sidebar_visible {
                        "left_panel_close"
                    } else {
                        "left_panel_open"
                    }),
                    if self.sidebar_visible {
                        self.t("收起侧边栏", "Collapse sidebar")
                    } else {
                        self.t("展开侧边栏", "Expand sidebar")
                    },
                )
                .selected(self.sidebar_visible)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.sidebar_visible = !this.sidebar_visible;
                    cx.notify();
                }))
                .map(|button| crate::ui_test::probe("toggle-sidebar", button)),
                cx,
            ))
            .into_any_element()
    }
}

struct DragPreview {
    title: String,
    names: Vec<String>,
    count: usize,
}
impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .rounded(px(18.))
            .border_1()
            .border_color(color(ColorRole::OUTLINE_VARIANT))
            .bg(color(ColorRole::SURFACE_CONTAINER_HIGH))
            .text_color(color(ColorRole::ON_SURFACE))
            .shadow_lg()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(icon("folder").color(color(ColorRole::PRIMARY)))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(self.title.clone()),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .overflow_hidden()
                    .children(self.names.iter().map(|name| {
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .text_size(px(11.))
                            .child(
                                icon("description")
                                    .size(px(13.))
                                    .color(color(ColorRole::ON_SURFACE_VARIANT)),
                            )
                            .child(div().overflow_hidden().text_ellipsis().child(name.clone()))
                    })),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(crate::i18n::text("{count} 项 · 拖入标签栏合并 / 松手新建窗口", "{count} items · Drop on the tab bar to merge / Release to open a window").replace("{count}", &self.count.to_string())),
            )
    }
}
pub(super) fn open_preview(
    this: &Explorer,
    ids: &[u64],
    position: ScreenPoint,
    cx: &mut App,
) -> anyhow::Result<AnyWindowHandle> {
    let id = ids
        .first()
        .ok_or_else(|| anyhow::anyhow!("No tab is being dragged"))?;
    let tab = this
        .tabs
        .iter()
        .find(|tab| tab.id == *id)
        .ok_or_else(|| anyhow::anyhow!("Dragged tab is no longer in this window"))?;
    let pane = tab.pane();
    let names = pane
        .projected
        .indices
        .iter()
        .take(4)
        .map(|index| pane.entries[*index].display_name.clone())
        .collect();
    let title = tab.title();
    let count = pane.entries.len();
    let handle = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(position.x + 12.), px(position.y + 18.)),
                size(px(280.), px(164.)),
            ))),
            kind: WindowKind::PopUp,
            focus: false,
            show: !crate::ui_test::is_running_smoke(),
            titlebar: None,
            ..Default::default()
        },
        move |_, cx| {
            cx.new(|_| DragPreview {
                title,
                names,
                count,
            })
        },
    )?;
    let _ = handle.update(cx, |_, window, _| {
        if let Some(view) = ns_view(window) {
            unsafe {
                let _ = native::set_mouse_passthrough(view, true);
            }
        }
    });
    Ok(handle.into())
}
