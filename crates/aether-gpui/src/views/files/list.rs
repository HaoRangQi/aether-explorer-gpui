use super::*;
use crate::state::list_columns::{Column, ColumnResize};
use crate::state::list_tree::Line;
use crate::state::projection::{format_size, packed_bytes};
use aether_core::Location;
use gpui_kit::base::{Checkbox, CheckboxState, HandleEdge, ResizeHandleState, resize_handle};
use std::rc::Rc;
mod columns;
mod tree;

#[derive(Clone, Copy)]
struct RowColumn {
    column: Column,
    width: f32,
    visible_width: f32,
}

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
        let header_height = (self
            .appearance
            .skin
            .views
            .as_ref()
            .and_then(|v| v.metrics.header_height)
            .map_or(40., f32::from)
            * zoom)
            .max(f32::from(theme::text_size(14. * zoom.max(1.))) + 18.);
        let inset = if self.settings.bool("listCheckboxes") {
            60.
        } else {
            24.
        };
        // 整个可见区共用一次列布局；表头、虚拟行和树子行不再分别解析设置。
        let visible = if columns {
            vec![(Column::Name, 0.)]
        } else if let Location::Snapshot(folder) = &self.tab().panes[pane_index].location {
            let pane_width = self
                .pointer
                .panes
                .borrow()
                .get(&pane_index)
                .map_or(0., |b| f32::from(b.size.width));
            let scale = f32::from(theme::text_size(13. * zoom.max(1.))) / (13. * zoom);
            Column::snapshot(
                (pane_width - GUTTER - 2.) / zoom - inset,
                scale,
                folder.packed_size().is_some(),
            )
        } else {
            let visible = Column::visible(&self.settings);
            let responsive = (matches!(self.shell(), Shell::Workset | Shell::Transfer)
                || self.tab().visible_browsers().len() > 2)
                && self.tab().visible_browsers().len() > 1
                && self.assets.list_column_resize.is_none()
                && visible == Column::DEFAULT_VISIBLE
                && visible
                    .iter()
                    .all(|c| c.width(&self.settings) == c.default_width());
            if responsive {
                let width = self
                    .pointer
                    .panes
                    .borrow()
                    .get(&pane_index)
                    .map_or(0., |b| f32::from(b.size.width));
                let available = (width - GUTTER) / zoom - inset;
                let mut columns = Column::split(available);
                // 过窄时优先展示完整文件名，大小等列仍可横滚查看。
                if self.tab().visible_browsers().len() > 2 && available < 272. {
                    columns[0].1 = available.max(Column::Name.minimum_width());
                }
                columns
            } else {
                visible
                    .into_iter()
                    .map(|column| (column, self.list_column_width(column)))
                    .collect()
            }
        };
        let table_width = (visible.iter().map(|c| c.1).sum::<f32>() + inset) * zoom;
        let list_scroll_area = format!(
            "column-list-scroll-area-{}",
            self.tab().panes[pane_index].id
        );
        self.tab_mut().panes[pane_index].prepare_scroll(mode, 1, pitch);
        let short = self.short_split_panes();
        let header_height = if short { 0. } else { header_height };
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
            .when(
                !short && (!columns || self.settings.bool("listCheckboxes")),
                |d| {
                    d.child(self.render_list_header(
                        pane_index,
                        columns,
                        &visible,
                        header_height,
                        cx,
                    ))
                },
            )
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
                                // 横滚只改变可显示的内容，不改变表头、拖动手柄和保存的列宽。
                                let tab = this.tab();
                                let scroll =
                                    &tab.browsers[tab.panes[pane_index].browser_index].table_scroll;
                                let mut remaining =
                                    f32::from(scroll.bounds().size.width - scroll.offset().x)
                                        / zoom
                                        - (inset - 12.);
                                let cells = visible
                                    .iter()
                                    .map(|&(column, width)| {
                                        let visible_width = remaining.min(width);
                                        remaining -= width;
                                        RowColumn {
                                            column,
                                            width,
                                            visible_width,
                                        }
                                    })
                                    .collect::<Vec<_>>();
                                range
                                    .map(|row| this.render_file_row(pane_index, row, &cells, cx))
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
        let width = 36. * zoom;
        let box_size = (18. * zoom).max(18.).min(width);
        let selected = state != CheckboxState::Unchecked;
        let weak = cx.entity().downgrade();
        let checkbox = crate::ui_test::probe(
            id.clone(),
            Checkbox::new(id)
                .state(state)
                .accessibility_label(label)
                .tab_stop(false)
                .size(px(box_size))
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
                                    event.modifiers().secondary(cx),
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
                        // 从详情面板或输入框回来勾选后，快捷键应作用于当前文件栏。
                        this.focus.focus(window, cx);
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
        );
        // 保留列宽用于对齐，只有方框本身接收勾选事件。
        div()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(checkbox)
            .into_any_element()
    }

    fn render_file_row(
        &mut self,
        pane_index: usize,
        row: usize,
        columns: &[RowColumn],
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
                return self.render_tree_child(
                    pane_index,
                    entries[index].clone(),
                    depth,
                    columns,
                    cx,
                );
            }
            Some(Line::Status(folder, notice, depth)) => {
                return self.render_tree_notice(
                    pane_index,
                    folder.clone(),
                    notice,
                    depth,
                    columns,
                    cx,
                );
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
                    .bg(self.list_header_background())
                    .text_size(theme::text_size(12. * metadata_zoom))
                    .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                    .child(div().truncate().child(title.clone()))
                    .into_any_element();
            }
            Row::Entry(index) => *index,
        };
        let Some(entry) = pane.entries.get(index).cloned() else {
            return div().h(px(pitch)).into_any_element();
        };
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
        let target = entry.local_drop_target();
        let rows = self.pointer.rows.clone();
        let pane_id = pane.id;
        let row_key = (pane_id, entry.key.clone());
        if directory
            && matches!(entry.key.0, Location::Local(_))
            && columns.iter().any(|c| c.column == Column::Size)
        {
            self.estimate_visible_folder(pane_index, index, cx);
        }
        let ordinal = self.tab().panes[pane_index].projected.ordinal(row);
        let mut cells = Vec::with_capacity(columns.len() + 1);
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
        cells.extend(columns.iter().map(|&column| {
            self.render_list_cell(pane_index, &entry, column, 0, Some(ordinal), cx)
        }));
        let fields = self.file_frame(
            pane_index,
            Some(&entry.key.0.stable_key()),
            cells,
            self.settings.bool("listCheckboxes"),
            selected,
            focused,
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
            .rounded(px(self.geometry().row_radius.into()))
            .when(selected && self.geometry().selection_mark > 0, |row| {
                row.relative().child(
                    div()
                        .absolute()
                        .left(px(3.))
                        .top(px(pitch * 0.22))
                        .h(px(pitch * 0.56))
                        .w(px(self.geometry().selection_mark.into()))
                        .rounded_full()
                        .bg(theme::tokens().selected_fg),
                )
            })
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
                    this.context_file_entry(pane_index, right_key.clone(), window, cx);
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
            .child(fields)
            .when(miller && entry.is_dir, |d| {
                d.child(icon("chevron_right").size(px(16. * zoom)))
            })
            .into_any_element()
    }
}
