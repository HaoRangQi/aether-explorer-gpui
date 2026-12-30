//! 自绘控件只接入皮肤局部状态或共享命令桥，不引入第二套文件操作。
use super::*;
use aether_core::skin_plugins::canvas::{Element, Event, Graphic, Overflow};

impl Explorer {
    fn skin_event(
        &mut self,
        event: &Event,
        keyboard: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() {
            return;
        }
        match event {
            Event::Command { action } => self.dispatch_skin_action(*action, keyboard, window, cx),
            _ => {
                self.skin_ui.change(event);
                cx.notify();
            }
        }
    }

    pub(super) fn canvas_control(
        &mut self,
        element: &Element,
        block: Div,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = style::Paint {
            tokens: theme::tokens(),
            scale: 1.,
            navigation: Some(self.navigation_tokens()),
            inspector: Some(self.inspector_tokens()),
        };
        let hover = element.hover.clone();
        let block = block.hover(move |d| paint.apply(d, &hover));
        let Some(id) = &element.id else {
            return block.into_any_element();
        };
        let pressed = element.pressed.clone();
        let focused = element.focused.clone();
        let interactive = element.on_click.is_some()
            || element.on_double_click.is_some()
            || element.on_escape.is_some();
        let focus = self
            .skin_ui
            .focus
            .entry(id.clone())
            .or_insert_with(|| cx.focus_handle())
            .clone();
        let mouse_focus = focus.clone();
        let mut block = block
            .id(format!("canvas-{id}"))
            .active(move |d| paint.apply(d, &pressed))
            .focus(move |d| paint.apply(d, &focused))
            .when(interactive, |d| {
                d.track_focus(&focus)
                    .occlude()
                    .tab_index(0)
                    .cursor_pointer()
                    .capture_any_mouse_down(move |event, window, cx| {
                        if event.button == MouseButton::Left {
                            mouse_focus.focus(window, cx);
                        }
                    })
            })
            .when_some(element.label.clone(), |d, label| d.aria_label(label));
        if let Some(resize) = element.resize {
            let absolute = element
                .style
                .absolute
                .or_else(|| {
                    element
                        .class
                        .as_ref()
                        .and_then(|c| self.appearance.ui.styles.get(c)?.absolute)
                })
                .unwrap_or(false);
            block = self.skin_resize(id, resize, absolute, block, cx);
        }
        if let Some(overflow @ (Overflow::ScrollX | Overflow::ScrollY)) =
            element.style.overflow.or_else(|| {
                element
                    .class
                    .as_ref()
                    .and_then(|c| self.appearance.ui.styles.get(c)?.overflow)
            })
        {
            let scroll = self.skin_ui.scroll.entry(id.clone()).or_default();
            block = match overflow {
                Overflow::ScrollX => block.overflow_x_scroll(),
                _ => block.overflow_y_scroll(),
            }
            .track_scroll(scroll);
        }
        let single = element.on_click.clone();
        let double = element.on_double_click.clone();
        if single.is_some() || double.is_some() {
            block = block.on_click(cx.listener(move |this, click: &ClickEvent, window, cx| {
                let event = if click.click_count() == 2 {
                    double.as_ref()
                } else if click.click_count() == 1 {
                    single.as_ref()
                } else {
                    None
                };
                if let Some(event) = event {
                    this.skin_event(event, click.is_keyboard(), window, cx);
                    cx.stop_propagation();
                }
            }));
        }
        let enter = element.on_click.clone();
        let escape = element.on_escape.clone();
        // Explorer 的 Escape 已绑定为 Action，必须在局部焦点路径先消费。
        if let Some(event) = escape.clone() {
            block = block.on_action(cx.listener(
                move |this, _: &crate::app::Escape, window, cx| {
                    this.skin_event(&event, true, window, cx);
                    cx.stop_propagation();
                },
            ));
        }
        if enter.is_some() || escape.is_some() {
            block = block.on_key_down(cx.listener(move |this, key: &KeyDownEvent, window, cx| {
                let event = match key.keystroke.key.as_str() {
                    "enter" | "space" => enter.as_ref(),
                    "escape" => escape.as_ref(),
                    _ => None,
                };
                if let Some(event) = event {
                    this.skin_event(event, true, window, cx);
                    cx.stop_propagation();
                }
            }));
        }
        if element.drag_window {
            block = block.on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    if this.dialog.is_none() {
                        this.skin_begin_window_drag(event, window, cx);
                    }
                }),
            );
        }
        if element.transition && !self.assets.reduced_motion {
            let opacity = element
                .style
                .opacity
                .or_else(|| {
                    element
                        .class
                        .as_ref()
                        .and_then(|c| self.appearance.ui.styles.get(c)?.opacity)
                })
                .unwrap_or(100);
            probe(
                format!("canvas-{id}"),
                block.with_animation(
                    format!("canvas-entrance-{id}"),
                    Animation::new(std::time::Duration::from_millis(140)),
                    move |d, progress| {
                        d.opacity((0.55 + 0.45 * progress) * f32::from(opacity) / 100.)
                    },
                ),
            )
        } else {
            let _ = window;
            probe(id.clone(), probe(format!("canvas-{id}"), block))
        }
    }

    pub(super) fn canvas_graphic(&mut self, graphic: &Graphic) -> AnyElement {
        let color = graphic.color.as_ref().map_or(theme::tokens().icon, |s| {
            style::Paint {
                tokens: theme::tokens(),
                scale: 1.,
                navigation: Some(self.navigation_tokens()),
                inspector: Some(self.inspector_tokens()),
            }
            .color(s)
        });
        if let Some(symbol) = &graphic.symbol {
            return icon(symbol)
                .size(px(f32::from(graphic.size)))
                .color(color)
                .into_any_element();
        }
        let svg = graphic.svg.as_ref().expect("validated graphic");
        let image = self
            .skin_ui
            .graphics
            .entry(svg.clone())
            .or_insert_with(|| {
                std::sync::Arc::new(Image::from_bytes(ImageFormat::Svg, svg.as_bytes().to_vec()))
            })
            .clone();
        img(image)
            .size(px(f32::from(graphic.size)))
            .object_fit(ObjectFit::Contain)
            .into_any_element()
    }
}
