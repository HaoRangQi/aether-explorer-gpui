use super::{state::ColorEditorState, *};
use gpui_kit::base::ElementExt;

pub(super) fn plane(
    key: &str,
    label: String,
    state: &Entity<ColorEditorState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let draft = state.read(cx).draft;
    let focus = state.read(cx).plane_focus.clone();
    let focused = focus.is_focused(window);
    let bounds_state = state.clone();
    let events = state.clone();
    let view = div()
        .id(format!("settings-color-{key}-plane"))
        .w_full()
        .h(px(160.))
        .flex_shrink_0()
        .relative()
        .rounded(px(10.))
        .border_2()
        .border_color(if focused {
            color(ColorRole::PRIMARY)
        } else {
            color(ColorRole::OUTLINE_VARIANT)
        })
        .track_focus(&focus)
        .tab_index(0)
        .role(accesskit::Role::ColorWell)
        .aria_label(label)
        .aria_value(format!(
            "{} · {:.0}%, {:.0}%",
            color_hex(draft.rgba()),
            draft.s * 100.,
            draft.v * 100.
        ))
        .cursor_crosshair()
        .on_prepaint(move |bounds, _, cx| {
            bounds_state.update(cx, |this, _| this.plane_bounds = bounds)
        })
        .on_mouse_down(
            MouseButton::Left,
            window.listener_for(state, |this, event: &MouseDownEvent, window, cx| {
                window.focus(&this.plane_focus, cx);
                this.plane_dragging = true;
                this.interacting = true;
                this.pick(event.position, cx);
                cx.stop_propagation();
            }),
        )
        .on_key_down(
            window.listener_for(state, |this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "left" => this.draft.s = (this.draft.s - 0.01).max(0.),
                    "right" => this.draft.s = (this.draft.s + 0.01).min(1.),
                    "up" => this.draft.v = (this.draft.v + 0.01).min(1.),
                    "down" => this.draft.v = (this.draft.v - 0.01).max(0.),
                    "pageup" => this.draft.v = (this.draft.v + 0.1).min(1.),
                    "pagedown" => this.draft.v = (this.draft.v - 0.1).max(0.),
                    "home" => {
                        this.draft.s = 0.;
                        this.draft.v = 1.;
                    }
                    "end" => {
                        this.draft.s = 1.;
                        this.draft.v = 1.;
                    }
                    _ => return,
                }
                this.commit(cx);
                cx.stop_propagation();
            }),
        )
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let hue = hsla(draft.h, 1., 0.5, 1.);
                    window.paint_quad(
                        fill(
                            bounds,
                            linear_gradient(
                                90.,
                                linear_color_stop(rgb(0xffffff), 0.),
                                linear_color_stop(hue, 1.),
                            ),
                        )
                        .corner_radii(px(8.)),
                    );
                    window.paint_quad(
                        fill(
                            bounds,
                            linear_gradient(
                                180.,
                                linear_color_stop(rgba(0x00000000), 0.),
                                linear_color_stop(rgb(0), 1.),
                            ),
                        )
                        .corner_radii(px(8.)),
                    );
                    let center = point(
                        bounds.left() + bounds.size.width * draft.s,
                        bounds.top() + bounds.size.height * (1. - draft.v),
                    );
                    super::tracks::paint_handle(center, draft.rgba().alpha(1.), window);
                    let movement = events.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                        if phase == DispatchPhase::Capture && movement.read(cx).plane_dragging {
                            movement.update(cx, |this, cx| {
                                if event.pressed_button == Some(MouseButton::Left) {
                                    this.pick(event.position, cx);
                                } else {
                                    this.commit(cx);
                                }
                            });
                            cx.stop_propagation();
                        }
                    });
                    let release = events.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                        if phase == DispatchPhase::Capture
                            && event.button == MouseButton::Left
                            && release.read(cx).plane_dragging
                        {
                            release.update(cx, |this, cx| {
                                this.pick(event.position, cx);
                                this.commit(cx);
                            });
                            cx.stop_propagation();
                        }
                    });
                },
            )
            .size_full(),
        );
    crate::ui_test::probe(format!("settings-color-{key}-plane"), view)
}
