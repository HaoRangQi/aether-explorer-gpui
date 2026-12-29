//! 快照表优先分配路径空间；拖动只影响当前结果，双击分隔线恢复自适应。
use super::*;
use aether_plugin_protocol::directory::DirectoryLayout;
use gpui_kit::base::{HandleEdge, InteractiveElementExt, resize_handle};

pub(super) fn fit(
    widths: &mut Vec<f32>,
    count: usize,
    available: f32,
    layout: Option<DirectoryLayout>,
    scale: f32,
) {
    widths.clear();
    let Some(layout) = layout else {
        widths.resize(count, (available / count.max(1) as f32).clamp(140., 280.));
        return;
    };
    widths.extend((0..count).map(|index| {
        let width = if index == layout.path {
            0.
        } else if index == layout.kind {
            100.
        } else if layout.is_bytes(index) {
            166.
        } else {
            128.
        };
        width * scale
    }));
    widths[layout.path] = (available - widths.iter().sum::<f32>()).max(192. * scale);
}

#[derive(Clone)]
struct Resize {
    task: Option<String>,
    column: usize,
}

impl Render for Resize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().cursor_col_resize()
    }
}

impl Explorer {
    pub(super) fn sort_plugin_column(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let descending = self.plugin_workbench.sort == Some((index, false));
        self.plugin_workbench.sort = Some((index, descending));
        self.filter_plugin_results();
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(super) fn directory_heading(
        &self,
        index: usize,
        title: &str,
        numeric: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let state = &self.plugin_workbench;
        let sort = state.sort.filter(|&(col, _)| col == index);
        let arrow = match sort {
            Some((_, true)) => "arrow_downward",
            Some((_, false)) => "arrow_upward",
            None => "unfold_more",
        };
        let handle = resize_handle(("plugin-resize", index), Axis::Horizontal)
            .inside(HandleEdge::Trailing)
            .on_drag(
                Resize {
                    task: state.task.clone(),
                    column: index,
                },
                |drag, _, _, cx| cx.new(|_| drag.clone()),
            )
            .on_double_click(cx.listener(|this, _, _, cx| {
                this.plugin_workbench.manual_widths = false;
                cx.stop_propagation();
                cx.notify();
            }));
        div()
            .relative()
            .h(px(38.))
            .w(px(state.widths[index]))
            .flex_shrink_0()
            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
            .on_drag_move(
                cx.listener(move |this, event: &DragMoveEvent<Resize>, _, cx| {
                    let drag = event.drag(cx);
                    let state = &mut this.plugin_workbench;
                    if drag.column == index && state.task == drag.task {
                        state.widths[index] =
                            f32::from(event.event.position.x - event.bounds.origin.x)
                                .clamp(88., 960.);
                        state.manual_widths = true;
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .id(("plugin-sort", index))
                    .size_full()
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .when(numeric, |d| d.justify_end())
                    .cursor_pointer()
                    .hover(|s| s.bg(crate::theme::tokens().hover_bg))
                    .role(accesskit::Role::Button)
                    .aria_label(title.to_owned())
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(crate::theme::text_size(13.))
                    .child(div().min_w_0().truncate().child(title.to_owned()))
                    .child(icon(arrow).size(px(14.)).color(if sort.is_some() {
                        color(ColorRole::PRIMARY)
                    } else {
                        crate::theme::tokens().secondary
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.sort_plugin_column(index, window, cx)
                    }))
                    .map(|v| crate::ui_test::probe(format!("plugin-heading:{index}"), v)),
            )
            .child(crate::ui_test::probe(
                format!("plugin-resize:{index}"),
                handle,
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{DirectoryLayout, fit};
    #[test]
    fn reordered_columns_give_remaining_space_to_the_path_without_hiding_numbers() {
        let cols = Some(DirectoryLayout {
            path: 2,
            kind: 1,
            size: 0,
            packed: None,
        });
        let mut widths = Vec::new();
        fit(&mut widths, 3, 800., cols, 1.);
        assert_eq!(widths, [166., 100., 534.]);
        fit(&mut widths, 3, 420., cols, 1.);
        assert_eq!(widths, [166., 100., 192.]);
        fit(&mut widths, 4, 800., None, 1.);
        assert_eq!(widths, [200.; 4]);
    }
}
