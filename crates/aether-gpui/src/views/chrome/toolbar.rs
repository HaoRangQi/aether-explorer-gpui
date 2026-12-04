use crate::{
    app::{Explorer, location_display},
    state::{
        Page, ViewMode, location_title,
        projection::{Group, Sort},
    },
    theme,
    views::{file_actions::FileAction, icon},
};
use aether_core::{Location, operations::FileOperation};
use aether_platform_macos::dialogs;
use gpui_kit::{
    component::{Sizable, Size, input::Input},
    prelude::*,
    *,
};
use gpui_kit_material::prelude::*;

impl Explorer {
    fn quick_create(&mut self, clicks: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.quick_create_generation += 1;
        let generation = self.quick_create_generation;
        let location = self.tab().pane().location.clone();
        if clicks >= 2 {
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
                        this.new_tab(location, window, cx);
                    }
                });
            });
        })
        .detach();
    }

    pub fn begin_path_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = location_display(&self.tab().pane().location);
        self.path_input
            .update(cx, |state, cx| state.set_value(value, window, cx));
        self.path_editing = true;
        self.path_input.focus_handle(cx).focus(window, cx);
        cx.notify();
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

    fn render_address(&self, cx: &mut Context<Self>) -> AnyElement {
        let location = self.tab().pane().location.clone();
        let mut crumbs = if let Location::Local(path) = &location {
            path.ancestors()
                .take(5)
                .map(|path| path.to_owned())
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        crumbs.reverse();
        let favorite = self.sidebar.is_favorite(&location);
        div()
            .id("address-bar")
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
                    })),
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
                    slot.child(
                        div()
                            .id("breadcrumbs")
                            .flex()
                            .items_center()
                            .gap_1()
                            .min_w_0()
                            .overflow_x_scroll()
                            .when(crumbs.is_empty(), |row| {
                                row.child(
                                    div()
                                        .px_2()
                                        .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                                        .child(location_title(&location)),
                                )
                            })
                            .when(!crumbs.is_empty(), |row| {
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
                            .children(crumbs.into_iter().enumerate().map(|(index, path)| {
                                let label = path
                                    .file_name()
                                    .map(|name| name.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| "Macintosh HD".into());
                                div()
                                    .flex()
                                    .flex_shrink_0()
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
                                            .max_w(px(170.))
                                            .child(div().truncate().child(label))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.navigate(
                                                    Location::Local(path.clone()),
                                                    window,
                                                    cx,
                                                )
                                            })),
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
                    .w(px(32.))
                    .child(crate::views::expressive::nav_mark(
                        "edit-path-petal",
                        "edit",
                        true,
                        ColorRole::PRIMARY,
                    ))
                    .on_click(cx.listener(|this, _, window, cx| this.begin_path_edit(window, cx))),
            )
            .into_any_element()
    }

    fn render_sort_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut menu = MaterialMenu::new("sort-options").width(230.);
        for (sort, label) in [
            (Sort::Name, "名称"),
            (Sort::Modified, "修改日期"),
            (Sort::Size, "大小"),
            (Sort::Kind, "类型"),
            (Sort::Created, "创建日期"),
            (Sort::Added, "添加日期"),
            (Sort::LastOpened, "上次打开"),
            (Sort::Extension, "扩展名"),
            (Sort::Directory, "所在目录"),
            (Sort::Tags, "标签"),
        ] {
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
            menu = menu.item(
                MaterialMenuItem::new(label)
                    .selected(self.tab().browser().group == group)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_group(group, cx))),
            );
        }
        MenuPopup::new(
            "sort-menu",
            IconButton::new(
                "sort",
                icon("layers"),
                self.t("排序和分组", "Sort and group"),
            )
            .button_size(ButtonSize::ExtraSmall)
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

    fn render_toolbar_actions(&self, wrapped: bool, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .p_1()
            .when(wrapped, |actions| {
                actions
                    .w_full()
                    .min_w_0()
                    .flex_wrap()
                    .gap_y(theme::text_size(16.))
                    .py(theme::text_size(8.))
            })
            .rounded(px(12.))
            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
            .child(
                IconButton::new(
                    "quick-jump",
                    icon("search").size(px(18.)),
                    self.t("快速前往…", "Quick jump…"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(|this, _, window, cx| this.show_quick_jump(window, cx)))
                .map(|element| crate::ui_test::probe("quick-jump", element)),
            )
            .child(
                IconButton::new(
                    "toolbar-ai-assistant",
                    icon("auto_awesome"),
                    self.t("AI 助手", "AI assistant"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .disabled(!self.file_action_enabled(FileAction::AI))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.run_file_action(FileAction::AI, window, cx)
                }))
                .map(|element| crate::ui_test::probe("toolbar-ai-assistant", element)),
            )
            .child(
                IconButton::new(
                    "file-trays",
                    icon("inventory_2"),
                    self.t("暂存区", "File trays"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .disabled(self.dialog.is_some())
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_file_trays(false, window, cx);
                }))
                .map(|element| crate::ui_test::probe("file-trays", element)),
            )
            .child(
                IconButton::new(
                    "share-files",
                    icon("ios_share"),
                    self.t("共享所选文件", "Share selected files"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .disabled(!self.file_action_enabled(FileAction::Share))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.run_file_action(FileAction::Share, window, cx)
                }))
                .map(|element| crate::ui_test::probe("share-files", element)),
            )
            .child(
                IconButton::new(
                    "transfer-manager",
                    icon("open_in_new"),
                    self.t("传输管理器与任务", "Transfer manager and tasks"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.page = Page::History;
                    this.workspace_focus.focus(window, cx);
                    this.refresh_history(cx);
                    cx.notify();
                }))
                .map(|button| crate::ui_test::probe("transfer-manager", button)),
            )
            .child(
                IconButton::new(
                    "open-terminal",
                    icon("terminal"),
                    self.t("在终端中打开", "Open in Terminal"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .disabled(self.local_directory().is_none() && self.selected().is_empty())
                .on_click(cx.listener(|this, _, window, cx| {
                    this.run_file_action(FileAction::Terminal, window, cx)
                }))
                .map(|button| crate::ui_test::probe("open-terminal", button)),
            )
            .child(
                IconButton::new("tag-files", icon("label"), self.t("设置标签", "Tag files"))
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(self.selected().is_empty())
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.run_file_action(FileAction::Tag, window, cx)
                    }))
                    .map(|button| crate::ui_test::probe("tag-files", button)),
            )
            .child(self.render_sort_menu(cx))
            .child(
                IconButton::new(
                    "preview-toggle",
                    icon("right_panel_open"),
                    self.t("预览", "Preview"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .variant(if self.show_preview {
                    IconButtonVariant::Tonal
                } else {
                    IconButtonVariant::Standard
                })
                .toggle(true)
                .selected(self.show_preview)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.show_preview = !this.show_preview;
                    this.load_preview(window, cx);
                    cx.notify();
                }))
                .map(|button| crate::ui_test::probe("preview-toggle", button)),
            )
            .child(
                IconButton::new(
                    "hidden-toggle",
                    icon("visibility"),
                    self.t("显示隐藏文件", "Show hidden files"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .variant(if self.settings.bool("showHiddenFiles") {
                    IconButtonVariant::Tonal
                } else {
                    IconButtonVariant::Standard
                })
                .toggle(true)
                .selected(self.settings.bool("showHiddenFiles"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.run_file_action(FileAction::Hidden, window, cx)
                }))
                .map(|button| crate::ui_test::probe("hidden-toggle", button)),
            )
            .child(
                IconButton::new(
                    "quick-new-tab",
                    icon("add_to_queue"),
                    self.t(
                        "新建标签（双击新建窗口）",
                        "New tab (double-click for a new window)",
                    ),
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                    this.quick_create(event.click_count(), window, cx);
                }))
                .map(|button| crate::ui_test::probe("quick-new-tab", button)),
            )
            .child(
                IconButton::new("refresh", icon("refresh"), self.t("刷新", "Refresh"))
                    .button_size(ButtonSize::ExtraSmall)
                    .on_click(cx.listener(|this, _, _, cx| this.load_active(cx)))
                    .map(|button| crate::ui_test::probe("refresh", button)),
            )
            .child(self.operation_menu(cx))
            .into_any_element()
    }

    pub fn render_toolbar(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let location = self.tab().pane().location.clone();
        let scale = f32::from(theme::text_size(14.)) / 14.;
        let available = f32::from(window.viewport_size().width)
            - if self.sidebar_visible {
                216. + 12. * scale
            } else {
                0.
            }
            - 48. * scale;
        // 常用动作与视图切换各自保留完整命中区；空间不足时按组换行。
        let wrapped = available < 780. * scale;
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
            .when(self.wallpaper_glass_mode(), |toolbar| {
                toolbar.child(self.glass_probe(crate::views::glass::integration::Slot::Toolbar, 0))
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
                                    .disabled(self.tab().browser().history_index == 0)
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
                                .disabled(
                                    self.tab().browser().history_index + 1
                                        >= self.tab().browser().history.len(),
                                )
                                .on_click(cx.listener(
                                    |this, _, window, cx| this.navigate_history(1, window, cx),
                                )),
                            ),
                    )
                    .child(self.render_address(cx))
                    .child(
                        div().w(px(224.)).flex_shrink_0().child(
                            SearchField::new(&self.search_input)
                                .id("directory-search")
                                .leading(icon("search").size(px(20.)))
                                .when(!self.tab().browser().query.is_empty(), |field| {
                                    field.trailing(
                                        IconButton::new(
                                            "clear-search",
                                            icon("close"),
                                            self.t("清空搜索", "Clear search"),
                                        )
                                        .button_size(ButtonSize::ExtraSmall)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.search_input.update(cx, |state, cx| {
                                                state.set_value("", window, cx)
                                            });
                                            // InputState::set_value does not emit Change.
                                            this.tab_mut().browser_mut().query.clear();
                                            this.search_input.focus_handle(cx).focus(window, cx);
                                            this.schedule_search(cx);
                                        }))
                                        .map(|button| {
                                            crate::ui_test::probe("clear-search", button)
                                        }),
                                    )
                                })
                                .field_style(SearchFieldStyle::Standard)
                                .h(px(40.))
                                .rounded(px(12.))
                                .bg(theme::tokens().search),
                        ),
                    ),
            )
            .child(
                div()
                    .id("directory-actions-row")
                    .flex()
                    .items_center()
                    .gap_3()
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
                    .when(!wrapped, |row| {
                        row.child(self.render_toolbar_actions(false, cx))
                    })
                    .child(
                        div()
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .p_1()
                            .rounded(px(12.))
                            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                            .children(
                                [
                                    (ViewMode::List, "view_list", "列表"),
                                    (ViewMode::Grid, "grid_view", "网格"),
                                    (ViewMode::Columns, "view_column", "分栏"),
                                ]
                                .into_iter()
                                .enumerate()
                                .map(
                                    |(index, (mode, symbol, label))| {
                                        IconButton::new(("view", index), icon(symbol), label)
                                            .button_size(ButtonSize::ExtraSmall)
                                            .variant(if self.tab().mode() == mode {
                                                IconButtonVariant::Tonal
                                            } else {
                                                IconButtonVariant::Standard
                                            })
                                            .toggle(true)
                                            .selected(self.tab().mode() == mode)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.set_view(mode, cx)
                                            }))
                                            .map(|button| {
                                                crate::ui_test::probe(("view", index), button)
                                            })
                                    },
                                ),
                            ),
                    )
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
                        .variant(if self.tab().is_dual() {
                            IconButtonVariant::Tonal
                        } else {
                            IconButtonVariant::Standard
                        })
                        .toggle(true)
                        .selected(self.tab().is_dual())
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_dual(cx)))
                        .map(|button| crate::ui_test::probe("dual-layout", button)),
                    ),
            )
            .when(wrapped, |toolbar| {
                toolbar.child(self.render_toolbar_actions(true, cx))
            })
            .map(|toolbar| crate::ui_test::probe("file-toolbar", toolbar))
            .into_any_element()
    }
}
