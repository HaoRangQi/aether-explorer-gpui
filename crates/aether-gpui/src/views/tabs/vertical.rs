use super::*;
use crate::{
    theme,
    views::{icon, scrollbars},
};
use gpui_kit_material::prelude::*;
use tab_groups::TabRow;

impl Explorer {
    pub(crate) fn vertical_tab_rows(&self) -> usize {
        tab_groups::rows(&self.tabs, &self.tab_ui.collapsed_groups).len()
    }

    pub(crate) fn render_vertical_tabs(&self, cx: &mut Context<Self>) -> AnyElement {
        let compact = !self.fixed_tabs() && self.settings.bool("verticalTabsCollapsed");
        let visible = tab_groups::rows(&self.tabs, &self.tab_ui.collapsed_groups);
        let keys: HashSet<_> = visible
            .iter()
            .map(|row| match row {
                TabRow::Tab(index) => (false, self.tabs[*index].id),
                TabRow::Group { id, .. } => (true, *id),
            })
            .collect();
        self.tab_ui
            .drop_rows
            .borrow_mut()
            .retain(|row| keys.contains(&row.id) || row.id == (true, 0));
        self.tab_ui
            .bounds
            .borrow_mut()
            .retain(|(id, _)| keys.contains(&(false, *id)));
        let mut rows = div()
            .id("vertical-tabs-list")
            .flex()
            .flex_col()
            .gap_1()
            .w_full()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.tab_ui.scroll)
            .children(visible.iter().map(|row| match *row {
                TabRow::Tab(index) => self.render_tab_item(index, true, compact, cx),
                TabRow::Group {
                    id,
                    start,
                    end,
                    count,
                } => self.render_tab_group(id, start, end, count, compact, cx),
            }));
        let drops = self.tab_ui.drop_rows.clone();
        let end = self.tabs.len();
        rows = rows.child(crate::ui_test::probe(
            "vertical-tabs-ungrouped-drop",
            div()
                .relative()
                .min_h(px(if self.stacked_nav() { 12. } else { 36. }))
                .w_full()
                .flex_1()
                .child(
                    canvas(
                        move |bounds, _, _| {
                            let mut rows = drops.borrow_mut();
                            let value = DropRow {
                                id: (true, 0),
                                bounds,
                                before: end,
                                after: end,
                                group: None,
                            };
                            if let Some(old) = rows.iter_mut().find(|row| row.id == (true, 0)) {
                                *old = value;
                            } else {
                                rows.push(value);
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                ),
        ));
        let strip = self.tab_ui.strip.clone();
        let heading = div()
            .flex()
            .text_color(self.navigation_tokens().text)
            .items_center()
            .justify_between()
            .h(px(36.))
            .flex_shrink_0()
            .when(!compact, |d| {
                d.child(
                    div()
                        .pl_2()
                        .text_size(theme::text_size(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(
                            if self.shell() == aether_core::skin_plugins::Shell::Workset {
                                self.t("工作集", "Worksets")
                            } else {
                                self.t("标签页", "Tabs")
                            },
                        ),
                )
            })
            .when(
                self.shell() == aether_core::skin_plugins::Shell::Workset
                    && self.page == Page::Files
                    && !self.tab().home,
                |d| {
                    d.child(div().flex_1()).child(crate::ui_test::probe(
                        "workset-manage",
                        IconButton::new(
                            "workset-manage",
                            icon("save").color(self.navigation_tokens().secondary),
                            self.t("保存与打开工作集", "Save or open worksets"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(|this, _, window, cx| this.edit_workset(window, cx))),
                    ))
                },
            )
            .child(crate::ui_test::probe(
                "vertical-tabs-collapse",
                IconButton::new(
                    "vertical-tabs-collapse",
                    icon(if self.fixed_tabs() {
                        "add"
                    } else if compact {
                        "left_panel_open"
                    } else {
                        "left_panel_close"
                    })
                    .color(self.navigation_tokens().secondary),
                    self.t(
                        if self.fixed_tabs() {
                            "新建标签"
                        } else if compact {
                            "展开标签栏"
                        } else {
                            "收起标签栏"
                        },
                        if self.fixed_tabs() {
                            "New tab"
                        } else if compact {
                            "Expand tab bar"
                        } else {
                            "Collapse tab bar"
                        },
                    ),
                )
                .button_size(ButtonSize::Small)
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.fixed_tabs() {
                        this.new_default_tab(window, cx);
                        return;
                    }
                    this.set_setting("verticalTabsCollapsed", (!compact).into(), cx);
                })),
            ));
        let content = div()
            .id("vertical-tabs-region")
            .role(accesskit::Role::TabList)
            .aria_label(self.t("文件标签页", "File tabs"))
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                canvas(
                    move |bounds, _, _| {
                        *strip.borrow_mut() = bounds;
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .child(rows.flex_1())
            .child(scrollbars::on_hover(
                gpui_kit::base::Scrollbar::vertical(&self.tab_ui.scroll)
                    .id("vertical-tabs-scrollbar"),
                "vertical-tabs-scroll-area",
            ));
        let footer = crate::ui_test::probe(
            "vertical-new-group",
            MaterialButton::new("vertical-new-group")
                .variant(ButtonVariant::Text)
                .w_full()
                .h(px(36.))
                .text_color(self.navigation_tokens().text)
                .icon(icon("create_new_folder"))
                .when(!compact, |b| b.child(self.t("新建分组", "New group")))
                .accessibility_label(self.t("新建分组", "New group"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.edit_tab_group(this.tab().id, None, window, cx);
                })),
        );
        crate::ui_test::probe(
            "vertical-tabs",
            div()
                .when(self.stacked_nav(), |d| d.h_full())
                .w(px(
                    if self.stacked_nav() || (self.fixed_tabs() && self.composed()) {
                        f32::from(self.geometry().sidebar_width)
                    } else if compact {
                        88.
                    } else {
                        self.settings.number("verticalTabsWidth") as f32
                    },
                ))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .when(self.fixed_tabs(), |d| d.px(px(12.)))
                .gap_2()
                .min_h_0()
                .child(heading)
                .child(content)
                .when(!self.fixed_tabs(), |d| d.child(footer)),
        )
    }

    fn render_tab_group(
        &self,
        id: u64,
        start: usize,
        end: usize,
        count: usize,
        compact: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let group = self.tabs[start].group.as_ref().expect("group row").clone();
        let name = group.borrow().name.clone();
        let tint = group.borrow().color.value();
        let collapsed = self.tab_ui.collapsed_groups.contains(&id);
        let active = (start..end).contains(&self.active_tab);
        let members: Vec<_> = self.tabs[start..end].iter().map(|tab| tab.id).collect();
        let drops = self.tab_ui.drop_rows.clone();
        let record_group = group.clone();
        let header = div()
            .id(("tab-group", id))
            .role(accesskit::Role::Group)
            .aria_label(format!("{name} · {count}"))
            .relative()
            .flex()
            .items_center()
            .gap_1()
            .h(px(36.))
            .flex_shrink_0()
            .rounded(px(10.))
            .bg(if active && collapsed {
                theme::tokens().selected_bg
            } else {
                self.navigation_tokens().inset
            })
            .text_color(if active && collapsed {
                theme::tokens().selected_fg
            } else {
                self.navigation_tokens().text
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.press_tab_group(members.clone(), event.position, window);
                    cx.stop_propagation();
                    window.prevent_default();
                }),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if std::mem::take(&mut this.tab_ui.suppress_click) {
                    return;
                }
                if !this.tab_ui.collapsed_groups.remove(&id) {
                    this.tab_ui.collapsed_groups.insert(id);
                }
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, window, cx| {
                    this.tab_group_menu(id, window, cx);
                    cx.stop_propagation();
                }),
            )
            .child(
                canvas(
                    move |bounds, _, _| {
                        let mut rows = drops.borrow_mut();
                        let value = DropRow {
                            id: (true, id),
                            bounds,
                            before: start,
                            after: end,
                            group: Some(record_group.clone()),
                        };
                        if let Some(old) = rows.iter_mut().find(|row| row.id == (true, id)) {
                            *old = value;
                        } else {
                            rows.push(value);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .child(
                div()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.tab_ui.pressed = None;
                            cx.stop_propagation();
                        }),
                    )
                    .child(crate::ui_test::probe(
                        format!("tab-group-toggle-{id}"),
                        IconButton::new(
                            ("group-toggle", id),
                            icon(if collapsed {
                                "chevron_right"
                            } else {
                                "expand_more"
                            })
                            .size(px(16.))
                            .color(rgb(tint)),
                            format!(
                                "{} · {name}",
                                self.t(
                                    if collapsed {
                                        "展开子项"
                                    } else {
                                        "收起子项"
                                    },
                                    if collapsed {
                                        "Expand subitems"
                                    } else {
                                        "Collapse subitems"
                                    }
                                )
                            ),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            if !this.tab_ui.collapsed_groups.remove(&id) {
                                this.tab_ui.collapsed_groups.insert(id);
                            }
                            cx.notify();
                        })),
                    )),
            )
            .when(compact, |d| {
                d.child(div().size(px(8.)).rounded_full().bg(rgb(tint)))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(theme::text_size(11.))
                            .child(name.chars().next().unwrap_or(' ').to_string()),
                    )
            })
            .when(!compact, |d| {
                d.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(theme::text_size(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(name.clone()),
                )
                .child(
                    div()
                        .text_size(theme::text_size(12.))
                        .text_color(theme::tokens().secondary)
                        .child(count.to_string()),
                )
                .child(
                    div()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.tab_ui.pressed = None;
                                cx.stop_propagation();
                            }),
                        )
                        .child(
                            IconButton::new(
                                ("group-menu", id),
                                icon("more_horiz"),
                                self.t("管理分组", "Manage group"),
                            )
                            .button_size(ButtonSize::ExtraSmall)
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.tab_group_menu(id, window, cx);
                                },
                            )),
                        ),
                )
            });
        let header = crate::ui_test::probe(format!("tab-group-{id}"), header);
        if compact {
            MaterialTooltip::plain(format!("group-tooltip-{id}"), format!("{name} · {count}"))
                .placement(gpui_kit::base::Placement::Right)
                .trigger(header)
                .into_any_element()
        } else {
            header
        }
    }

    pub(super) fn vertical_tab_landing(&self, position: Point<Pixels>) -> Option<TabLanding> {
        let rows = self.tab_ui.drop_rows.borrow();
        let hit = rows
            .iter()
            .find(|row| row.bounds.contains(&position))
            .or_else(|| {
                rows.iter()
                    .filter(|row| row.bounds.top() >= position.y)
                    .min_by(|a, b| {
                        a.bounds
                            .top()
                            .partial_cmp(&b.bounds.top())
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
            })?;
        Some(TabLanding {
            boundary: if hit.id.0 && hit.id.1 != 0 {
                hit.after
            } else if position.y < hit.bounds.center().y {
                hit.before
            } else {
                hit.after
            },
            group: hit.group.clone(),
        })
    }
}
