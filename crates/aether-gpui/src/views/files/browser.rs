use super::*;
use gpui_kit::base::{HandleEdge, resize_handle};

impl Explorer {
    pub(in crate::views) fn render_browser(
        &mut self,
        browser: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = if self.tab().browsers[browser].mode == ViewMode::Columns {
            self.render_columns(browser, cx)
        } else {
            self.render_directory(self.tab().pane_for_browser(browser), cx)
        };
        let Some(bar) = self.snapshot_bar(browser, cx) else {
            return body;
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(bar)
            .child(div().flex().flex_1().min_h_0().min_w_0().child(body))
            .into_any_element()
    }

    fn render_directory(&mut self, pane_index: usize, cx: &mut Context<Self>) -> AnyElement {
        let body = if self.tab().mode_for(pane_index) == ViewMode::Grid {
            self.render_grid(pane_index, cx)
        } else {
            self.render_list(pane_index, cx)
        };
        let panes = self.pointer.panes.clone();
        let owner = cx.entity_id();
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child(body)
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let bounds = bounds.intersect(&window.content_mask().bounds);
                        let previous = panes.borrow_mut().insert(pane_index, bounds);
                        if previous.is_none_or(|previous| previous.size != bounds.size) {
                            cx.notify(owner);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .into_any_element()
    }

    fn render_columns(&mut self, browser: usize, cx: &mut Context<Self>) -> AnyElement {
        let active = self.tab().pane_for_browser(browser);
        let zoom = self.file_zoom_factor_for(active);
        let scroll = self.tab().browsers[browser].columns_scroll.clone();
        let base_column_width = self
            .assets
            .column_width_preview
            .unwrap_or(self.settings.number("columnWidth") as f32);
        let indices = self.tab().pane_indices(browser);
        let short = self.short_split_panes();
        // 单列的目录名已在窗格标题显示。多列仍需保留各自的路径标识。
        let show_title = !short || indices.len() > 1;
        let columns = indices
            .into_iter()
            .enumerate()
            .map(|(column, index)| {
                let resize_handle = resize_handle::<(), DragBadge>(
                    ("miller-column-resize", index),
                    Axis::Horizontal,
                )
                .inside(HandleEdge::Trailing)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                        this.assets.column_resize = Some(ColumnResize {
                            start_x: event.position.x,
                            width: base_column_width,
                            scale: zoom * (column + 1) as f32,
                        });
                        this.assets.column_width_preview = Some(base_column_width);
                        this.pointer.marquee = None;
                        this.focus.focus(window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                        cx.notify();
                    }),
                );
                div()
                    .relative()
                    .w(px(base_column_width * zoom))
                    .h_full()
                    .flex_shrink_0()
                    .border_r_1()
                    .border_color(color(ColorRole::OUTLINE_VARIANT))
                    .flex()
                    .flex_col()
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .when(show_title, |d| {
                        d.child(crate::ui_test::probe(
                            format!("miller-title-{}", self.tab().panes[index].id),
                            div()
                                .id(("miller-title", self.tab().panes[index].id))
                                .h(if short {
                                    theme::text_size(22.)
                                } else {
                                    px((36. * zoom).max(28.))
                                })
                                .flex_shrink_0()
                                .px_3()
                                .flex()
                                .items_center()
                                .role(accesskit::Role::Heading)
                                .text_size(theme::text_size((12. * zoom).max(12.)))
                                .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                                .child(div().truncate().child(crate::state::location_title(
                                    &self.tab().panes[index].location,
                                ))),
                        ))
                    })
                    .child(self.render_directory(index, cx))
                    .child(resize_handle)
            })
            .collect::<Vec<_>>();
        div()
            .relative()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child(crate::ui_test::probe(
                format!("miller-viewport-{}-{browser}", self.tab().id),
                div()
                    .id(("miller-columns", browser))
                    .flex()
                    .size_full()
                    .min_w_0()
                    .min_h_0()
                    .overflow_x_scroll()
                    .pb(px(GUTTER))
                    .track_scroll(&scroll)
                    .children(columns),
            ))
            .child(scrollbars::horizontal_on_hover(
                &scroll,
                ("columns-scrollbar", browser),
                format!("miller-scroll-area-{}-{browser}", self.tab().id),
            ))
            .into_any_element()
    }
}
