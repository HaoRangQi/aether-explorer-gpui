use crate::{
    app::Explorer,
    state::{
        LoadState, ViewMode,
        projection::{Row, format_date, format_entry_size, format_relative_date, kind_label},
    },
    theme,
    views::{
        icon,
        interaction::{DragBadge, FileDrag},
        scrollbars::{self, GUTTER},
    },
};
use aether_core::{FileEntry, skin_plugins::Shell};
use gpui_kit::base::Scrollbar;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
mod access_help;
mod browser;
mod grid;
mod list;
pub(super) mod surfaces;
mod tags;
mod templates;
mod zoom;

// 与目录扫描一致，按当前这一级的文件名判断，不让隐藏目录影响普通子项。
fn file_content_opacity(name: &str, selected: bool) -> f32 {
    if !selected && name.starts_with('.') {
        0.62
    } else {
        1.
    }
}

pub(crate) struct ColumnResize {
    pub start_x: Pixels,
    pub width: f32,
    pub scale: f32,
}

impl Explorer {
    pub fn row_pitch(&self) -> f32 {
        self.row_pitch_for(self.tab().active_pane())
    }
    pub(super) fn row_pitch_for(&self, pane: usize) -> f32 {
        let metrics = self
            .appearance
            .skin
            .views
            .as_ref()
            .map(|v| v.metrics)
            .unwrap_or_default();
        let base = if self.tab().mode_for(pane) == ViewMode::Columns {
            metrics
                .column_height
                .map_or(self.settings.number("columnHeight") as f32, f32::from)
        } else {
            metrics.row_height.map(f32::from).unwrap_or_else(|| {
                match self.settings.string("listDensity") {
                    "relaxed" => 56.,
                    "compact" => 36.,
                    "ultra" => 28.,
                    _ => 40.,
                }
            })
        };
        let zoom = self.file_zoom_factor_for(pane);
        (base * zoom)
            .max(f32::from(theme::text_size((13. * zoom).max(12.))) + 10.)
            .max(24.)
    }
    pub fn grid_geometry(&self) -> (f32, f32) {
        self.grid_geometry_for(self.tab().active_pane())
    }
    pub(super) fn grid_geometry_for(&self, pane: usize) -> (f32, f32) {
        let media =
            !self.settings.bool("mediaGridLinked") && self.tab().panes[pane].projected.has_media;
        let (width, height) = if media {
            (
                self.settings.number("mediaGridWidth").max(100.) as f32,
                self.settings.number("mediaGridHeight").max(100.) as f32,
            )
        } else {
            (
                self.settings.number("gridWidth").max(100.) as f32,
                self.settings.number("gridHeight").max(100.) as f32,
            )
        };
        let zoom = self.file_zoom_factor_for(pane);
        let metrics = self
            .appearance
            .skin
            .views
            .as_ref()
            .map(|v| v.metrics)
            .unwrap_or_default();
        let width = metrics.grid_width.map_or(width, f32::from);
        let height = metrics.grid_height.map_or(height, f32::from);
        let text_growth = (f32::from(theme::text_size(14. * zoom)) - 14. * zoom).max(0.);
        let mut height = (height * zoom).max(84.) + text_growth * 3.;
        if self.short_split_panes()
            && let Some(bounds) = self.pointer.panes.borrow().get(&pane)
        {
            height = height.min(f32::from(bounds.size.height).max(64.));
        }
        (width * zoom, height)
    }
    pub(in crate::views) fn file_drop_area(
        area: Stateful<Div>,
        fallback: Option<usize>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        area.on_drop(cx.listener(move |this, paths: &ExternalPaths, window, cx| {
            if !this.activate_drop_pane(fallback, window, cx) {
                return;
            }
            if let Some(target_dir) = this.local_directory() {
                this.conflict = aether_core::ConflictStrategy::Abort;
                this.prepare(
                    aether_core::operations::FileOperation::Copy {
                        sources: paths.0.iter().cloned().collect(),
                        target_dir,
                    },
                    window,
                    cx,
                );
            }
        }))
        .on_drop(cx.listener(move |this, drag: &FileDrag, window, cx| {
            if !this.activate_drop_pane(fallback, window, cx) {
                return;
            }
            this.receive_file_drop(drag, None, window, cx)
        }))
    }

    fn cycle_pane(&mut self, reverse: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab().visible_browsers().len() > 1 && self.file_shortcuts_allowed(window) {
            let other = self
                .tab()
                .pane_for_browser(self.tab().next_browser(reverse));
            self.activate_file_pane(other, window, cx);
        }
    }

