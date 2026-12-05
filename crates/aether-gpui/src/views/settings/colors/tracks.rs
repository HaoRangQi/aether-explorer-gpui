use super::*;
use gpui_kit::base::slider::{Slider, SliderIndicator, SliderTrack};

pub(super) fn paint_handle(center: Point<Pixels>, value: Rgba, window: &mut Window) {
    for (radius, color) in [
        (8., rgb(0x222222).alpha(0.65)),
        (7., rgb(0xffffff)),
        (4.5, value),
    ] {
        window.paint_quad(
            fill(
                Bounds::new(
                    center - point(px(radius), px(radius)),
                    size(px(radius * 2.), px(radius * 2.)),
                ),
                color,
            )
            .corner_radii(px(radius)),
        );
    }
}

pub(super) fn color_track(
    key: &str,
    name: &str,
    label: String,
    state: &Entity<ColorEditorState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let hue = name == "hue";
    let editor = state.read(cx);
    let (slider, focus) = if hue {
        (&editor.hue, &editor.hue_focus)
    } else {
        (&editor.alpha, &editor.alpha_focus)
    };
    let value = editor.draft.rgba();
    let current = slider.read(cx).value().start();
    let focused = focus.is_focused(window);
    let press_focus = focus.clone();
    let lost_release = slider.clone();
    let track = SliderTrack::new(slider)
        .relative()
        .size_full()
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let bar = Bounds::new(
                        point(bounds.left() + px(8.), bounds.center().y - px(7.)),
                        size(bounds.size.width - px(16.), px(14.)),
                    );
                    if hue {
                        let colors = [
                            0xff0000, 0xffff00, 0x00ff00, 0x00ffff, 0x0000ff, 0xff00ff, 0xff0000,
                        ];
                        for (i, pair) in colors.windows(2).enumerate() {
                            let segment = Bounds::new(
                                point(bar.left() + bar.size.width * (i as f32 / 6.), bar.top()),
                                size(bar.size.width / 6., bar.size.height),
                            );
                            window.paint_quad(fill(
                                segment,
                                linear_gradient(
                                    90.,
                                    linear_color_stop(rgb(pair[0]), 0.),
                                    linear_color_stop(rgb(pair[1]), 1.),
                                ),
                            ));
                        }
                    } else {
                        window.paint_quad(fill(bar, rgb(0xffffff)));
                        window.paint_quad(fill(bar, checkerboard(rgb(0xb8b8b8), 5.)));
                        window.paint_quad(fill(
                            bar,
                            linear_gradient(
                                90.,
                                linear_color_stop(value.alpha(0.), 0.),
                                linear_color_stop(value.alpha(1.), 1.),
                            ),
                        ));
                    }
                    let ink = if hue {
                        hsla(current, 1., 0.5, 1.).into()
                    } else {
                        value.alpha(1.)
                    };
                    paint_handle(
                        point(bar.left() + bar.size.width * current, bar.center().y),
                        ink,
                        window,
                    );
                    let lost_release = lost_release.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                        if phase == DispatchPhase::Capture && !event.dragging() {
                            lost_release.update(cx, |slider, cx| slider.handle_release(cx));
                        }
                    });
                },
            )
            .absolute()
            .size_full(),
        )
        .child(
            SliderIndicator::new(slider)
                .absolute()
                .left(px(8.))
                .right(px(8.))
                .top_0()
                .bottom_0(),
        );
    let root = div()
        .id(format!("settings-color-{key}-{name}"))
        .h(px(32.))
        .w_full()
        .rounded(px(10.))
        .border_1()
        .border_color(if focused {
            color(ColorRole::PRIMARY)
        } else {
            rgba(0)
        })
        .capture_any_mouse_down(move |event, window, cx| {
            if event.button == MouseButton::Left {
                window.focus(&press_focus, cx);
            }
        })
        .child(
            Slider::new(slider)
                .track_focus(focus)
                .accessibility_label(label.clone())
                .size_full()
                .child(track),
        );
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .justify_between()
                .text_size(crate::theme::text_size(13.))
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(label)
                .child(if hue {
                    format!("{:.0}°", current * 360.)
                } else {
                    format!("{:.0}%", current * 100.)
                }),
        )
        .child(crate::ui_test::probe(
            format!("settings-color-{key}-{name}"),
            root,
        ))
        .into_any_element()
}
