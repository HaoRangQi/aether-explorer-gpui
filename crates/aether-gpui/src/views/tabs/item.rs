//! 水平和垂直标签使用同一点击、关闭、文件drop和浏览身份。
use super::*;
use crate::views::skin_templates::{Canvas, ItemState};
use crate::{
    theme,
    views::{glass::integration::TabForeground, icon, interaction::FileDrag},
};
use aether_core::Location;
use aether_core::skin_plugins::{default_package, templates::Field};
use gpui_kit_material::prelude::*;

fn workset_icon(
    layout: aether_core::skin_plugins::Layout,
    active: usize,
    tint: Rgba,
) -> AnyElement {
    let pane = |index, width, height| {
        div()
            .w(px(width))
            .h(px(height))
            .rounded(px(2.))
            .bg(if index == active {
                tint
            } else {
                tint.opacity(0.35)
            })
    };
    div()
        .flex()
        .gap(px(2.))
        .flex_shrink_0()
        .children(
            layout.workset_columns(
                pane(0, 11., 18.),
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(pane(1, 8., 8.))
                    .child(pane(2, 8., 8.)),
            ),
        )
        .into_any_element()
}

impl Explorer {
    pub(super) fn render_tab_item(
        &self,
        index: usize,
        vertical: bool,
        compact: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        self.render_tab_template(index, vertical, compact, None, cx)
    }
    pub(crate) fn render_tab_template(
        &self,
        index: usize,
        vertical: bool,
        compact: bool,
        custom: Option<&aether_core::skin_plugins::templates::Node>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let tab = &self.tabs[index];
        let id = tab.id;
        let workset = !tab.home && self.shell() == aether_core::skin_plugins::Shell::Workset;
        let title = if tab.home {
            self.t("首页", "Home")
        } else if workset {
            tab.workset_title()
        } else {
            tab.title()
        };
        let selected = self.active_tab == index && matches!(self.page, Page::Files | Page::Home);
        let dragged = cx.global::<Windows>().1.as_ref().is_some_and(|session| {
            session.source.entity_id() == cx.entity_id() && session.ids.contains(&id)
        });
        let glass = self.wallpaper_glass_mode()
            && !self.skin_ui.tabs_on_material
            && selected
            && !dragged
            && !compact;
        let tokens = if vertical {
            self.navigation_tokens()
        } else {
            theme::tokens()
        };
        let target_location = tab.pane().location.clone();
        let bounds = self.tab_ui.bounds.clone();
        let rows = self.tab_ui.drop_rows.clone();
        let group = tab.group.clone();
        let close = div()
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
                    icon("close").color(if selected {
                        tokens.selected_fg
                    } else {
                        tokens.secondary
                    }),
                    self.t("关闭标签", "Close tab"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    if let Some(index) = this.tabs.iter().position(|tab| tab.id == id) {
                        this.active_tab = index;
                        this.request_close_tab(window, cx);
                    }
                })),
            ));
        let template = custom
            .or_else(|| {
                self.appearance
                    .skin
                    .templates
                    .as_ref()
                    .and_then(|t| t.tab.as_ref())
            })
            .unwrap_or_else(|| {
                default_package()
                    .contributes
                    .skin
                    .templates
                    .as_ref()
                    .unwrap()
                    .tab
                    .as_ref()
                    .unwrap()
            });
        let template_id = format!("tab-{id}");
        let item_canvas = Canvas {
            state: ItemState {
                selected,
                focused: selected,
                ..ItemState::default()
            },
            scale: 1.,
            tokens,
            id: &template_id,
        };
        let mut close = Some(close.into_any_element());
        let fields = item_canvas.draw(template, |field, size, row| {
            Some(match field {
                Field::Group => div()
                    .size(px(6.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(rgb(tab.group.as_ref()?.borrow().color.value()))
                    .into_any_element(),
                Field::Icon => self.glass_tab_foreground(
                    glass,
                    id,
                    TabForeground::Icon,
                    if workset {
                        workset_icon(
                            self.appearance.skin.layout,
                            tab.workset_slot(),
                            if selected {
                                tokens.selected_fg
                            } else {
                                tokens.secondary
                            },
                        )
                    } else {
                        icon(if tab.home { "home" } else { "folder" })
                            .size(px(f32::from(size.unwrap_or(17))))
                            .into_any_element()
                    },
                ),
                Field::Title if !compact || vertical => self.glass_tab_foreground(
                    glass,
                    id,
                    TabForeground::Title,
                    crate::ui_test::probe(
                        format!("vertical-tab-title-{id}"),
                        div()
                            .when(row, |d| d.flex_1())
                            .min_w_0()
                            .truncate()
                            .when_some(size, |d, size| {
                                d.text_size(theme::text_size(f32::from(size)))
                            })
                            .child(title.clone()),
                    ),
                ),
                Field::Close if !compact => {
                    self.glass_tab_foreground(glass, id, TabForeground::Close, close.take()?)
                }
                _ => return None,
            })
        });
        let content = div()
            .relative()
            .flex()
            .items_center()
            .gap_2()
            .h(px(34.))
            .rounded(px(self.geometry().toolbar_radius.into()))
            .when(vertical, |d| d.w_full().min_w_0())
            .when(!vertical, |d| {
                d.min_w(px(120.)).max_w(px(220.)).flex_shrink_0()
            })
            .when(compact, |d| d.justify_center().px_1())
            .when(!compact, |d| d.pl_3().pr_1())
            .text_size(theme::text_size(13.))
            .opacity(if dragged { 0.42 } else { 1. })
            .font_weight(if selected {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .when(!glass && selected, |d| d.bg(tokens.selected_bg))
            .when(!selected, |d| {
                d.hover(move |s| s.bg(tokens.text.opacity(0.05)).text_color(tokens.text))
            })
            .text_color(if glass || selected {
                tokens.selected_fg
            } else {
                tokens.secondary
            })
            .when(glass, |d| {
                d.child(self.glass_probe(crate::views::glass::integration::Slot::ActiveTab, id))
            })
            .child(fields);
        let item = div()
            .id(("tab", id))
            .role(accesskit::Role::Tab)
            .aria_label(title.clone())
            .aria_selected(selected)
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .cursor_pointer()
            .when(vertical, |d| d.w_full().h(px(40.)))
            .when(!vertical, |d| d.h_full())
            .when(vertical && self.tab_ui.indicator == Some(index), |d| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .h(px(2.))
                        .bg(color(ColorRole::PRIMARY)),
                )
            })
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
                        if vertical {
                            let mut rows = rows.borrow_mut();
                            let row = DropRow {
                                id: (false, id),
                                bounds: value,
                                before: index,
                                after: index + 1,
                                group: group.clone(),
                            };
                            if let Some(old) = rows.iter_mut().find(|row| row.id == (false, id)) {
                                *old = row;
                            } else {
                                rows.push(row);
                            }
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .child(content);
        let item = crate::ui_test::probe(("tab", index), item);
        if compact {
            MaterialTooltip::plain(format!("vertical-tab-tooltip-{id}"), title)
                .placement(gpui_kit::base::Placement::Right)
                .trigger(item)
                .into_any_element()
        } else {
            item
        }
    }
}
