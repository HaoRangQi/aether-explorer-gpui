use crate::{
    app::{Explorer, location_display},
    state::{
        ViewMode, location_title,
        projection::{Group, Sort},
    },
    theme,
    views::{file_actions::FileAction, icon},
};
use aether_core::material_plugins::{ToolbarPalette, ToolbarStyle};
use aether_core::settings::toolbar::ToolbarLayout;
use aether_core::{Location, operations::FileOperation};
use aether_platform::dialogs;
use gpui_kit::{
    base::ElementExt,
    component::{Sizable, Size, input::Input},
    prelude::*,
    *,
};
use gpui_kit_material::prelude::*;

mod actions;
mod material;
mod sidebar_shell;
mod view_switcher;

const MIN_SEARCH_WITH_ICON: f32 = 176.;

impl Explorer {
    pub(crate) fn close_directory_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_directory_search(window, cx);
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn clear_directory_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        // set_value 不发送 Change；查询与输入框必须一起清空。
        self.tab_mut().browser_mut().query.clear();
        self.search_input.focus_handle(cx).focus(window, cx);
        self.schedule_search(cx);
    }

    // 最窄内容区也能并排放下七个图标，保留 Material 的纵向点击区。
    pub(in crate::views) fn toolbar_icon_width() -> Pixels {
        theme::text_size(32.).min(px(40.))
    }

    fn quick_create(&mut self, clicks: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.quick_create_generation += 1;
        let generation = self.quick_create_generation;
        let location = self.tab().pane().location.clone();
        if clicks >= 2 {
            self.more_menu = false;
            if clicks == 2
                && let Err(error) =
                    crate::app::open_window(self.services.clone(), self.paths.clone(), location, cx)
            {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
            return;
        }
        // Match the original: a double click cancels the pending single-click tab.
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(220))
                .await;
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |this, cx| {
                    if this.quick_create_generation == generation {
                        this.more_menu = false;
                        this.new_tab(location, window, cx);
                        this.focus.focus(window, cx);
                    }
                });
            });
        })
        .detach();
    }

    pub fn begin_path_edit(
        &mut self,
        select_all: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.typeahead.clear();
        let value = location_display(&self.tab().pane().location);
        self.path_input
            .update(cx, |state, cx| state.set_value(value, window, cx));
        self.path_editing = true;
        self.path_input.focus_handle(cx).focus(window, cx);
        if select_all {
            self.path_input
                .update(cx, |state, cx| state.select_all(window, cx));
        }
        self.suggest_paths(String::new(), window, cx);
    }

    pub(crate) fn import_into_current(
        &mut self,
        folder: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target_dir) = self.local_directory() else {
            return;
        };
        let initial = target_dir.clone();
        self.native_dialog_in(
            async move {
                if folder {
                    dialogs::choose_directory(Some(&initial))
                        .await
                        .map(|path| path.into_iter().collect())
                } else {
                    dialogs::choose_files(true, &[]).await
                }
            },
            window,
            cx,
            move |this, sources, window, cx| match sources {
                Ok(sources) if !sources.is_empty() => {
                    this.prepare(
                        FileOperation::Copy {
                            sources,
                            target_dir,
                        },
                        window,
                        cx,
                    );
                }
                Ok(_) => {}
                Err(error) => {
                    this.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
            },
        );
    }

    pub(in crate::views) fn render_address(&self, cx: &mut Context<Self>) -> AnyElement {
        let location = self.tab().pane().location.clone();
        let mut crumbs = match &location {
            Location::Local(path) => path
                .ancestors()
                .take(5)
                .map(|path| Location::Local(path.to_owned()))
                .collect::<Vec<_>>(),
            Location::Snapshot(item) => std::iter::successors(Some(item.clone()), |n| n.parent())
                .take(5)
                .map(Location::Snapshot)
                .collect(),
            _ => Vec::new(),
        };
        crumbs.reverse();
        let crumb_count = crumbs.len();
        let favorite = self.sidebar.is_favorite(&location);
        div()
            .id("address-bar")
            .key_context("AddressBar")
            .on_action(cx.listener(Self::path_tab))
            .relative()
            .capture_key_down(cx.listener(Self::path_key_down))
            .flex()
            .flex_1()
            .min_w_0()
            .h(px(40.))
            .items_center()
            .gap_1()
            .px_2()
            .rounded(px(12.))
            .bg(theme::tokens().search)
            .when(matches!(location, Location::Local(_)), |bar| {
                bar.child(
                    IconButton::new(
                        "copy-current-path",
                        icon("content_copy"),
                        self.t("复制当前路径", "Copy current path"),
                    )
                    .button_size(ButtonSize::ExtraSmall)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let path = location_display(&this.tab().pane().location);
                        let result = this.native_clipboard.borrow_mut().write_text(&path);
                        match result {
                            Ok(()) => this.show_notice(this.t("路径已复制", "Path copied"), cx),
                            Err(error) => this.error = Some(crate::i18n::display_error(error)),
                        }
                        cx.notify();
                    }))
                    .map(|button| crate::ui_test::probe("copy-current-path", button)),
                )
            })
            .child(div().flex_1().min_w_0().overflow_hidden().map(|slot| {
                if self.path_editing {
                    slot.child(
                        Input::new(&self.path_input)
                            .aria_label(self.t("路径", "Path"))
                            .appearance(false)
                            .with_size(Size::XSmall)
                            .p_0()
                            .h(px(24.))
                            .text_size(theme::text_size(13.)),
                    )
                } else {
                    let scroll = self.address_ui.crumbs.clone();
                    let previous = scroll.max_offset().x;
                    slot.child(
                        div()
                            .id("breadcrumbs")
                            .flex()
                            .items_center()
                            .gap_1()
                            .min_w_0()
                            .overflow_x_scroll()
                            .track_scroll(&scroll)
                            // 仅在溢出量变化时露出末级目录，不抢走用户的横向滚动。
                            .on_prepaint(move |_, window, _| {
                                let overflow = scroll.max_offset().x;
                                if overflow > px(0.) && overflow != previous {
                                    scroll.set_offset(point(-overflow, px(0.)));
                                    window.refresh();
                                }
                            })
                            .when(crumbs.is_empty(), |row| {
                                row.child(
                                    div()
                                        .px_2()
                                        .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                                        .child(location_title(&location)),
                                )
                            })
                            .when(matches!(location, Location::Snapshot(_)), |row| {
                                row.child(
                                    icon("folder_zip")
                                        .size(px(18.))
                                        .color(color(ColorRole::PRIMARY)),
                                )
                            })
                            .when(matches!(location, Location::Local(_)), |row| {
                                row.child(
                                    IconButton::new(
                                        "favorite-current-path",
                                        gpui_kit_material::icons::Icon::from(
                                            gpui_kit_material::icons::Symbol::named("star")
                                                .unwrap()
                                                .icon()
                                                .style(gpui_kit_material::icons::Style::Rounded)
                                                .filled(favorite),
                                        )
                                        .color(
                                            if favorite {
                                                color(ColorRole::PRIMARY)
                                            } else {
                                                theme::tokens().secondary
                                            },
                                        ),
                                        if favorite {
                                            self.t(
                                                "取消收藏当前目录",
                                                "Remove current folder from Favorites",
                                            )
                                        } else {
                                            self.t(
                                                "收藏当前目录",
                                                "Add current folder to Favorites",
                                            )
                                        },
                                    )
                                    .button_size(ButtonSize::ExtraSmall)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let location = this.tab().pane().location.clone();
                                        let store = this.services.store.clone();
                                        this.job(
                                            move || {
                                                let enabled = !store
                                                    .favorites()
                                                    .map_err(crate::i18n::UiError::from)?
                                                    .contains(&location);
                                                store
                                                    .set_favorite(&location, enabled)
                                                    .map_err(crate::i18n::UiError::from)?;
                                                Ok(enabled)
                                            },
                                            |this, result, cx| {
                                                match result {
                                                    Ok(true) => this.show_notice(
                                                        this.t(
                                                            "已添加到收藏",
                                                            "Added to Favorites",
                                                        ),
                                                        cx,
                                                    ),
                                                    Ok(false) => this.show_notice(
                                                        this.t(
                                                            "已从收藏移除",
                                                            "Removed from Favorites",
                                                        ),
                                                        cx,
                                                    ),
                                                    Err(error) => this.error = Some(error),
                                                };
                                                this.refresh_sidebar_tags(cx);
                                            },
                                            cx,
                                        );
                                    }))
                                    .map(|button| {
                                        crate::ui_test::probe("favorite-current-path", button)
                                    }),
                                )
                                .child(
                                    icon("folder")
                                        .size(px(16.))
                                        .color(theme::tokens().secondary),
                                )
                            })
                            .children(crumbs.into_iter().enumerate().map(|(index, crumb)| {
                                let label = location_title(&crumb);
                                let current = index + 1 == crumb_count;
                                div()
                                    .flex()
                                    // 优先保留当前目录；较长的上级目录先省略，仍可逐级点击。
                                    .min_w(px(if index > 0 { 50. } else { 32. }))
                                    .when(current, |row| row.flex_shrink_0())
                                    .items_center()
                                    .gap_1()
                                    .when(index > 0, |row| {
                                        row.child(
                                            icon("chevron_right")
                                                .size(px(14.))
                                                .color(theme::tokens().secondary),
                                        )
                                    })
                                    .child(
                                        MaterialButton::new(("breadcrumb", index))
                                            .variant(ButtonVariant::Text)
                                            .button_size(ButtonSize::ExtraSmall)
                                            .text_color(theme::tokens().text)
                                            .max_w(px(170.))
                                            .when(!current, |button| {
                                                button.flex_shrink_1().min_w(px(32.)).px_1()
                                            })
                                            .accessibility_label(label.clone())
                                            .child(div().truncate().child(label))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.navigate(crumb.clone(), window, cx)
                                            }))
                                            .map(|button| {
                                                crate::ui_test::probe(
                                                    ("address-crumb", index),
                                                    button,
                                                )
                                            }),
                                    )
                            })),
                    )
                }
            }))
            .child(
                MaterialButton::new("edit-path")
                    .accessibility_label(self.t("编辑路径", "Edit path"))
                    .button_size(ButtonSize::ExtraSmall)
                    .variant(ButtonVariant::Text)
                    .px_0()
                    .min_w(px(32.))
                    .w(Self::toolbar_icon_width())
                    .child(crate::views::expressive::nav_mark(
                        "edit-path-petal",
                        "edit",
                        true,
                        ColorRole::PRIMARY,
                    ))
                    .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                        this.begin_path_edit(event.click_count() >= 2, window, cx)
                    }))
                    .map(|button| crate::ui_test::probe("edit-path", button)),
            )
            .when(self.path_editing, |bar| self.with_path_menu(bar, cx))
            .map(|bar| crate::ui_test::probe("address-bar", bar))
    }

    pub(in crate::views) fn render_directory_search(
        &self,
        show_icon: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        SearchField::new(&self.search_input)
            .id("directory-search")
            .when(show_icon, |field| {
                field.leading(icon("search").size(px(20.)))
            })
            .when(!self.tab().browser().query.is_empty(), |field| {
                field.trailing(
                    IconButton::new(
                        "clear-search",
                        icon("close"),
                        self.t("清空搜索", "Clear search"),
                    )
                    .button_size(ButtonSize::ExtraSmall)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.clear_directory_search(window, cx);
                    }))
                    .map(|button| crate::ui_test::probe("clear-search", button)),
                )
            })
            .field_style(SearchFieldStyle::Standard)
            .h(px(40.))
            .rounded(px(12.))
            .bg(theme::tokens().search)
            .map(|field| crate::ui_test::probe("directory-search", field))
    }

    fn render_sort_menu(&self, overflow: bool, cx: &mut Context<Self>) -> AnyElement {
        let mut menu = MaterialMenu::new("sort-options").width(230.);
        let current = self.tab().view_for(self.tab().active_pane());
        let revision = self.plugin_workbench.registry.revision;
        let target = (
            self.tab().id,
            self.tab().pane().id,
            self.tab().pane().generation,
        );
        let views = &self.plugin_workbench.file_views;
        for (index, (key, view)) in views.iter().enumerate() {
            let key = key.clone();
            let label = if views
                .iter()
                .filter(|(_, v)| v.title() == view.title())
                .count()
                > 1
            {
                format!("{} · {}", view.title(), key.plugin_id)
            } else {
                view.title().to_owned()
            };
            let selected = current == Some(&key);
            let label = if selected {
                format!("{} · {label}", self.t("取消分组", "Ungroup"))
            } else if self.language == crate::i18n::Language::English {
                format!("Group by {label}")
            } else {
                format!("按{label}分组")
            };
            menu = menu.item(
                MaterialMenuItem::new(label)
                    .divider(index + 1 == views.len())
                    .leading(crate::ui_test::probe(
                        format!("file-view:{}", key.plugin_id),
                        icon("extension"),
                    ))
                    .selected(selected)
                    .disabled(self.tab().pane().category_scope.is_some())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let pane = this.tab().pane();
                        if this.plugin_workbench.registry.revision == revision
                            && target == (this.tab().id, pane.id, pane.generation)
                        {
                            if selected {
                                this.set_group(Group::None, cx);
                            } else {
                                this.set_file_view(key.clone(), cx);
                            }
                        }
                    })),
            );
        }
        for (sort, label) in [
            (Sort::Name, "名称"),
            (Sort::Modified, "修改日期"),
            (Sort::Size, "大小"),
            (Sort::Packed, "压缩后"),
            (Sort::Kind, "类型"),
            (Sort::Created, "创建日期"),
            (Sort::Added, "添加日期"),
            (Sort::LastOpened, "上次打开"),
            (Sort::Extension, "扩展名"),
            (Sort::Directory, "所在目录"),
            (Sort::Tags, "标签"),
        ] {
            if !sort.supported(&self.tab().pane().location) {
                continue;
            }
            let label = if sort == Sort::Packed {
                self.t(label, "Packed")
            } else {
                crate::i18n::tr(label)
            };
            menu = menu.item(
                MaterialMenuItem::new(label)
                    .selected(self.tab().browser().sort == sort)
                    .on_click(cx.listener(move |this, _, _, cx| this.cycle_sort(sort, cx))),
            );
        }
        menu = menu.item(
            MaterialMenuItem::new("降序排列")
                .selected(self.tab().browser().descending)
                .divider(true)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.tab_mut().browser_mut().descending = !this.tab().browser().descending;
                    this.reproject(cx);
                })),
        );
        for (group, label) in [
            (Group::None, "不分组"),
            (Group::Kind, "按类型分组"),
            (Group::Size, "按大小分组"),
            (Group::Name, "按名称分组"),
            (Group::Modified, "按修改日期分组"),
            (Group::Created, "按创建日期分组"),
            (Group::Added, "按添加日期分组"),
            (Group::LastOpened, "按上次打开分组"),
            (Group::Application, "按应用程序分组"),
            (Group::Tags, "按标签分组"),
        ] {
            if !group.supported(&self.tab().pane().location) {
                continue;
            }
            menu = menu.item(
                MaterialMenuItem::new(label)
                    .selected(current.is_none() && self.tab().browser().group == group)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_group(group, cx))),
            );
        }
        MenuPopup::new(
            "sort-menu",
            self.toolbar_action_button(
                "sort",
                "layers",
                "排序和分组",
                "Sort and group",
                overflow,
                None,
            )
            .map(|button| crate::ui_test::probe("sort", button)),
            menu,
        )
        .open(self.sort_menu)
        .on_open_change(cx.listener(|this, open, _, cx| {
            this.sort_menu = *open;
            cx.notify();
        }))
        .into_any_element()
    }

    fn render_toolbar_actions(
        &self,
        wrapped: bool,
        style: Option<&ToolbarStyle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let glass = !wrapped && self.toolbar_backdrop("toolbar-actions-glass", window, cx);
        let actions = div()
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .p_1()
            .py(theme::text_size(4.))
            .when(wrapped, |actions| {
                actions
                    .w_full()
                    .min_w_0()
                    .flex_wrap()
                    .gap_y(theme::text_size(16.))
            })
            .map(|actions| {
                if glass {
                    actions.rounded_full()
                } else if let Some(style) = style {
                    material::surface(actions, &material::palette(style).container)
                        .when(wrapped, |row| {
                            row.rounded(px(f32::from(style.wrapped_radius)))
                        })
                } else {
                    actions
                        .rounded(px(self.geometry().toolbar_radius.into()))
                        .bg(theme::tokens().block)
                }
            });
        #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
        let actions = actions.when_some(style.filter(|_| glass), |actions, style| {
            actions.child(self.toolbar_backdrop_layer(
                "toolbar-actions-glass",
                &material::palette(style).container,
                window,
                cx,
            ))
        });
        #[cfg(not(all(feature = "toolbar-glass", target_os = "macos")))]
        let _ = window;
        actions
            .children(
                ToolbarLayout::from_settings(&self.settings)
                    .visible()
                    .into_iter()
                    .map(|item| {
                        crate::ui_test::probe(
                            format!("toolbar-item-{}", item.id()),
                            self.render_toolbar_action(
                                item,
                                false,
                                style.map(material::palette),
                                cx,
                            ),
                        )
                    }),
            )
            .map(|actions| crate::ui_test::probe("toolbar-actions", actions))
            .into_any_element()
    }

    pub fn render_toolbar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if ToolbarLayout::from_settings(&self.settings)
            .visible()
            .contains(&aether_core::settings::toolbar::ToolbarItem::Terminal)
        {
            self.cache_terminal_trigger();
        }
        self.prepare_toolbar_inputs(window, cx);
        self.render_prepared_toolbar(window, cx)
    }

    pub(in crate::views) fn prepare_toolbar_inputs(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for (input, source) in [
            (&self.search_input, "搜索当前目录"),
            (&self.path_input, "输入路径或目录关键词"),
        ] {
            let placeholder = crate::i18n::tr(source);
            if input.read(cx).presentation().placeholder().as_ref() != placeholder {
                input.update(cx, |input, cx| {
                    input.set_placeholder(placeholder, window, cx)
                });
            }
        }
    }

    fn render_prepared_toolbar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.shell() != aether_core::skin_plugins::Shell::Classic {
            return self.render_sidebar_toolbar(window, cx);
        }
        let location = self.tab().pane().location.clone();
        let scale = f32::from(theme::text_size(14.)) / 14.;
        let rail = if !self.vertical_tabs() || self.stacked_nav() {
            0.
        } else if self.settings.bool("verticalTabsCollapsed") {
            88. + f32::from(self.geometry().gap)
        } else {
            self.settings.number("verticalTabsWidth") as f32 + f32::from(self.geometry().gap)
        };
        let available = self.skin_ui.toolbar_width.get().unwrap_or_else(|| {
            f32::from(window.viewport_size().width)
                - rail
                - if self.sidebar_visible {
                    f32::from(self.geometry().sidebar_width) + f32::from(self.geometry().gap)
                } else {
                    0.
                }
        }) - 48. * scale;
        // 预留标题、四处间距、双栏开关及分隔线；常用动作按组换行。
        let action_count = ToolbarLayout::from_settings(&self.settings).visible().len();
        let has_actions = action_count > 0;
        let actions_width = action_count as f32 * f32::from(Self::toolbar_icon_width());
        let row_width = (136. + 4. * 12. + 8. + view_switcher::WIDTH + 32.) * scale;
        let wrapped = available < row_width + actions_width + 1.;
        // 两个历史按钮、两处间距和地址栏放不下时，地址栏独占一行。
        let search_width = 224_f32.max(MIN_SEARCH_WITH_ICON * scale);
        let stacked = available < search_width + (64. + 16. + 176.) * scale;
        let show_search_icon = available >= (64. + 8. + MIN_SEARCH_WITH_ICON) * scale;
        let style = self.toolbar_style();
        let palette = style.map(material::palette);
        let dual = self.tab().is_dual();
        div()
            .id("file-toolbar")
            .relative()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .px_3()
            .pt_2()
            .pb_2()
            .gap_2()
            // 大字号下仍需给末行按钮向下扩展的命中区留出空间。
            .when(stacked, |toolbar| toolbar.pt_1().gap_1())
            .when(self.wallpaper_glass_mode(), |toolbar| {
                toolbar.child(self.glass_probe(crate::views::glass::integration::Slot::Toolbar, 0))
            })
            .when(stacked, |toolbar| {
                toolbar.child(
                    div()
                        .flex()
                        .items_center()
                        .h(theme::text_size(48.))
                        .child(self.render_address(cx)),
                )
            })
            .child(
                div()
                    .id("navigation-row")
                    .flex()
                    .items_center()
                    .h(px(48. * scale))
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .child(
                                IconButton::new("back", icon("arrow_back"), self.t("后退", "Back"))
                                    .button_size(ButtonSize::ExtraSmall)
                                    .disabled(self.tab().browser().navigation.target(-1).is_none())
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.navigate_history(-1, window, cx)
                                    })),
                            )
                            .child(
                                IconButton::new(
                                    "forward",
                                    icon("arrow_forward"),
                                    self.t("前进", "Forward"),
                                )
                                .button_size(ButtonSize::ExtraSmall)
                                .disabled(self.tab().browser().navigation.target(1).is_none())
                                .on_click(cx.listener(
                                    |this, _, window, cx| this.navigate_history(1, window, cx),
                                )),
                            )
                            .map(|history| crate::ui_test::probe("navigation-history", history)),
                    )
                    .when(!stacked, |row| row.child(self.render_address(cx)))
                    .child(
                        div()
                            .when(stacked, |slot| slot.flex_1().min_w_0())
                            .when(!stacked, |slot| slot.w(px(search_width)).flex_shrink_0())
                            .child(self.render_directory_search(show_search_icon, cx)),
                    ),
            )
            .child(
                div()
                    .id("directory-actions-row")
                    .flex()
                    .items_center()
                    .gap_3()
                    .when(available < 240. * scale, |row| row.gap_1())
                    .min_h(px(48. * scale))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(theme::text_size(17.))
                            .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                            .child(location_title(&location)),
                    )
                    .when(has_actions && !wrapped, |row| {
                        row.child(self.render_toolbar_actions(false, style, window, cx))
                    })
                    .child(self.render_view_switcher(palette, window, cx))
                    .child(
                        div()
                            .h(px(24.))
                            .w(px(1.))
                            .bg(color(ColorRole::OUTLINE_VARIANT)),
                    )
                    .child(
                        IconButton::new(
                            "dual-layout",
                            icon("vertical_split"),
                            self.t("双栏布局", "Dual pane layout"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .variant(if dual && palette.is_none() {
                            IconButtonVariant::Tonal
                        } else {
                            IconButtonVariant::Standard
                        })
                        .toggle(true)
                        .selected(dual)
                        .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                            this.toggle_dual(cx);
                            // 鼠标切换布局后继续操作文件；键盘激活则保留工具栏焦点。
                            if !event.is_keyboard() {
                                this.focus.focus(window, cx);
                            }
                        }))
                        .map(|button| crate::ui_test::probe("dual-layout", button))
                        .when_some(palette, |button, p| {
                            #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
                            if self.toolbar_backdrop("dual-layout-glass", window, cx) {
                                return div()
                                    .relative()
                                    .flex()
                                    .flex_shrink_0()
                                    .child(self.toolbar_backdrop_layer(
                                        "dual-layout-glass",
                                        &p.container,
                                        window,
                                        cx,
                                    ))
                                    .when(dual, |surface| {
                                        surface.child(
                                            div()
                                                .absolute()
                                                .size_full()
                                                .rounded_full()
                                                .bg(color(ColorRole::PRIMARY).opacity(0.16)),
                                        )
                                    })
                                    .child(button)
                                    .into_any_element();
                            }
                            material::button(button, if dual { &p.selected } else { &p.container })
                        }),
                    ),
            )
            .when(has_actions && wrapped, |toolbar| {
                toolbar.child(self.render_toolbar_actions(true, style, window, cx))
            })
            .map(|toolbar| crate::ui_test::probe("file-toolbar", toolbar))
            .into_any_element()
    }
}
