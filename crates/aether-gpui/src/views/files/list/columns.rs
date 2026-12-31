//! 表头、列宽控件和单元格共享列合同；虚拟行和选区仍由父容器拥有。
use super::*;

impl Explorer {
    pub(super) fn list_header_background(&self) -> Rgba {
        if self.shell() == Shell::Transfer {
            self.scene_tokens().block
        } else {
            self.panel_overlay(color(ColorRole::SURFACE_CONTAINER_LOW))
        }
    }

    pub(super) fn render_list_header(
        &mut self,
        pane_index: usize,
        miller: bool,
        visible: &[(Column, f32)],
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let zoom = self.file_zoom_factor_for(pane_index);
        let header = div()
            .h(px(height))
            .flex_shrink_0()
            .px(px(12. * zoom))
            .flex()
            .items_center()
            .text_size(theme::text_size(14. * zoom.max(1.)))
            .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
            .text_color(theme::tokens().text)
            .bg(self.list_header_background())
            .border_b_1()
            .border_color(color(ColorRole::OUTLINE_VARIANT).opacity(0.3));
        let mut cells = Vec::new();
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
            cells.push(self.file_checkbox(
                pane_index,
                None,
                checkbox,
                self.t("选择当前目录全部文件", "Select all files in this folder"),
                cx,
            ));
        }
        if miller {
            cells.push(div().child(self.t("名称", "Name")).into_any_element());
            return header
                .child(self.file_frame(
                    pane_index,
                    None,
                    cells,
                    self.settings.bool("listCheckboxes"),
                    false,
                    false,
                ))
                .into_any_element();
        }
        let snapshot = matches!(self.tab().panes[pane_index].location, Location::Snapshot(_));
        for (index, &(column, width)) in visible.iter().enumerate() {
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
                .when(!snapshot, |cell| {
                    cell.on_drag(column, move |_, _, _, cx| {
                        cx.new(|_| DragBadge(crate::i18n::text(zh, en)))
                    })
                    .drag_over::<Column>(|style, _, _, _| {
                        style.bg(color(ColorRole::SECONDARY_CONTAINER))
                    })
                    .on_drop(cx.listener(
                        move |this, source: &Column, _, cx| {
                            this.reorder_list_column(*source, column, cx)
                        },
                    ))
                })
                .when(
                    matches!(column, Column::Size | Column::Packed | Column::Ordinal),
                    |cell| cell.justify_end(),
                )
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
                .child(self.file_heading_fields(pane_index, column, sorted))
                .when(!snapshot, |cell| cell.child(resize));
            cells.push(crate::ui_test::probe(
                format!("list-heading-{pane_index}-{}", column.id()),
                cell,
            ));
        }
        header
            .child(self.file_frame(
                pane_index,
                None,
                cells,
                self.settings.bool("listCheckboxes"),
                false,
                false,
            ))
            .into_any_element()
    }
    pub(super) fn render_list_cell(
        &mut self,
        pane_index: usize,
        entry: &FileEntry,
        layout: RowColumn,
        depth: usize,
        ordinal: Option<usize>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let miller = self.tab().mode_for(pane_index) == ViewMode::Columns;
        let zoom = self.file_zoom_factor_for(pane_index);
        let column = layout.column;
        let width = layout.width * zoom;
        let cell = div()
            .h_full()
            .min_w_0()
            .px(px(10. * zoom))
            .flex()
            .items_center()
            .gap(px(8. * zoom))
            .overflow_hidden()
            .when(miller, |cell| cell.flex_1())
            .when(!miller, |cell| cell.w(px(width)).flex_shrink_0());
        let mut cell = if column == Column::Name {
            cell
        } else {
            let value = self.file_cell_value(
                pane_index,
                entry,
                column,
                layout.visible_width * zoom,
                ordinal,
            );
            let template = self
                .appearance
                .skin
                .views
                .as_ref()
                .and_then(|v| v.cell.as_ref())
                .unwrap_or_else(|| {
                    aether_core::skin_plugins::default_package()
                        .contributes
                        .skin
                        .views
                        .as_ref()
                        .unwrap()
                        .cell
                        .as_ref()
                        .unwrap()
                });
            let content = super::super::surfaces::fields(
                template,
                theme::tokens(),
                zoom,
                &format!(
                    "cell-{pane_index}-{}-{}",
                    column.id(),
                    entry.key.0.stable_key()
                ),
                crate::views::skin_templates::ItemState::default(),
                vec![(aether_core::skin_plugins::templates::Field::Value, value)],
            );
            return crate::ui_test::probe(
                format!(
                    "list-cell-{}-{}-{}",
                    self.tab().panes[pane_index].id,
                    column.id(),
                    entry.key.0.stable_key()
                ),
                cell.when(
                    matches!(column, Column::Size | Column::Packed | Column::Ordinal),
                    |d| d.justify_end(),
                )
                .child(content),
            );
        };
        {
            let tree = self.tab().tree_enabled(pane_index);
            if tree {
                cell = cell
                    .gap(px(5. * zoom))
                    .child(self.tree_disclosure(pane_index, entry, depth, cx));
            }
            let skin = self.appearance.skin.clone();
            let custom = self.skin_ui.file_template.clone();
            let template = custom
                .as_ref()
                .or_else(|| {
                    skin.views.as_ref().and_then(|v| {
                        if miller {
                            v.columns.as_ref()
                        } else if depth > 0 {
                            v.tree.as_ref()
                        } else {
                            None
                        }
                    })
                })
                .or_else(|| skin.templates.as_ref().and_then(|t| t.list_name.as_ref()))
                .unwrap_or_else(|| {
                    aether_core::skin_plugins::default_package()
                        .contributes
                        .skin
                        .templates
                        .as_ref()
                        .unwrap()
                        .list_name
                        .as_ref()
                        .unwrap()
                });
            cell = cell.child(self.render_file_template(pane_index, entry, template, None, cx));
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

    fn file_cell_value(
        &self,
        pane_index: usize,
        entry: &FileEntry,
        column: Column,
        width: f32,
        ordinal: Option<usize>,
    ) -> AnyElement {
        let zoom = self.file_zoom_factor_for(pane_index);
        let mut cell = div().min_w_0().flex().items_center().gap(px(8. * zoom));
        match column {
            Column::Name => unreachable!("name uses its file template"),
            Column::Modified | Column::Created => {
                let date = if column == Column::Modified {
                    entry.modified
                } else {
                    entry.created
                };
                let mut value = format_date(date);
                if width < (188. * zoom).max(f32::from(theme::text_size(160.))) {
                    value.truncate(10);
                }
                let stamp = div().min_w_0().truncate().child(value);
                #[cfg(all(feature = "visual-test", target_os = "macos"))]
                let stamp = crate::ui_test::probe(
                    format!(
                        "list-date-{}-{}-{}",
                        self.tab().panes[pane_index].id,
                        column.id(),
                        entry.key.0.stable_key()
                    ),
                    stamp,
                );
                cell = cell.child(stamp);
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
            Column::Ordinal => {
                if let Some(n) = ordinal {
                    cell = cell.child(div().truncate().child(n.to_string()));
                }
            }
            Column::Size => {
                cell = cell
                    .justify_end()
                    .child(div().truncate().child(format_entry_size(entry)))
            }
            Column::Packed => {
                cell = cell
                    .justify_end()
                    .child(div().truncate().child(format_size(packed_bytes(entry))))
            }
            Column::Kind => cell = cell.child(div().truncate().child(kind_label(entry))),
            Column::Extension => {
                cell = cell.child(div().truncate().child(if entry.is_dir {
                    "—".into()
                } else {
                    entry
                        .extension()
                        .map(|value| value.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "—".into())
                }))
            }
            Column::Directory => {
                cell = cell.child(
                    div()
                        .truncate()
                        .child(entry.display_parent().unwrap_or_else(|| "—".into())),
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
        cell.into_any_element()
    }
}