    pub fn render_files(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.plugin_workbench.result_open || self.plugin_workbench.commands_open {
            return self.render_plugin_results(window, cx);
        }
        let shell = self.appearance.skin.layout.shell;
        for pane in self.tab_mut().project_shell(shell) {
            self.load_pane(pane, cx);
        }
        self.pointer.rows.borrow_mut().clear();
        let pane_count = self.tab().panes.len();
        self.pointer.panes.borrow_mut().retain(|index, _| {
            *index < pane_count
                && self
                    .tab()
                    .visible_browsers()
                    .contains(&self.tab().panes[*index].browser_index)
        });
        let context_owner = cx.entity().downgrade();
        let submenu_owner = context_owner.clone();
        use crate::state::pane_layout::PaneLayout;
        let body = match (shell, self.tab().layout.current()) {
            (Shell::Transfer, PaneLayout::SideBySide) => self.render_transfer_panes(cx),
            (Shell::Workset, PaneLayout::LeftMain) => self.render_workset_panes(cx),
            (_, PaneLayout::SideBySide) => self.render_dual_panes(window, cx),
            (_, PaneLayout::Single) => self.single_browser(cx),
            _ => self.render_split_panes(cx),
        };
        let files = div()
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(
                div()
                    .id("file-pane")
                    .relative()
                    .when(!self.settings.bool("useSystemContextMenu"), |d| {
                        d.child(
                            MaterialContextMenu::new("files-context-menu", move |window, cx| {
                                context_owner
                                    .update(cx, |this, cx| this.build_context_menu(window, cx))
                                    .unwrap_or_else(|_| MaterialMenu::new("closed-context"))
                            })
                            .trigger(&self.focus)
                            .when(
                                self.pointer.context_target
                                    == crate::views::file_actions::FileActionTarget::Selection
                                    && self.file_action_enabled(
                                        crate::views::file_actions::FileAction::OpenWith,
                                    ),
                                |menu| {
                                    menu.submenu(
                                        1,
                                        move |_, cx| {
                                            submenu_owner
                                                .update(cx, |this, cx| {
                                                    this.build_open_with_menu(cx)
                                                })
                                                .unwrap_or_else(|_| {
                                                    MaterialMenu::new("closed-open-with")
                                                })
                                        },
                                        self.open_with_menu
                                            == Some(
                                                crate::views::contextmenu::FileMenuOrigin::Context,
                                            ),
                                    )
                                },
                            )
                            .on_submenu_change(cx.listener(|this, open: &bool, _, cx| {
                                if *open {
                                    this.open_with_submenu(
                                        crate::views::contextmenu::FileMenuOrigin::Context,
                                        cx,
                                    );
                                } else if this.open_with_menu
                                    == Some(crate::views::contextmenu::FileMenuOrigin::Context)
                                {
                                    this.open_with_menu = None;
                                    cx.notify();
                                }
                            })),
                        )
                    })
                    .capture_any_mouse_down(cx.listener(
                        |this, event: &MouseDownEvent, window, cx| {
                            if this.tab().visible_browsers().len() > 1
                                && !matches!(event.button, MouseButton::Navigate(_))
                            {
                                let index = this.pointer.panes.borrow().iter().find_map(
                                    |(index, bounds)| {
                                        bounds.contains(&event.position).then_some(*index)
                                    },
                                );
                                if let Some(index) = index {
                                    this.activate_file_pane(index, window, cx);
                                }
                            }
                            if event.button == MouseButton::Right {
                                this.pointer.context_press =
                                    this.pointer.context_press.wrapping_add(1);
                                this.open_with_menu = None;
                                this.pointer.context_target =
                                    crate::views::file_actions::FileActionTarget::Directory;
                                cx.notify();
                            }
                        },
                    ))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _, window, cx| {
                            if this.settings.bool("useSystemContextMenu") {
                                this.native_context_menu(window, cx);
                                cx.stop_propagation();
                            }
                        }),
                    )
                    .map(|area| Self::file_drop_area(area, None, cx))
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::begin_marquee))
                    .on_mouse_move(cx.listener(|this, event, _, cx| this.update_marquee(event, cx)))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| this.end_marquee(window, cx)),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| this.end_marquee(window, cx)),
                    )
                    .role(accesskit::Role::ListBox)
                    .aria_label(self.t("文件列表", "Files"))
                    .key_context("FilePane")
                    .when(self.tab().visible_browsers().len() > 1, |d| {
                        d.key_context("FilePane DualPane")
                    })
                    .track_focus(&self.focus)
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .on_key_down(cx.listener(Self::handle_file_key_down))
                    .on_action(
                        cx.listener(|this, _: &crate::app::FocusOtherPane, window, cx| {
                            this.cycle_pane(false, window, cx);
                        }),
                    )
                    .on_action(cx.listener(
                        |this, _: &crate::app::FocusPreviousPane, window, cx| {
                            this.cycle_pane(true, window, cx);
                        },
                    ))
                    .child(body)
                    .child(self.file_viewport(cx))
                    .when_some(self.pointer.marquee.as_ref(), |d, m| {
                        d.child(
                            div()
                                .absolute()
                                .left(m.bounds().left() - self.pointer.viewport.borrow().left())
                                .top(m.bounds().top() - self.pointer.viewport.borrow().top())
                                .w(m.bounds().size.width)
                                .h(m.bounds().size.height)
                                .bg(theme::tokens().selected_bg.opacity(0.35))
                                .border_1()
                                .border_color(color(ColorRole::PRIMARY)),
                        )
                    }),
            )
            .into_any_element();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .children(self.render_category_filter(cx))
            .child(files)
            .into_any_element()
    }

    fn empty_state(&self, pane_index: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pane = &self.tab().panes[pane_index];
        if pane.access_denied
            && let aether_core::Location::Local(path) = &pane.location
        {
            return Some(self.render_file_access_help(pane_index, path.clone(), cx));
        }
        let (symbol, title, detail) = match &pane.loading {
            LoadState::Loading if pane.projected.indices.is_empty() => (
                "progress_activity",
                self.t("正在读取文件", "Loading files").to_string(),
                self.t("稍候即可开始浏览", "Your files will appear here")
                    .to_string(),
            ),
            LoadState::Failed(error) => (
                "folder_off",
                self.t("无法打开这个位置", "Cannot open this location")
                    .to_string(),
                error.clone(),
            ),
            _ if pane.projected.indices.is_empty() && pane.category_filter.is_some() => (
                "filter_alt_off",
                self.t("此类型下没有匹配项", "No matches for this type"),
                self.t(
                    "已从根目录查找；可切换类型、清空名称搜索，或刷新重新查找。",
                    "Searched from the root. Try another type, clear the name search, or refresh.",
                ),
            ),
            _ if pane.projected.indices.is_empty()
                && !self.tab().browser_for(pane_index).query.is_empty() =>
            {
                (
                    "search_off",
                    self.t("没有匹配的文件", "No matching files").to_string(),
                    self.t(
                        "试试其他名称，或清空搜索",
                        "Try another name or clear the search",
                    )
                    .to_string(),
                )
            }
            _ if pane.projected.indices.is_empty() => {
                (
                    "folder_open",
                    self.t("这里还没有文件", "Nothing here yet").to_string(),
                    if matches!(
                        pane.location,
                        aether_core::Location::Collection(aether_core::CollectionId::Favorites)
                    ) {
                        self.t(
                            "在文件菜单中添加收藏，常用文件就能随手找到",
                            "Add files to Favorites from the file menu",
                        )
                        .to_string()
                    } else if let aether_core::Location::Snapshot(folder) = &pane.location {
                        if folder.children().len() > 0 {
                            self.t("此目录只有隐藏项，可在显示选项中查看。", "Only hidden items are present. Turn on Show hidden files to see them.")
                        } else {
                            self.t(
                                "快照中此目录为空。",
                                "This folder is empty in the snapshot.",
                            )
                        }
                    } else if !matches!(pane.location, aether_core::Location::Local(_)) {
                        self.t(
                            "此位置暂时没有可显示的项目。",
                            "This location has no items to show.",
                        )
                    } else {
                        self.t(
                            "拖入文件，或新建一个文件夹",
                            "Drop files here, or create a folder",
                        )
                        .to_string()
                    },
                )
            }
            _ => return None,
        };
        let defaults = aether_core::skin_plugins::default_package()
            .contributes
            .skin
            .views
            .as_ref()
            .expect("default states");
        let select = |v: &aether_core::skin_plugins::views::Views| match pane.loading {
            LoadState::Loading => v.loading.clone(),
            LoadState::Failed(_) => v.error.clone(),
            _ => v.empty.clone(),
        };
        let template = self
            .appearance
            .skin
            .views
            .as_ref()
            .and_then(select)
            .or_else(|| select(defaults))
            .expect("default state template");
        use aether_core::skin_plugins::templates::Field;
        // 多行布局中一个窗格可能只有一百点高。先留出操作位置，折叠装饰和过长路径。
        let bounds = self.pointer.panes.borrow().get(&pane_index).copied();
        let compact = bounds.filter(|b| b.size.height < px(268.));
        let brief = compact.is_some_and(|b| b.size.height < px(110.));
        let visible_detail = if compact.is_some() {
            detail.lines().next().unwrap_or_default().to_owned()
        } else {
            detail.clone()
        };
        let id = format!("state-{pane_index}");
        let body = super::skin_templates::Canvas {
            state: Default::default(),
            tokens: theme::tokens(),
            // 只压缩模板留白，标题和说明仍使用可读字号。
            scale: if compact.is_some() {
                0.4
            } else {
                self.file_zoom_factor_for(pane_index)
            },
            id: &id,
        }
        .draw(&template, |field, size, _| {
            Some(match field {
                Field::Icon if compact.is_some() => return None,
                Field::Icon => div()
                    .size(px(84.))
                    .rounded(px(28.))
                    .bg(color(ColorRole::SECONDARY_CONTAINER))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(if matches!(pane.loading, LoadState::Loading) {
                        super::expressive::loading_mark(
                            ("loading-directory", pane_index),
                            self.t("正在读取文件", "Loading files"),
                        )
                        .into_any_element()
                    } else {
                        icon(symbol)
                            .size(px(f32::from(size.unwrap_or(40))))
                            .color(color(ColorRole::ON_SECONDARY_CONTAINER))
                            .into_any_element()
                    })
                    .into_any_element(),
                Field::Title => div()
                    .text_size(theme::text_size(f32::from(size.unwrap_or(22))))
                    .when_some(compact, |d, b| {
                        d.max_w((b.size.width - px(16.)).max(px(1.)))
                            .truncate()
                            .text_size(theme::text_size(14.))
                    })
                    .font_weight(theme::font_weight(FontWeight::MEDIUM))
                    .child(title.clone())
                    .into_any_element(),
                Field::Detail if brief => return None,
                Field::Detail => div()
                    .max_w(px(400.))
                    .when_some(compact, |d, b| {
                        d.max_w((b.size.width - px(16.)).max(px(1.))).truncate()
                    })
                    .text_center()
                    .text_size(theme::text_size(f32::from(size.unwrap_or(13))))
                    .text_color(theme::tokens().secondary)
                    .child(visible_detail.clone())
                    .into_any_element(),
                _ => return None,
            })
        });
        Some(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_4()
                .p_8()
                .when(compact.is_some(), |d| d.min_h_0().min_w_0().p_1().gap_1())
                .id(("directory-state", pane_index))
                .when(compact.is_some(), |d| {
                    d.tooltip(move |window, cx| {
                        gpui_kit::component::tooltip::Tooltip::new(detail.clone()).build(window, cx)
                    })
                })
                .child(body)
                .when(matches!(pane.loading, LoadState::Ready), |d| {
                    let searching = !self.tab().browser_for(pane_index).query.is_empty();
                    if !searching
                        && (pane.category_filter.is_some()
                            || !matches!(pane.location, aether_core::Location::Local(_)))
                    {
                        return d;
                    }
                    d.child(
                        MaterialButton::new(("empty-action", pane_index))
                            .variant(ButtonVariant::Tonal)
                            .when(compact.is_some(), |button| {
                                button.button_size(ButtonSize::Small)
                            })
                            .icon(icon(if searching {
                                "close"
                            } else {
                                "create_new_folder"
                            }))
                            .child(if searching {
                                self.t("清空搜索", "Clear search")
                            } else {
                                self.t("新建文件夹", "New folder")
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.activate_file_pane(pane_index, window, cx);
                                if searching {
                                    this.clear_directory_search(window, cx);
                                } else {
                                    this.run_file_action(
                                        crate::views::file_actions::FileAction::NewFolder,
                                        window,
                                        cx,
                                    );
                                }
                            }))
                            .map(|button| {
                                crate::ui_test::probe(("empty-action", pane_index), button)
                            }),
                    )
                })
                .when(matches!(pane.loading, LoadState::Failed(_)), |d| {
                    d.child(
                        MaterialButton::new(("retry-directory", pane_index))
                            .variant(ButtonVariant::Tonal)
                            .when(compact.is_some(), |button| {
                                button.button_size(ButtonSize::Small)
                            })
                            .icon(icon("refresh"))
                            .child(self.t("重试", "Try again"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.activate_file_pane(pane_index, window, cx);
                                this.load_pane(pane_index, cx);
                                this.focus.focus(window, cx);
                            }))
                            .map(|button| {
                                crate::ui_test::probe(("retry-directory", pane_index), button)
                            }),
                    )
                })
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::file_content_opacity;

    #[test]
    fn hidden_entries_dim_only_when_unselected() {
        for name in [".agents", ".github", ".gitignore", ".隐藏"] {
            assert!(file_content_opacity(name, false) < 1.);
            assert_eq!(file_content_opacity(name, true), 1.);
        }
        for name in ["assets", "bun.lock", "工作记录.md"] {
            assert_eq!(file_content_opacity(name, false), 1.);
        }
    }
}
