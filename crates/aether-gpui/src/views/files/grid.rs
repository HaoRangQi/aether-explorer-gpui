use super::*;

impl Explorer {
    pub(super) fn render_grid(&mut self, pane_index: usize, cx: &mut Context<Self>) -> AnyElement {
        if let Some(empty) = self.empty_state(pane_index, cx) {
            return empty;
        }
        let width = self.pointer.panes.borrow().get(&pane_index).map_or_else(
            || {
                f32::from(self.pointer.viewport.borrow().size.width)
                    / self.tab().visible_browsers().len() as f32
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
                                        .filter_map(|index| pane.visible_item(index))
                                        .map(|(source, entry)| (source, entry.clone()))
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
                                        div().flex_shrink_0().child(
                                            icon(
                                                if this.tab().view_for(pane_index).is_some()
                                                    && pane.category_scope.is_none()
                                                {
                                                    "layers"
                                                } else {
                                                    "folder"
                                                },
                                            )
                                            .size(px(16.)),
                                        ),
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
                            .filter_map(|index| pane.visible_item(index))
                            .map(|(source, entry)| (source, entry.clone()))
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
        entry_index: usize,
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
        let target = entry.local_drop_target();
        let rows = self.pointer.rows.clone();
        let row_key = (self.tab().panes[pane_index].id, entry.key.clone());
        let focused = pane_index == self.tab().active_pane()
            && self.tab().panes[pane_index].selection.focused.as_ref() == Some(&entry.key);
        let height = self.grid_geometry_for(pane_index).1;
        let zoom = self.file_zoom_factor_for(pane_index);
        let compact = height < 136.;
        let media = crate::views::appearance::media_thumbnail_supported(&entry);
        if directory && !compact {
            self.estimate_visible_folder(pane_index, entry_index, cx);
        }
        let panorama = self.shell() == Shell::Panorama;
        let skin = self.appearance.skin.clone();
        let custom = self.skin_ui.file_template.clone();
        let template = custom
            .as_ref()
            .or_else(|| skin.templates.as_ref().and_then(|t| t.grid.as_ref()))
            .unwrap_or_else(|| {
                aether_core::skin_plugins::default_package()
                    .contributes
                    .skin
                    .templates
                    .as_ref()
                    .unwrap()
                    .grid
                    .as_ref()
                    .unwrap()
            });
        let body = self.render_file_template(
            pane_index,
            &entry,
            template,
            Some(size(px(width), px(height))),
            cx,
        );
        let checkbox = self.settings.bool("listCheckboxes").then(|| {
            div()
                .absolute()
                .top(px(6.))
                .right(px(6.))
                .w(px((36. * zoom).max(36.)))
                .h(px((32. * zoom).max(32.)))
                .rounded(px(8.))
                .when(!panorama || media, |d| {
                    d.bg(color(ColorRole::SURFACE_CONTAINER).opacity(0.92))
                })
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
        let panel = if panorama {
            rgba(0)
        } else if self.settings.string("colorPanelBg").is_empty() {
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
            .w(px(width))
            .flex_shrink_0()
            .h(px(height))
            .rounded(px(16.))
            .overflow_hidden()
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
            .border_color(if focused || (panorama && selected) {
                color(ColorRole::PRIMARY)
            } else {
                if panorama {
                    rgba(0)
                } else {
                    theme::tokens().border.opacity(0.45)
                }
            })
            .hover(|s| {
                s.bg(theme::tokens().hover_bg)
                    .text_color(theme::tokens().hover_fg)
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
