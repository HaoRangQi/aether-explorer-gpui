use super::*;
use crate::state::list_columns::{Column, ColumnResize};
use crate::state::list_tree::Line;
use gpui_kit::base::{Checkbox, CheckboxState, HandleEdge, ResizeHandleState, resize_handle};
use std::rc::Rc;
mod tree;

impl Explorer {
    pub(super) fn render_list(&mut self, pane_index: usize, cx: &mut Context<Self>) -> AnyElement {
        self.sync_tree(pane_index, cx);
        if let Some(empty) = self.empty_state(pane_index, cx) {
            return empty;
        }
        let rows = self.tab().panes[pane_index].list_len();
        let weak = cx.entity().downgrade();
        let mode = self.tab().mode_for(pane_index);
        let columns = mode == ViewMode::Columns;
        let pitch = self.row_pitch_for(pane_index);
        let zoom = self.file_zoom_factor_for(pane_index);
        let header_height = (40. * zoom).max(f32::from(theme::text_size(14. * zoom.max(1.))) + 18.);
        let visible = Column::visible(&self.settings);
        let table_width = visible
            .iter()
            .map(|column| self.list_column_width(*column) * zoom)
            .sum::<f32>()
            + 24. * zoom
            + if self.settings.bool("listCheckboxes") {
                36. * zoom
            } else {
                0.
            };
        let list_scroll_area = format!(
            "column-list-scroll-area-{}",
            self.tab().panes[pane_index].id
        );
        self.tab_mut().panes[pane_index].prepare_scroll(mode, 1, pitch);
        let table = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            // 纵向列表先处理滚轮，再阻止外层横向容器复用同一事件。
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .when(!columns, |d| {
                d.w(px(table_width)).min_w_full().h_full().flex_shrink_0()
            })
            .when(!columns || self.settings.bool("listCheckboxes"), |d| {
                d.child(self.render_list_header(pane_index, columns, header_height, cx))
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .when(columns, |d| d.pr(px(GUTTER)))
                    .child(
                        uniform_list(("entries", pane_index), rows, move |range, _, cx| {
                            weak.update(cx, |this, cx| {
                                this.probe_tree(pane_index, range.clone(), cx);
                                range
                                    .map(|row| this.render_file_row(pane_index, row, cx))
                                    .collect()
                            })
                            .unwrap_or_default()
                        })
                        .flex_1()
                        .min_h_0()
                        .map(|mut list| {
                            list.style().restrict_scroll_to_axis = Some(true);
                            list
                        })
                        .track_scroll(&self.tab().panes[pane_index].scroll),
                    )
                    .when(columns, |d| {
                        d.child(scrollbars::on_hover(
                            Scrollbar::vertical(&self.tab().panes[pane_index].scroll)
                                .id(("files-scrollbar", pane_index))
                                .viewport_from_layout(),
                            list_scroll_area,
                        ))
                    }),
            );
        if columns {
            return table.into_any_element();
        }
        let table_scroll_area =
            format!("file-table-scroll-area-{}", self.tab().panes[pane_index].id);
        let table_scroll = self.tab().browsers[self.tab().panes[pane_index].browser_index]
            .table_scroll
            .clone();
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                div().size_full().pr(px(GUTTER)).pb(px(GUTTER)).child(
                    div()
                        .id(("file-table-horizontal", pane_index))
                        .size_full()
                        .overflow_x_scroll()
                        .track_scroll(&table_scroll)
                        .child(table),
                ),
            )
            .child(
                div()
                    .absolute()
                    .top(px(header_height))
                    .bottom(px(GUTTER))
                    .left_0()
                    .right_0()
                    .child(scrollbars::on_hover(
                        Scrollbar::vertical(&self.tab().panes[pane_index].scroll)
                            .id(("table-vertical-scrollbar", pane_index))
                            .viewport_from_layout(),
                        table_scroll_area.clone(),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .right(px(GUTTER))
                    .child(scrollbars::horizontal_on_hover(
                        &table_scroll,
                        ("table-horizontal-scrollbar", pane_index),
                        table_scroll_area,
                    )),
            )
            .into_any_element()
    }

    fn list_column_width(&self, column: Column) -> f32 {
        self.assets
            .list_column_resize
            .filter(|resize| resize.column == column)
            .map_or_else(
                || column.width(&self.settings),
                |resize| resize.preview_width,
            )
    }

    pub(super) fn file_checkbox(
        &self,
        pane_index: usize,
        key: Option<aether_core::EntryKey>,
        state: CheckboxState,
        label: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pane_id = self.tab().panes[pane_index].id;
        let id = key.as_ref().map_or_else(
            || format!("file-check-all-{pane_id}"),
            |key| format!("file-check-{pane_id}-{}", key.0.stable_key()),
        );
        let zoom = self.file_zoom_factor_for(pane_index);
        let box_size = (18. * zoom).max(18.);
        let selected = state != CheckboxState::Unchecked;
        let weak = cx.entity().downgrade();
        crate::ui_test::probe(
            id.clone(),
            Checkbox::new(id)
                .state(state)
                .accessibility_label(label)
                .tab_stop(false)
                .w(px(36. * zoom))
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_change(move |state, event, window, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.activate_file_pane(pane_index, window, cx);
                        let pane = &mut this.tab_mut().panes[pane_index];
                        pane.tree.focus = None;
                        if let Some(key) = &key {
                            if event.modifiers().shift {
                                pane.selection.click(
                                    key.clone(),
                                    &pane.projected.keys,
                                    event.modifiers().platform,
                                    true,
                                );
                            } else {
                                if state == CheckboxState::Checked {
                                    pane.selection.selected_mut().insert(key.clone());
                                } else {
                                    pane.selection.selected_mut().remove(key);
                                }
                                pane.selection.focused = Some(key.clone());
                                pane.selection.anchor = Some(key.clone());
                            }
                        } else if state == CheckboxState::Checked {
                            pane.selection.all(&pane.projected.keys);
                        } else {
                            pane.selection.clear();
                        }
                        this.refresh_sidebar_tags(cx);
                        this.load_preview(window, cx);
                        cx.stop_propagation();
                        cx.notify();
                    });
                })
                .child(
                    div()
                        .size(px(box_size))
                        .rounded(px(4.))
                        .border_1()
                        .border_color(if selected {
                            color(ColorRole::PRIMARY)
                        } else {
                            color(ColorRole::OUTLINE)
                        })
                        .when(selected, |indicator| {
                            indicator.bg(color(ColorRole::PRIMARY))
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(selected, |indicator| {
                            indicator.child(
                                icon(if state == CheckboxState::Indeterminate {
                                    "remove"
                                } else {
                                    "check"
                                })
                                .size(px(box_size - 2.))
                                .color(color(ColorRole::ON_PRIMARY)),
                            )
                        }),
                ),
        )
    }

    fn render_list_header(
        &mut self,
        pane_index: usize,
        miller: bool,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let zoom = self.file_zoom_factor_for(pane_index);
        let mut header = div()
            .h(px(height))
            .flex_shrink_0()
            .px(px(12. * zoom))
            .flex()
            .items_center()
            .text_size(theme::text_size(14. * zoom.max(1.)))
            .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
            .text_color(theme::tokens().text)
            .bg(self.panel_overlay(color(ColorRole::SURFACE_CONTAINER_LOW)))
            .border_b_1()
            .border_color(color(ColorRole::OUTLINE_VARIANT).opacity(0.3));
        if self.settings.bool("listCheckboxes") {
            let pane = &self.tab().panes[pane_index];
            let keys = &pane.projected.keys;
            // 提交投影时已剔除不可见选择。流式读入或恢复标签时，仍须核对已到达的项。
            let selected = if pane.selection.selected.is_empty() {
                0
            } else if pane.loading == LoadState::Ready {
                pane.selection.selected.len()
            } else {
                keys.iter()
                    .filter(|key| pane.selection.selected.contains(key))
                    .count()
            };
            let checkbox = if selected == 0 {
                CheckboxState::Unchecked
            } else if selected == keys.len() {
                CheckboxState::Checked
            } else {
                CheckboxState::Indeterminate
            };
            header = header.child(self.file_checkbox(
                pane_index,
                None,
                checkbox,
                self.t("选择当前目录全部文件", "Select all files in this folder"),
                cx,
            ));
        }
        if miller {
            return header.child(self.t("名称", "Name")).into_any_element();
        }
        let visible = Column::visible(&self.settings);
        for (index, column) in visible.iter().copied().enumerate() {
            let width = self.list_column_width(column);
            let last_column = index + 1 == visible.len();
            let (zh, en) = column.label();
            let sorted = column.sort() == Some(self.tab().browser_for(pane_index).sort);
            let resize = resize_handle::<(), DragBadge>(
                format!("list-resize-{pane_index}-{}", column.id()),
                Axis::Horizontal,
            )
            .inside(HandleEdge::Trailing)
            .with_appearance(Rc::new(move |handle, _, _| {
                let stroke = match handle.state() {
                    ResizeHandleState::Pressed | ResizeHandleState::Dragging => {
                        color(ColorRole::PRIMARY).opacity(0.45)
                    }
                    ResizeHandleState::Hovered => color(ColorRole::OUTLINE_VARIANT).opacity(0.55),
                    // 末列后的余宽与该列连成一体，避免常态边线画出一列空白。
                    ResizeHandleState::Idle if last_column => gpui_kit::rgba(0),
                    ResizeHandleState::Idle => color(ColorRole::OUTLINE_VARIANT).opacity(0.25),
                };
                Some(
                    div()
                        .flex_none()
                        .w(px(1.))
                        .h_full()
                        .bg(stroke)
                        .into_any_element(),
                )
            }))
            .on_click(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.activate_file_pane(pane_index, window, cx);
                    this.assets.list_column_resize = Some(ColumnResize {
                        column,
                        start_x: f32::from(event.position.x),
                        initial_width: width,
                        preview_width: width,
                        scale: zoom,
                    });
                    this.pointer.marquee = None;
                    this.focus.focus(window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .map(|handle| {
                crate::ui_test::probe(format!("list-resize-{pane_index}-{}", column.id()), handle)
            });
            let cell = div()
                .id(format!("list-heading-{pane_index}-{}", column.id()))
                .relative()
                .w(px(width * zoom))
                .h_full()
                .flex_shrink_0()
                .px(px(10. * zoom))
                .flex()
                .items_center()
                .gap_1()
                .on_drag(column, move |_, _, _, cx| {
                    cx.new(|_| DragBadge(crate::i18n::text(zh, en)))
                })
                .drag_over::<Column>(|style, _, _, _| {
                    style.bg(color(ColorRole::SECONDARY_CONTAINER))
                })
                .on_drop(cx.listener(move |this, source: &Column, _, cx| {
                    this.reorder_list_column(*source, column, cx)
                }))
                .when(column == Column::Size, |cell| cell.justify_end())
                .when_some(column.sort(), |cell, sort| {
                    cell.cursor_pointer()
                        .hover(|style| style.bg(theme::tokens().hover_bg))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.activate_file_pane(pane_index, window, cx);
                            this.cycle_sort(sort, cx);
                            cx.stop_propagation();
                        }))
                })
                .child(div().min_w_0().truncate().child(self.t(zh, en)))
                .when(column.sort().is_some(), |cell| {
                    cell.child(
                        icon(if !sorted {
                            "unfold_more"
                        } else if self.tab().browser_for(pane_index).descending {
                            "arrow_downward"
                        } else {
                            "arrow_upward"
                        })
                        .size(px(14.))
                        .color(if sorted {
                            color(ColorRole::PRIMARY)
                        } else {
                            color(ColorRole::ON_SURFACE_VARIANT)
                        }),
                    )
                })
                .child(resize);
            header = header.child(crate::ui_test::probe(
                format!("list-heading-{pane_index}-{}", column.id()),
                cell,
            ));
        }
        header.into_any_element()
    }
    fn render_file_row(
        &mut self,
        pane_index: usize,
        row: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pane = &self.tab().panes[pane_index];
        let pitch = self.row_pitch_for(pane_index);
        let zoom = self.file_zoom_factor_for(pane_index);
        let metadata_zoom = zoom.max(1.);
        let row = match pane.line(row) {
            Some(Line::Root(i)) => i,
            Some(Line::Child {
                entries,
                index,
                depth,
                ..
            }) => {
                return self.render_tree_child(pane_index, entries[index].clone(), depth, cx);
            }
            Some(Line::Status(folder, notice, depth)) => {
                return self.render_tree_notice(pane_index, folder.clone(), notice, depth, cx);
            }
            None => return div().h(px(pitch)).into_any_element(),
        };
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
                    .bg(self.panel_overlay(color(ColorRole::SURFACE_CONTAINER_LOW)))
                    .text_size(theme::text_size(12. * metadata_zoom))
                    .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                    .child(title.clone())
                    .into_any_element();
            }
            Row::Entry(index) => *index,
        };
        let entry = pane.entries[index].clone();
        let alternate = self.settings.bool("alternatingFileRows")
            && !theme::exact_palette_colors(&self.settings)
            && pane
                .projected
                .alternating_rows
                .get(row)
                .copied()
                .unwrap_or(false);
        let selected = pane.selection.selected.contains(&entry.key);
        // All Miller columns share one keyboard owner. Retained parent selections
        // stay selected, while only the active pane advertises its active item.
        let focused = pane_index == self.tab().active_pane()
            && pane.tree.focus.as_ref().or(pane.selection.focused.as_ref()) == Some(&entry.key);
        let key = entry.key.clone();
        let directory = entry.is_dir;
        let right_key = key.clone();
        let activation = entry.clone();
        let miller = self.tab().mode_for(pane_index) == ViewMode::Columns;
        let drag = self.drag_files(pane_index, &entry, cx);
        let target = entry.is_dir.then(|| entry.path.clone());
        let rows = self.pointer.rows.clone();
        let pane_id = pane.id;
        let row_key = (pane_id, entry.key.clone());
        let columns = if miller {
            vec![Column::Name]
        } else {
            Column::visible(&self.settings)
        };
        if directory && columns.contains(&Column::Size) {
            self.estimate_visible_folder(pane_index, index, cx);
        }
        let mut cells = Vec::new();
        if self.settings.bool("listCheckboxes") {
            cells.push(self.file_checkbox(
                pane_index,
                Some(entry.key.clone()),
                if selected {
                    CheckboxState::Checked
                } else {
                    CheckboxState::Unchecked
                },
                format!("{} {}", self.t("选择", "Select"), entry.display_name),
                cx,
            ));
        }
        cells.extend(
            columns
                .into_iter()
                .map(|column| self.render_list_cell(pane_index, &entry, column, 0, cx)),
        );
        div()
            .id(SharedString::from(format!(
                "file-row-{}-{}",
                pane_id,
                entry.key.0.stable_key()
            )))
            .w_full()
            .relative()
            .role(accesskit::Role::ListBoxOption)
            .aria_label(entry.display_name.clone())
            .aria_selected(selected)
            .when(focused, |d| d.aria_active_descendant())
            .on_drag(drag, FileDrag::badge)
            .external_drag_payload(FileDrag::external)
            .when_some(target, |d, target| {
                d.on_drop(cx.listener(move |this, drag: &FileDrag, window, cx| {
                    this.activate_file_pane(pane_index, window, cx);
                    this.receive_file_drop(drag, Some(target.clone()), window, cx)
                }))
            })
            .child(
                canvas(
                    move |bounds, window, _| {
                        rows.borrow_mut()
                            .insert(row_key, bounds.intersect(&window.content_mask().bounds));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .h(px(pitch))
            .px(px(12. * zoom))
            .flex()
            .items_center()
            .text_size(theme::text_size((13. * zoom).max(13.)))
            .font_weight(theme::font_weight(FontWeight::NORMAL))
            .rounded(px(6.))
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
                // 隔行仅辅助横向阅读，不让表面角色变成高对比条纹。
                theme::tokens().text.opacity(0.035)
            } else {
                gpui_kit::rgba(0)
            })
            .hover(|s| {
                if selected {
                    s.bg(theme::tokens().selected_bg)
                        .text_color(theme::tokens().selected_fg)
                } else {
                    s.bg(theme::tokens().hover_bg)
                        .text_color(theme::tokens().hover_fg)
                }
            })
            .text_color(if selected {
                theme::tokens().selected_fg
            } else {
                theme::tokens().text
            })
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                    this.activate_file_pane(pane_index, window, cx);
                    this.pointer.context_target =
                        crate::views::file_actions::FileActionTarget::Selection;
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
                    this.press_file_entry(pane_index, key.clone(), directory, event, window, cx)
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if activation.is_dir
                    && this.click_directory(activation.key.0.clone(), event, window, cx)
                {
                    return;
                }
                if event.click_count() == 2 || (miller && activation.is_dir) {
                    this.activate_entry(pane_index, activation.clone(), window, cx);
                }
            }))
            .children(cells)
            .when(miller && entry.is_dir, |d| {
                d.child(icon("chevron_right").size(px(16. * zoom)))
            })
            .into_any_element()
    }

    fn render_list_cell(
        &mut self,
        pane_index: usize,
        entry: &FileEntry,
        column: Column,
        depth: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let miller = self.tab().mode_for(pane_index) == ViewMode::Columns;
        let zoom = self.file_zoom_factor_for(pane_index);
        let width = self.list_column_width(column) * zoom;
        let mut cell = div()
            .h_full()
            .min_w_0()
            .px(px(10. * zoom))
            .flex()
            .items_center()
            .gap(px(8. * zoom))
            .overflow_hidden()
            .when(miller, |cell| cell.flex_1())
            .when(!miller, |cell| cell.w(px(width)).flex_shrink_0());
        match column {
            Column::Name => {
                let tree = self.tab().tree_enabled(pane_index);
                if tree {
                    cell = cell
                        .gap(px(5. * zoom))
                        .child(self.tree_disclosure(pane_index, entry, depth, cx));
                }
                let icon_size = if !miller && self.settings.string("listDensity") == "ultra" {
                    18.
                } else {
                    24.
                };
                let selected = self.tab().panes[pane_index]
                    .selection
                    .selected
                    .contains(&entry.key);
                // 只淡化图标和名称，保留展开箭头、标签和勾选框的对比度。
                let name = div()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .gap(px(if tree { 5. } else { 8. } * zoom))
                    .opacity(file_content_opacity(&entry.display_name, selected))
                    .child(self.thumbnail_element(entry, (icon_size * zoom).max(16.), cx))
                    .child(div().min_w_0().truncate().child(entry.display_name.clone()));
                cell = cell.child(name).children(self.file_tag_marks(
                    &entry.key.0,
                    &format!("list-{}", self.tab().panes[pane_index].id),
                    zoom,
                ));
            }
            Column::Modified | Column::Created => {
                let date = if column == Column::Modified {
                    entry.modified
                } else {
                    entry.created
                };
                cell = cell.child(div().min_w_0().truncate().child(format_date(date)));
                if width >= (250. * zoom).max(f32::from(theme::text_size(190.))) {
                    cell = cell.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(theme::text_size(11. * zoom.max(1.)))
                            .text_color(
                                if self.tab().panes[pane_index]
                                    .selection
                                    .selected
                                    .contains(&entry.key)
                                {
                                    theme::tokens().selected_fg
                                } else {
                                    theme::tokens().secondary
                                },
                            )
                            .child(format_relative_date(
                                date,
                                crate::i18n::current_language() == crate::i18n::Language::English,
                            )),
                    );
                }
            }
            Column::Size => {
                cell = cell
                    .justify_end()
                    .child(div().truncate().child(format_entry_size(entry)))
            }
            Column::Kind => cell = cell.child(div().truncate().child(kind_label(entry))),
            Column::Extension => {
                cell = cell.child(div().truncate().child(if entry.is_dir {
                    "—".into()
                } else {
                    entry
                        .path
                        .extension()
                        .map(|value| value.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "—".into())
                }))
            }
            Column::Directory => {
                cell = cell.child(
                    div().truncate().child(
                        entry
                            .path
                            .parent()
                            .map(|path| path.display().to_string())
                            .unwrap_or_else(|| "—".into()),
                    ),
                )
            }
            Column::Tags => {
                let tags = self.sidebar.tags_for(&entry.key.0);
                cell = cell.child(div().truncate().child(if tags.is_empty() {
                    "—".into()
                } else {
                    tags.join(" · ")
                }));
            }
            Column::LastOpened => {
                cell = cell.child(div().truncate().child(format_date(entry.last_opened)));
            }
        }
        crate::ui_test::probe(
            format!(
                "list-cell-{}-{}-{}",
                self.tab().panes[pane_index].id,
                column.id(),
                entry.key.0.stable_key()
            ),
            cell,
        )
    }
}
