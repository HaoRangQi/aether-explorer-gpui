use super::*;

impl Explorer {
    pub(super) fn render_grid(&mut self, pane_index: usize, cx: &mut Context<Self>) -> AnyElement {
        if let Some(empty) = self.empty_state(pane_index, cx) {
            return empty;
        }
        let width = self.pointer.panes.borrow().get(&pane_index).map_or_else(
            || {
                f32::from(self.pointer.viewport.borrow().size.width)
                    / self.tab().browsers.len() as f32
            },
            |bounds| f32::from(bounds.size.width),
        ) - GUTTER;
        let (card_width, card_height) = self.grid_geometry_for(pane_index);
        let metrics = crate::state::layout::GridMetrics::new(
            width,
            card_width,
            card_height,
            self.settings.number("gridGap") as f32 * self.file_zoom_factor_for(pane_index),
        );
        let columns = metrics.columns;
        self.tab_mut().panes[pane_index]
            .prepare_grid(metrics, f32::from(theme::text_size(12.)) + 20.);
        if self.tab().panes[pane_index].uses_grouped_grid() {
            return self.render_grouped_grid(pane_index, metrics, cx);
        }
        let count = self.tab().panes[pane_index]
            .projected
            .indices
            .len()
            .div_ceil(columns);
        let weak = cx.entity().downgrade();
        let scroll = self.tab().panes[pane_index].scroll.clone();
        let scroll_area = format!("grid-scroll-area-{}", self.tab().panes[pane_index].id);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div().flex_1().min_h_0().pr(px(GUTTER)).child(
                    uniform_list(("grid-rows", pane_index), count, move |range, _, cx| {
                        weak.update(cx, |this, cx| {
                            range
                                .map(|row| {
                                    let pane = &this.tab().panes[pane_index];
                                    let entries = (row * columns
                                        ..((row + 1) * columns).min(pane.projected.indices.len()))
                                        .map(|index| {
                                            (
                                                index,
                                                pane.entries[pane.projected.indices[index]].clone(),
                                            )
                                        })
                                        .collect::<Vec<_>>();
                                    let cards = entries
                                        .into_iter()
                                        .map(|(index, entry)| {
                                            this.grid_card(
                                                pane_index,
                                                entry,
                                                index,
                                                metrics.width,
                                                cx,
                                            )
                                        })
                                        .collect::<Vec<_>>();
                                    div()
                                        .flex()
                                        .px(px(metrics.inset))
                                        .gap(px(metrics.gap))
                                        .h(px(metrics.pitch()))
                                        .children(cards)
                                        .into_any_element()
                                })
                                .collect()
                        })
                        .unwrap_or_default()
                    })
                    .size_full()
                    .track_scroll(&scroll),
                ),
            )
            .child(scrollbars::on_hover(
                Scrollbar::vertical(&scroll)
                    .id("grid-scrollbar")
                    .viewport_from_layout(),
                scroll_area,
            ))
            .into_any_element()
    }

    fn render_grouped_grid(
        &mut self,
        pane_index: usize,
        metrics: crate::state::layout::GridMetrics,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use crate::state::layout::GridRow;
        let pane = &self.tab().panes[pane_index];
        let scroll = pane.grouped_grid_scroll.clone();
        let scroll_area = format!("grid-scroll-area-{}", pane.id);
        let weak = cx.entity().downgrade();
        let rows = list(scroll.clone(), move |row, _, cx| {
            weak.update(cx, |this, cx| {
                let pane = &this.tab().panes[pane_index];
                let layout = pane.grid_layout.as_ref().unwrap();
                match layout.rows[row].clone() {
                    GridRow::Header(label) => {
                        let path = std::path::Path::new(&label);
                        let name = path
                            .is_absolute()
                            .then(|| path.file_name())
                            .flatten()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_else(|| label.clone());
                        let parent = path
                            .parent()
                            .map(|parent| parent.display().to_string())
                            .filter(|parent| !parent.is_empty() && name != label);
                        let name_id = format!("grid-group-name-{}-{row}", pane.id);
                        crate::ui_test::probe(
                            format!("grid-group-{}-{row}", pane.id),
                            MaterialTooltip::plain(
                                format!("grid-group-path-{}-{row}", pane.id),
                                label,
                            )
                            .trigger(
                                div()
                                    .w_full()
                                    .h(px(layout.header_height))
                                    .px(px(metrics.inset))
                                    .flex()
                                    .items_center()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .gap_2()
                                    .text_size(theme::text_size(12.))
                                    .text_color(theme::tokens().secondary)
                                    .child(
                                        div().flex_shrink_0().child(icon("folder").size(px(16.))),
                                    )
                                    .child(crate::ui_test::probe(
                                        name_id.clone(),
                                        div()
                                            .id(name_id)
                                            .role(accesskit::Role::Label)
                                            .aria_label(name.clone())
                                            .max_w(px(metrics.width.max(160.)))
                                            .flex_shrink_0()
                                            .truncate()
                                            .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                                            .child(name),
                                    ))
                                    .when_some(parent, |header, parent| {
                                        header.child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .text_size(theme::text_size(11.))
                                                .child(parent),
                                        )
                                    }),
                            ),
                        )
                    }
                    GridRow::Items(range) => {
                        let entries = range
                            .map(|index| {
                                (index, pane.entries[pane.projected.indices[index]].clone())
                            })
                            .collect::<Vec<_>>();
                        div()
                            .flex()
                            .px(px(metrics.inset))
                            .gap(px(metrics.gap))
                            .h(px(metrics.pitch()))
                            .children(
                                entries
                                    .into_iter()
                                    .map(|(index, entry)| {
                                        this.grid_card(pane_index, entry, index, metrics.width, cx)
                                    })
                                    .collect::<Vec<_>>(),
                            )
                            .into_any_element()
                    }
                }
            })
            .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(div().flex_1().min_h_0().pr(px(GUTTER)).child(rows))
            .child(scrollbars::on_hover(
                Scrollbar::vertical(&scroll)
                    .id("grouped-grid-scrollbar")
                    .viewport_from_layout(),
                scroll_area,
            ))
            .into_any_element()
    }
    fn grid_card(
        &mut self,
        pane_index: usize,
        entry: FileEntry,
        index: usize,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.tab().panes[pane_index]
            .selection
            .selected
            .contains(&entry.key);
        let key = entry.key.clone();
        let directory = entry.is_dir;
        let right_key = key.clone();
        let activate = entry.clone();
        let drag = self.drag_files(pane_index, &entry, cx);
        let target = entry.is_dir.then(|| entry.path.clone());
        let rows = self.pointer.rows.clone();
        let row_key = (self.tab().panes[pane_index].id, entry.key.clone());
        let focused = pane_index == self.tab().active_pane()
            && self.tab().panes[pane_index].selection.focused.as_ref() == Some(&entry.key);
        let height = self.grid_geometry_for(pane_index).1;
        let zoom = self.file_zoom_factor_for(pane_index);
        let compact = height < 136.;
        let media = crate::views::appearance::media_thumbnail_supported(&entry);
        let pane_id = self.tab().panes[pane_index].id;
        let item_id = format!("{pane_id}-{}", entry.key.0.stable_key());
        let name_lines = if height < 200. { 1 } else { 2 };
        let caption_padding = (8. * zoom).max(6.);
        let name_height = theme::text_size((17. * zoom).max(17.));
        let detail_height = theme::text_size((12. * zoom).max(12.));
        let show_detail = !compact;
        if directory && show_detail {
            let entry_index = self.tab().panes[pane_index].projected.indices[index];
            self.estimate_visible_folder(pane_index, entry_index, cx);
        }
        let show_modified = !compact && !media && height >= 200.;
        let padding = ((if compact { 8. } else { 10. }) * zoom).max(6.);
        let caption_content_height = f32::from(name_height) * name_lines as f32
            + if show_detail {
                (4. * zoom).max(4.) + f32::from(detail_height)
            } else {
                0.
            }
            + if show_modified {
                (4. * zoom).max(4.) + f32::from(detail_height)
            } else {
                0.
            };
        let icon_size = (height - padding * 2. - 8. * zoom - caption_content_height)
            .min(width - padding * 2.)
            .max(24.);
        let caption_height = caption_padding * 2.
            + f32::from(name_height) * name_lines as f32
            + if show_detail {
                (4. * zoom).max(4.) + f32::from(detail_height)
            } else {
                0.
            };
        let tags = self.file_tag_marks(&entry.key.0, &format!("grid-{pane_id}"), zoom);
        let caption = crate::ui_test::probe(
            format!("grid-caption-{item_id}"),
            div()
                .w_full()
                .min_w_0()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px((4. * zoom).max(4.)))
                .when(media, |caption| {
                    caption.h(px(caption_height)).p(px(caption_padding))
                })
                .child(
                    div()
                        .w_full()
                        .text_size(theme::text_size((13. * zoom).max(13.)))
                        .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                        .line_height(name_height)
                        .line_clamp(name_lines)
                        .child(entry.display_name.clone()),
                )
                .when(show_detail, |caption| {
                    caption.child(
                        div()
                            .text_size(theme::text_size((10. * zoom).max(10.)))
                            .line_height(detail_height)
                            .text_color(theme::tokens().secondary)
                            .truncate()
                            .child(if entry.is_dir && entry.size_bytes.is_none() {
                                kind_label(&entry)
                            } else {
                                format!("{} · {}", kind_label(&entry), format_entry_size(&entry))
                            }),
                    )
                })
                .when(show_modified, |caption| {
                    caption.child(
                        div()
                            .text_size(theme::text_size((10. * zoom).max(10.)))
                            .line_height(detail_height)
                            .text_color(theme::tokens().secondary.opacity(0.8))
                            .truncate()
                            .child(format_date(entry.modified)),
                    )
                }),
        );
        let body = if media {
            let image_height = (height - caption_height - 2.).max(24.);
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(crate::ui_test::probe(
                    format!("grid-media-{item_id}"),
                    div()
                        .relative()
                        .w_full()
                        .h(px(image_height))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .bg(color(ColorRole::SURFACE_CONTAINER_HIGH))
                        .child(self.thumbnail_element_sized(
                            &entry,
                            width - 2.,
                            image_height,
                            ObjectFit::Cover,
                            cx,
                        ))
                        .children(tags.map(|marks| {
                            div().absolute().bottom(px(6.)).left(px(6.)).child(marks)
                        })),
                ))
                .child(caption)
                .into_any_element()
        } else {
            div()
                .size_full()
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(8. * zoom))
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(icon_size))
                        .flex_shrink_0()
                        .flex()
                        .items_start()
                        .justify_start()
                        .child(crate::ui_test::probe(
                            format!("grid-file-icon-{item_id}"),
                            self.thumbnail_element(&entry, icon_size, cx),
                        ))
                        .children(tags.map(|marks| {
                            div()
                                .absolute()
                                .left(px(0.))
                                .when(compact, |badge| badge.top(px(34.)))
                                .when(!compact, |badge| badge.bottom(px(-2.)))
                                .child(marks)
                        })),
                )
                .child(caption)
                .into_any_element()
        };
        let checkbox = self.settings.bool("listCheckboxes").then(|| {
            div()
                .absolute()
                .top(px(6.))
                .right(px(6.))
                .w(px((36. * zoom).max(36.)))
                .h(px((32. * zoom).max(32.)))
                .rounded(px(8.))
                .bg(color(ColorRole::SURFACE_CONTAINER).opacity(0.92))
                .flex()
                .items_center()
                .justify_center()
                .child(self.file_checkbox(
                    pane_index,
                    Some(entry.key.clone()),
                    if selected {
                        gpui_kit::base::CheckboxState::Checked
                    } else {
                        gpui_kit::base::CheckboxState::Unchecked
                    },
                    format!("{} {}", self.t("选择", "Select"), entry.display_name),
                    cx,
                ))
        });
        let panel = if self.settings.string("colorPanelBg").is_empty() {
            color(ColorRole::SURFACE_CONTAINER)
        } else {
            theme::tokens().panel
        };
        div()
            .id(SharedString::from(format!(
                "grid-item-{}-{}",
                self.tab().panes[pane_index].id,
                entry.key.0.stable_key()
            )))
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
            .w(px(width))
            .flex_shrink_0()
            .h(px(height))
            .rounded(px(16.))
            .overflow_hidden()
            .when(!media, |card| card.p(px(padding)))
            .flex()
            .flex_col()
            .cursor_pointer()
            .bg(if selected {
                theme::tokens().selected_bg
            } else {
                panel
            })
            .text_color(if selected {
                theme::tokens().selected_fg
            } else {
                theme::tokens().text
            })
            .border_1()
            .border_color(if focused {
                color(ColorRole::PRIMARY)
            } else {
                theme::tokens().border.opacity(0.45)
            })
            .hover(|s| {
                s.bg(theme::tokens().hover_bg)
                    .text_color(theme::tokens().hover_fg)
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
                if activate.is_dir
                    && this.click_directory(activate.key.0.clone(), event, window, cx)
                {
                    return;
                }
                if event.click_count() == 2 {
                    this.activate_entry(pane_index, activate.clone(), window, cx)
                }
            }))
            .child(body)
            .children(checkbox)
            .into_any_element()
    }
}
