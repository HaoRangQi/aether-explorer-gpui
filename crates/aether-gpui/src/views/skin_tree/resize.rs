//! 面板尺寸只属于皮肤局部状态，拖动不写入业务配置。
use super::*;
use aether_core::skin_plugins::canvas::{Resize, ResizeAxis, ResizeEdge};
use gpui_kit::base::{HandleEdge, resize_handle};

#[derive(Clone)]
struct Drag {
    scope: String,
    id: String,
}
impl Render for Drag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
fn length(resize: Resize, position: Point<Pixels>, bounds: Bounds<Pixels>) -> f32 {
    let value = match (resize.axis, resize.edge) {
        (ResizeAxis::Horizontal, ResizeEdge::Trailing) => position.x - bounds.left(),
        (ResizeAxis::Horizontal, ResizeEdge::Leading) => bounds.right() - position.x,
        (ResizeAxis::Vertical, ResizeEdge::Trailing) => position.y - bounds.top(),
        (ResizeAxis::Vertical, ResizeEdge::Leading) => bounds.bottom() - position.y,
    };
    f32::from(value).clamp(f32::from(resize.min), f32::from(resize.max))
}
impl Explorer {
    pub(super) fn skin_resize(
        &mut self,
        id: &str,
        resize: Resize,
        absolute: bool,
        block: Stateful<Div>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let size = self
            .skin_ui
            .sizes
            .get(id)
            .copied()
            .unwrap_or(f32::from(resize.initial));
        let horizontal = resize.axis == ResizeAxis::Horizontal;
        let key = id.to_owned();
        let scope = self.appearance.id.clone();
        let drag = Drag {
            scope: scope.clone(),
            id: key.clone(),
        };
        let keyboard = key.clone();
        let focus = self
            .skin_ui
            .focus
            .entry(format!("resize-{id}"))
            .or_insert_with(|| cx.focus_handle())
            .clone();
        let mouse_focus = focus.clone();
        let handle = resize_handle::<Drag, Drag>(
            format!("canvas-resize-{id}"),
            if horizontal {
                Axis::Horizontal
            } else {
                Axis::Vertical
            },
        )
        .inside(if resize.edge == ResizeEdge::Leading {
            HandleEdge::Leading
        } else {
            HandleEdge::Trailing
        })
        .on_drag(drag, |drag, _, _, cx| cx.new(|_| drag.clone()))
        .track_focus(&focus)
        .tab_index(0)
        .capture_any_mouse_down(move |event, window, cx| {
            if event.button == MouseButton::Left {
                mouse_focus.focus(window, cx);
            }
        })
        .aria_label(self.t("调整面板大小", "Resize panel"))
        .on_key_down(cx.listener(move |this, key: &KeyDownEvent, _, cx| {
            let delta = match key.keystroke.key.as_str() {
                "left" | "up" => -8.,
                "right" | "down" => 8.,
                _ => return,
            };
            let value = this
                .skin_ui
                .sizes
                .entry(keyboard.clone())
                .or_insert(f32::from(resize.initial));
            *value = (*value + delta).clamp(f32::from(resize.min), f32::from(resize.max));
            cx.stop_propagation();
            cx.notify();
        }));
        block
            .when(!absolute, |d| d.relative())
            .flex_shrink_0()
            .when(horizontal, |d| d.w(px(size)))
            .when(!horizontal, |d| d.h(px(size)))
            .on_drag_move(
                cx.listener(move |this, event: &DragMoveEvent<Drag>, _, cx| {
                    let drag = event.drag(cx);
                    if drag.scope == scope && drag.id == key && this.appearance.id == scope {
                        this.skin_ui.sizes.insert(
                            key.clone(),
                            length(resize, event.event.position, event.bounds),
                        );
                        cx.notify();
                    }
                }),
            )
            .on_drop(cx.listener(|_, _: &Drag, _, cx| cx.stop_propagation()))
            .child(probe(format!("canvas-resize-{id}"), handle))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn local_resize_uses_its_edge_and_clamps_to_the_declared_bounds() {
        let mut r = Resize {
            axis: ResizeAxis::Horizontal,
            edge: ResizeEdge::Trailing,
            initial: 200,
            min: 100,
            max: 300,
        };
        let bounds = Bounds::new(point(px(20.), px(40.)), size(px(200.), px(180.)));
        assert_eq!(length(r, point(px(280.), px(0.)), bounds), 260.);
        r.edge = ResizeEdge::Leading;
        assert_eq!(length(r, point(px(60.), px(0.)), bounds), 160.);
        r.axis = ResizeAxis::Vertical;
        assert_eq!(length(r, point(px(0.), px(900.)), bounds), 100.);
    }
}
