use super::*;
use gpui_kit::base::slider::{SliderEvent, SliderState};

#[derive(Clone, Copy, Debug)]
pub(super) struct Hsva {
    pub h: f32,
    pub s: f32,
    pub v: f32,
    pub a: f32,
}

impl Hsva {
    pub fn from_rgba(value: Rgba) -> Self {
        let c: Hsla = value.into();
        let v = c.l + c.s * c.l.min(1. - c.l);
        Self {
            h: c.h,
            s: if v == 0. { 0. } else { 2. * (1. - c.l / v) },
            v,
            a: c.a,
        }
    }

    pub fn rgba(self) -> Rgba {
        let l = self.v * (1. - self.s / 2.);
        let s = if l <= 0. || l >= 1. {
            0.
        } else {
            (self.v - l) / l.min(1. - l)
        };
        hsla(self.h, s.clamp(0., 1.), l, self.a).into()
    }
}

pub(super) struct ColorEditorState {
    pub draft: Hsva,
    pub source: String,
    pub interacting: bool,
    pub plane_dragging: bool,
    pub plane_bounds: Bounds<Pixels>,
    pub plane_focus: FocusHandle,
    pub hue_focus: FocusHandle,
    pub alpha_focus: FocusHandle,
    pub hue: Entity<SliderState>,
    pub alpha: Entity<SliderState>,
    key: &'static str,
    explorer: WeakEntity<Explorer>,
    _subscriptions: Vec<Subscription>,
}

impl ColorEditorState {
    pub fn new(
        key: &'static str,
        value: Rgba,
        explorer: WeakEntity<Explorer>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let draft = Hsva::from_rgba(value);
        let hue = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(1.)
                .step(0.01)
                .default_value(draft.h)
        });
        let alpha = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(1.)
                .step(0.01)
                .default_value(draft.a)
        });
        let subscriptions = [(&hue, true), (&alpha, false)]
            .into_iter()
            .map(|(slider, is_hue)| {
                cx.subscribe_in(slider, window, move |this, _, event, _, cx| {
                    let (SliderEvent::Change(value) | SliderEvent::Release(value)) = event;
                    if is_hue {
                        this.draft.h = value.start();
                    } else {
                        this.draft.a = value.start();
                    }
                    match event {
                        SliderEvent::Change(_) => this.interacting = true,
                        SliderEvent::Release(_) => this.commit(cx),
                    }
                    cx.notify();
                })
            })
            .collect();
        Self {
            draft,
            source: color_hex(value),
            interacting: false,
            plane_dragging: false,
            plane_bounds: Bounds::default(),
            plane_focus: cx.focus_handle(),
            hue_focus: cx.focus_handle(),
            alpha_focus: cx.focus_handle(),
            hue,
            alpha,
            key,
            explorer,
            _subscriptions: subscriptions,
        }
    }

    pub fn sync(&mut self, value: Rgba, window: &mut Window, cx: &mut Context<Self>) {
        self.source = color_hex(value);
        self.draft = Hsva::from_rgba(value);
        self.hue
            .update(cx, |slider, cx| slider.set_value(self.draft.h, window, cx));
        self.alpha
            .update(cx, |slider, cx| slider.set_value(self.draft.a, window, cx));
        cx.notify();
    }

    pub fn pick(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let bounds = self.plane_bounds;
        self.draft.s = ((position.x - bounds.left()) / bounds.size.width).clamp(0., 1.);
        self.draft.v = 1. - ((position.y - bounds.top()) / bounds.size.height).clamp(0., 1.);
        cx.notify();
    }

    pub fn commit(&mut self, cx: &mut Context<Self>) {
        self.interacting = false;
        self.plane_dragging = false;
        if self.key == "accentColor" {
            self.draft.a = 1.;
        }
        // 保留 HSV 草稿：黑色与灰色仍能继续沿原来的色相拖动。
        let hex = color_hex(self.draft.rgba());
        self.source = hex.clone();
        let _ = self.explorer.update(cx, |this, cx| {
            if this.settings.string(self.key) != hex {
                this.set_setting(self.key, hex.into(), cx);
            }
        });
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::Hsva;
    use crate::theme::{color_hex, parse_rgba};

    #[test]
    fn hsv_plane_corners_and_alpha_are_exact() {
        let base = Hsva {
            h: 1. / 3.,
            s: 1.,
            v: 1.,
            a: 0.3,
        };
        assert_eq!(color_hex(base.rgba()), "#00FF004D");
        assert_eq!(color_hex(Hsva { s: 0., ..base }.rgba()), "#FFFFFF4D");
        assert_eq!(color_hex(Hsva { v: 0., ..base }.rgba()), "#0000004D");
    }

    #[test]
    fn hsv_conversion_preserves_rgba_and_handles_achromatic_colors() {
        for hex in [
            "#648BB94D",
            "#FFFFFF",
            "#00000000",
            "#808080",
            "#FF004480",
            "#00FF00",
            "#0000FF",
        ] {
            let c = parse_rgba(hex).unwrap();
            assert_eq!(color_hex(Hsva::from_rgba(c).rgba()), color_hex(c));
        }
    }
}
