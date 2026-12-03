use super::*;

impl Explorer {
    pub(super) fn render_grid(&mut self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pane_index = self.tab().active_pane;
        if let Some(empty) = self.empty_state(pane_index, cx) {
            return empty;
        }
        let width = f32::from(self.pointer.viewport.borrow().size.width) - GUTTER;
        let (card_width, card_height) = self.grid_geometry();
        let metrics = crate::state::layout::GridMetrics::new(
            width,
            card_width,
            card_height,
            self.settings.number("gridGap") as f32 * self.file_zoom_factor(),
        );
        let columns = metrics.columns;
        self.pointer.grid = metrics;
        self.assets.grid_columns = columns;
        self.tab_mut().panes[pane_index].prepare_scroll(ViewMode::Grid, columns, metrics.pitch());
        let count = self.tab().pane().projected.indices.len().div_ceil(columns);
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
                    uniform_list("grid-rows", count, move |range, _, cx| {
                        weak.update(cx, |this, cx| {
                            range
                                .map(|row| {
                                    let pane = this.tab().pane();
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
    fn grid_card(
        &mut self,
        pane_index: usize,
        entry: FileEntry,
        _index: usize,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.tab().panes[pane_index]
            .selection
            .selected
            .contains(&entry.key);
        let key = entry.key.clone();
        let right_key = key.clone();
        let activate = entry.clone();
        let drag = self.drag_files(pane_index, &entry, cx);
        let target = entry.is_dir.then(|| entry.path.clone());
        let rows = self.pointer.rows.clone();
        let row_key = (self.tab().panes[pane_index].id, entry.key.clone());
        let focused = pane_index == self.tab().active_pane
            && self.tab().panes[pane_index].selection.focused.as_ref() == Some(&entry.key);
        let height = self.grid_geometry().1;
        let zoom = self.file_zoom_factor();
        let compact = height < 136.;
        let icon_size = ((if compact { 26. } else { 40. }) * zoom).max(18.);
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
            .w(px(width))
            .flex_shrink_0()
            .h(px(height))
            .rounded(px(16.))
            .p(px(((if compact { 8. } else { 12. }) * zoom).max(6.)))
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(8. * zoom))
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
                if event.click_count() == 2 {
                    this.activate_entry(pane_index, activate.clone(), window, cx)
                }
            }))
            .child(
                div()
                    .size(px(((if compact { 34. } else { 52. }) * zoom).max(24.)))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(color(ColorRole::SURFACE_CONTAINER_HIGH))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.thumbnail_element(&entry, icon_size, cx)),
            )
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px((4. * zoom).max(4.)))
                    .child(
                        div()
                            .w_full()
                            .text_size(px((13. * zoom).max(13.)))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(px((17. * zoom).max(17.)))
                            .line_clamp(if compact { 1 } else { 2 })
                            .child(entry.display_name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px((10. * zoom).max(10.)))
                            .line_height(px((12. * zoom).max(12.)))
                            .text_color(theme::tokens().secondary)
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(if entry.is_dir {
                                kind_label(&entry)
                            } else {
                                format!(
                                    "{} · {}",
                                    kind_label(&entry),
                                    format_size(entry.size_bytes)
                                )
                            }),
                    )
                    .when(!compact, |d| {
                        d.child(
                            div()
                                .text_size(px((10. * zoom).max(10.)))
                                .line_height(px((12. * zoom).max(12.)))
                                .text_color(theme::tokens().secondary.opacity(0.8))
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(format_date(entry.modified)),
                        )
                    }),
            )
            .into_any_element()
    }
}
