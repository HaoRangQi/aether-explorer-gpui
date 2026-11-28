use crate::{
    app::Explorer,
    state::{
        LoadState, ViewMode,
        projection::{Row, format_date, format_relative_date, format_size, kind_label},
    },
    theme,
    views::{
        icon,
        interaction::{DragBadge, FileDrag},
        scrollbars::{self, GUTTER, SCROLL_AREA},
    },
};
use aether_core::FileEntry;
use gpui_kit::base::Scrollbar;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
mod grid;

const MODIFIED_WIDTH: f32 = 224.;

impl Explorer {
    pub fn row_pitch(&self) -> f32 {
        if self.tab().mode == ViewMode::Columns {
            return self.settings.number("columnHeight") as f32;
        }
        match self.settings.string("listDensity") {
            "relaxed" => 56.,
            "compact" => 36.,
            "ultra" => 28.,
            _ => 40.,
        }
    }
    pub fn grid_geometry(&self) -> (f32, f32) {
        let media = !self.settings.bool("mediaGridLinked")
            && self.tab().pane().projected.indices.iter().any(|index| {
                matches!(
                    kind_label(&self.tab().pane().entries[*index]).as_str(),
                    "图片" | "视频"
                )
            });
        if media {
            (
                self.settings.number("mediaGridWidth").max(100.) as f32,
                self.settings.number("mediaGridHeight").max(100.) as f32,
            )
        } else {
            (
                self.settings.number("gridWidth").max(100.) as f32,
                self.settings.number("gridHeight").max(100.) as f32,
            )
        }
    }
    pub fn render_files(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.pointer.rows.borrow_mut().clear();
        let mode = self.tab().mode;
        let context_owner = cx.entity().downgrade();
        let body = match mode {
            ViewMode::List => self.render_list(self.tab().active_pane, cx),
            ViewMode::Grid => self.render_grid(window, cx),
            ViewMode::Columns => div()
                .relative()
                .group(SCROLL_AREA)
                .size_full()
                .child(
                    div()
                        .id("miller-columns")
                        .flex()
                        .size_full()
                        .overflow_x_scroll()
                        .pb(px(GUTTER))
                        .track_scroll(&self.assets.columns_scroll)
                        .children((0..self.tab().panes.len()).map(|index| {
                            div()
                                .w(px(self.settings.number("columnWidth") as f32))
                                .h_full()
                                .flex_shrink_0()
                                .border_r_1()
                                .border_color(color(ColorRole::OUTLINE_VARIANT))
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .h(px(36.))
                                        .px_3()
                                        .flex()
                                        .items_center()
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(crate::state::location_title(
                                            &self.tab().panes[index].location,
                                        )),
                                )
                                .child(self.render_list(index, cx))
                        })),
                )
                .child(scrollbars::on_hover(
                    Scrollbar::horizontal(&self.assets.columns_scroll).id("columns-scrollbar"),
                ))
                .into_any_element(),
        };
        div()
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
                            MaterialContextMenu::new("files-context-menu", move |_, cx| {
                                context_owner
                                    .update(cx, |this, cx| this.build_context_menu(cx))
                                    .unwrap_or_else(|_| MaterialMenu::new("closed-context"))
                            })
                            .trigger(&self.focus),
                        )
                    })
                    .capture_any_mouse_down(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        if event.button == MouseButton::Right
                            && !this
                                .pointer
                                .rows
                                .borrow()
                                .values()
                                .any(|bounds| bounds.contains(&event.position))
                        {
                            // Clear before the Material context-menu trigger consumes the bubble event.
                            this.tab_mut().pane_mut().selection.clear();
                            this.refresh_sidebar_tags(cx);
                            cx.notify();
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _, window, cx| {
                            if this.settings.bool("useSystemContextMenu") {
                                this.native_context_menu(window, cx);
                                cx.stop_propagation();
                            }
                        }),
                    )
                    .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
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
                    .on_drop(cx.listener(|this, drag: &FileDrag, window, cx| {
                        this.receive_file_drop(drag, None, window, cx)
                    }))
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
                    .track_focus(&self.focus)
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .on_key_down(cx.listener(Self::handle_file_key_down))
                    .child(body)
                    .child({
                        let viewport = self.pointer.viewport.clone();
                        let owner = cx.entity_id();
                        canvas(
                            move |bounds, _, cx| {
                                let resized = viewport.borrow().size != bounds.size;
                                *viewport.borrow_mut() = bounds;
                                if resized {
                                    cx.notify(owner);
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full()
                    })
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
            .when(self.show_preview, |d| {
                d.child(self.render_preview(window, cx))
            })
            .into_any_element()
    }
    fn empty_state(&self, pane_index: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pane = &self.tab().panes[pane_index];
        let (symbol, title, detail) = match &pane.loading {
            LoadState::Loading if pane.entries.is_empty() => (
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
            _ if pane.projected.indices.is_empty() && !self.tab().query.is_empty() => (
                "search_off",
                self.t("没有匹配的文件", "No matching files").to_string(),
                self.t(
                    "试试其他名称，或清空搜索",
                    "Try another name or clear the search",
                )
                .to_string(),
            ),
            _ if pane.projected.indices.is_empty() => (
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
                } else {
                    self.t(
                        "拖入文件，或新建一个文件夹",
                        "Drop files here, or create a folder",
                    )
                    .to_string()
                },
            ),
            _ => return None,
        };
        Some(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_4()
                .p_8()
                .child(
                    div()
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
                                .size(px(40.))
                                .color(color(ColorRole::ON_SECONDARY_CONTAINER))
                                .into_any_element()
                        }),
                )
                .child(
                    div()
                        .text_size(px(22.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                )
                .child(
                    div()
                        .max_w(px(400.))
                        .text_center()
                        .text_size(px(13.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(detail),
                )
                .when(matches!(pane.loading, LoadState::Failed(_)), |d| {
                    d.child(
                        MaterialButton::new("retry-directory")
                            .variant(ButtonVariant::Tonal)
                            .icon(icon("refresh"))
                            .child(self.t("重试", "Try again"))
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.load_pane(pane_index, cx)),
                            ),
                    )
                })
                .into_any_element(),
        )
    }
    fn render_list(&mut self, pane_index: usize, cx: &mut Context<Self>) -> AnyElement {
        if let Some(empty) = self.empty_state(pane_index, cx) {
            return empty;
        }
        let rows = self.tab().panes[pane_index].projected.rows.len();
        let weak = cx.entity().downgrade();
        let columns = self.tab().mode == ViewMode::Columns;
        let mode = self.tab().mode;
        let pitch = self.row_pitch();
        self.tab_mut().panes[pane_index].prepare_scroll(mode, 1, pitch);
        let table = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .when(!columns, |d| d.w_full().h_full().min_w(px(640.)))
            .when(!columns, |d| {
                d.child(
                    div()
                        .h(px(34.))
                        .flex_shrink_0()
                        .px_5()
                        .flex()
                        .items_center()
                        .gap_4()
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .border_b_1()
                        .border_color(color(ColorRole::OUTLINE_VARIANT))
                        .child(div().flex_1().child(self.t("名称", "NAME")))
                        .child(
                            div()
                                .w(px(MODIFIED_WIDTH))
                                .flex_shrink_0()
                                .child(self.t("修改日期", "MODIFIED")),
                        )
                        .child(
                            div()
                                .w(px(70.))
                                .flex_shrink_0()
                                .text_right()
                                .child(self.t("大小", "SIZE")),
                        )
                        .child(
                            div()
                                .w(px(90.))
                                .flex_shrink_0()
                                .child(self.t("类型", "KIND")),
                        ),
                )
            })
            .child(
                div()
                    .relative()
                    .group(SCROLL_AREA)
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .when(columns, |d| d.pr(px(GUTTER)))
                    .child(
                        uniform_list(("entries", pane_index), rows, move |range, _, cx| {
                            weak.update(cx, |this, cx| {
                                range
                                    .map(|row| this.render_file_row(pane_index, row, cx))
                                    .collect()
                            })
                            .unwrap_or_default()
                        })
                        .flex_1()
                        .min_h_0()
                        .track_scroll(&self.tab().panes[pane_index].scroll),
                    )
                    .when(columns, |d| {
                        d.child(scrollbars::on_hover(
                            Scrollbar::vertical(&self.tab().panes[pane_index].scroll)
                                .id(("files-scrollbar", pane_index))
                                .viewport_from_layout(),
                        ))
                    }),
            );
        if columns {
            return table.into_any_element();
        }
        div()
            .relative()
            .group(SCROLL_AREA)
            .flex_1()
            .min_h_0()
            .child(
                div().size_full().pr(px(GUTTER)).pb(px(GUTTER)).child(
                    div()
                        .id("file-table-horizontal")
                        .size_full()
                        .overflow_x_scroll()
                        .track_scroll(&self.assets.table_scroll)
                        .child(table),
                ),
            )
            .child(
                div()
                    .absolute()
                    .top(px(34.))
                    .bottom(px(GUTTER))
                    .left_0()
                    .right_0()
                    .child(scrollbars::on_hover(
                        Scrollbar::vertical(&self.tab().panes[pane_index].scroll)
                            .id("table-vertical-scrollbar")
                            .viewport_from_layout(),
                    )),
            )
            .child(scrollbars::on_hover(
                Scrollbar::horizontal(&self.assets.table_scroll)
                    .id("table-horizontal-scrollbar")
                    .viewport_from_layout(),
            ))
            .into_any_element()
    }
    fn render_file_row(
        &mut self,
        pane_index: usize,
        row: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pane = &self.tab().panes[pane_index];
        let pitch = self.row_pitch();
        let Some(item) = pane.projected.rows.get(row) else {
            return div().h(px(pitch)).into_any_element();
        };
        let index = match item {
            Row::Header(title) => {
                return div()
                    .w_full()
                    .h(px(pitch))
                    .px_5()
                    .flex()
                    .items_center()
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title.clone())
                    .into_any_element();
            }
            Row::Entry(index) => *index,
        };
        let entry = pane.entries[index].clone();
        let alternate = self.settings.bool("alternatingFileRows")
            && pane
                .projected
                .alternating_rows
                .get(row)
                .copied()
                .unwrap_or(false);
        let selected = pane.selection.selected.contains(&entry.key);
        // All Miller columns share one keyboard owner. Retained parent selections
        // stay selected, while only the active pane advertises its active item.
        let focused = pane_index == self.tab().active_pane
            && pane.selection.focused.as_ref() == Some(&entry.key);
        let key = entry.key.clone();
        let right_key = key.clone();
        let activation = entry.clone();
        let columns = self.tab().mode == ViewMode::Columns;
        let drag = self.drag_files(&entry, cx);
        let target = entry.is_dir.then(|| entry.path.clone());
        let rows = self.pointer.rows.clone();
        let row_key = entry.key.clone();
        div()
            .id(SharedString::from(format!(
                "file-row-{}-{}",
                pane.id,
                entry.key.0.stable_key()
            )))
            .w_full()
            .relative()
            .role(accesskit::Role::ListBoxOption)
            .aria_label(entry.display_name.clone())
            .aria_selected(selected)
            .when(focused, |d| d.aria_active_descendant())
            .on_drag(drag, |drag, _, _, cx| {
                cx.new(|_| DragBadge(format!("{} items", drag.entries.len())))
            })
            .external_drag_payload(|drag: &FileDrag, _, _| {
                Some(ExternalDragPayload::Files(FileDragPaths::new(
                    drag.entries.iter().map(|e| (e.path.clone(), e.is_dir)),
                )))
            })
            .when_some(target, |d, target| {
                d.on_drop(cx.listener(move |this, drag: &FileDrag, window, cx| {
                    this.receive_file_drop(drag, Some(target.clone()), window, cx)
                }))
            })
            .child(
                canvas(
                    move |bounds, _, _| {
                        rows.borrow_mut().insert(row_key, bounds);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .h(px(if columns {
                self.settings.number("columnHeight") as f32
            } else {
                pitch
            }))
            .px_5()
            .flex()
            .items_center()
            .gap_4()
            .rounded(px(12.))
            .cursor_pointer()
            .border_1()
            .border_color(if focused {
                color(ColorRole::PRIMARY)
            } else {
                gpui_kit::rgba(0)
            })
            .bg(if selected {
                theme::tokens().selected_bg
            } else if alternate {
                color(ColorRole::SURFACE_CONTAINER_LOW)
            } else {
                theme::tokens().panel
            })
            .hover(|s| {
                s.bg(theme::tokens().hover_bg)
                    .text_color(theme::tokens().hover_fg)
            })
            .text_color(if selected {
                theme::tokens().selected_fg
            } else {
                theme::tokens().text
            })
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                    if !this.tab().panes[pane_index]
                        .selection
                        .selected
                        .contains(&right_key)
                    {
                        this.select_entry(pane_index, right_key.clone(), false, false, window, cx);
                    }
                    this.refresh_sidebar_tags(cx);
                    if this.settings.bool("useSystemContextMenu") {
                        cx.stop_propagation();
                        this.native_context_menu(window, cx);
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    this.select_entry(
                        pane_index,
                        key.clone(),
                        event.modifiers.platform,
                        event.modifiers.shift,
                        window,
                        cx,
                    )
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() == 2 || (columns && activation.is_dir) {
                    this.activate_entry(pane_index, activation.clone(), window, cx);
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .flex_1()
                    .min_w_0()
                    .child(self.thumbnail_element(&entry, if pitch < 36. { 18. } else { 24. }, cx))
                    .child(
                        div()
                            .text_size(px(13.))
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(entry.display_name.clone()),
                    ),
            )
            .when(!columns, |d| {
                d.child(
                    div()
                        .w(px(MODIFIED_WIDTH))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(px(11.))
                        .line_height(px(13.))
                        .text_color(theme::tokens().secondary)
                        .whitespace_nowrap()
                        .child(format_date(entry.modified))
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(10.))
                                .line_height(px(11.))
                                .whitespace_nowrap()
                                .text_color(theme::tokens().secondary.opacity(0.75))
                                .child(format_relative_date(
                                    entry.modified,
                                    crate::i18n::current_language()
                                        == crate::i18n::Language::English,
                                )),
                        ),
                )
                .child(
                    div()
                        .w(px(70.))
                        .flex_shrink_0()
                        .text_size(px(12.))
                        .text_right()
                        .child(format_size(entry.size_bytes)),
                )
                .child(
                    div()
                        .w(px(90.))
                        .flex_shrink_0()
                        .text_size(px(12.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(kind_label(&entry)),
                )
            })
            .when(columns && entry.is_dir, |d| {
                d.child(icon("chevron_right").size(px(16.)))
            })
            .into_any_element()
    }
}
