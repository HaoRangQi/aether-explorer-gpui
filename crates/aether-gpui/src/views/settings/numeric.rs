use super::*;
use gpui_kit::base::slider::{SliderEvent, SliderState};

#[derive(Clone, Copy)]
struct NumericSetting {
    min: f32,
    max: f32,
    step: f32,
    default: f32,
    unit: &'static str,
}

impl NumericSetting {
    fn for_key(key: &str) -> Self {
        let (min, max, step, default, unit) = match key {
            "listZoom" | "columnZoom" => (70., 200., 10., 100., "%"),
            "gridZoom" => (50., 200., 10., 100., "%"),
            "listDensity" => (0., 3., 1., 1., "density"),
            "gridWidth" => (100., 400., 1., 144., "px"),
            "gridHeight" => (100., 400., 1., 152., "px"),
            "gridGap" => (4., 64., 1., 12., "px"),
            "columnWidth" => (200., 600., 1., 260., "px"),
            "columnHeight" => (40., 120., 1., 44., "px"),
            "verticalTabsWidth" => (120., 300., 4., 180., "dp"),
            "mediaGridWidth" => (100., 800., 1., 144., "px"),
            "mediaGridHeight" => (100., 800., 1., 152., "px"),
            "transparency" => (0., 100., 1., 100., "%"),
            "liquidGlassRange" => (0., 100., 1., 60., "%"),
            "wallpaperBlur" => (0., 100., 1., 0., "%"),
            "aiOpsHistoryRetentionDays" => (1., 90., 1., 7., "days"),
            "fontSize" => (12., 20., 1., 14., "px"),
            "fontWeight" => (300., 700., 100., 400., "weight"),
            _ => unreachable!("No slider presentation for {key}"),
        };
        Self {
            min,
            max,
            step,
            default,
            unit,
        }
    }

    fn format(self, value: f32, chinese: bool) -> String {
        match self.unit {
            "density" => tr(["宽松", "标准", "紧凑", "极致"][value.round().clamp(0., 3.) as usize]),
            "weight" => match value as i32 {
                300 => {
                    if chinese {
                        "细体"
                    } else {
                        "Light"
                    }
                }
                400 => {
                    if chinese {
                        "常规"
                    } else {
                        "Regular"
                    }
                }
                500 => {
                    if chinese {
                        "中等"
                    } else {
                        "Medium"
                    }
                }
                600 => {
                    if chinese {
                        "半粗"
                    } else {
                        "Semibold"
                    }
                }
                _ => {
                    if chinese {
                        "粗体"
                    } else {
                        "Bold"
                    }
                }
            }
            .into(),
            "%" => format!("{value:.0}%"),
            "days" if chinese => format!("{value:.0} 天"),
            "days" if value == 1. => "1 day".into(),
            "dp" if chinese => format!("{value:.0} dp"),
            unit => format!("{value:.0} {unit}"),
        }
    }

    fn saved(self, settings: &aether_core::Settings, key: &str) -> f32 {
        if self.unit == "density" {
            ["relaxed", "normal", "compact", "ultra"]
                .iter()
                .position(|value| *value == settings.string(key))
                .unwrap_or(1) as f32
        } else {
            settings.number(key) as f32
        }
    }

    fn preference(self, value: f32) -> serde_json::Value {
        if self.unit == "density" {
            ["relaxed", "normal", "compact", "ultra"][value.round().clamp(0., 3.) as usize].into()
        } else {
            (value.round() as i32).into()
        }
    }
}

struct NumericControl {
    slider: Entity<SliderState>,
    subscription: Option<Subscription>,
    saved_value: f32,
    dragging: bool,
}

impl Explorer {
    pub(crate) fn setting_slider(
        &mut self,
        key: &'static str,
        label: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let spec = NumericSetting::for_key(key);
        let saved = spec.saved(&self.settings, key);
        let control = window.use_keyed_state(format!("settings-numeric-{key}"), cx, |_, cx| {
            NumericControl {
                slider: cx.new(|_| {
                    SliderState::new()
                        .min(spec.min)
                        .max(spec.max)
                        .step(spec.step)
                        .default_value(saved)
                }),
                subscription: None,
                saved_value: saved,
                dragging: false,
            }
        });
        let slider = control.read(cx).slider.clone();
        if control.read(cx).subscription.is_none() {
            let state = control.downgrade();
            let subscription = cx.subscribe_in(&slider, window, move |this, _, event, _, cx| {
                let Some(state) = state.upgrade() else {
                    return;
                };
                match event {
                    SliderEvent::Change(_) => {
                        this.ai_settings.drafts.insert(key);
                        state.update(cx, |state, _| state.dragging = true);
                    }
                    SliderEvent::Release(value) => {
                        this.ai_settings.drafts.remove(key);
                        let value = spec.preference(value.end());
                        if !this.reconcile_settings_draft(cx)
                            && this.settings.values.get(key) != Some(&value)
                        {
                            this.set_setting(key, value, cx);
                        }
                        state.update(cx, |state, _| {
                            state.dragging = false;
                            state.saved_value = spec.saved(&this.settings, key);
                        });
                    }
                }
                cx.notify();
            });
            control.update(cx, |control, _| control.subscription = Some(subscription));
        }
        // 导入、重置和其他入口的改动跟随唯一 Settings；拖动草稿留在控件内。
        if !control.read(cx).dragging && control.read(cx).saved_value != saved {
            slider.update(cx, |slider, cx| slider.set_value(saved, window, cx));
            control.update(cx, |control, _| control.saved_value = saved);
        }
        let value = slider.read(cx).value().end();
        let chinese = self.language == Language::Chinese;
        let reset_slider = slider.clone();
        Self::settings_control()
            .px_3()
            .py_2()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(crate::theme::text_size(14.))
                            .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                            .child(tr(label)),
                    )
                    .child(crate::ui_test::probe(
                        format!("settings-slider-value-{key}"),
                        div()
                            .id(format!("settings-slider-value-{key}"))
                            .role(accesskit::Role::Label)
                            .aria_label(spec.format(value, chinese))
                            .text_size(crate::theme::text_size(14.))
                            .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                            .text_color(color(ColorRole::PRIMARY))
                            .child(spec.format(value, chinese)),
                    ))
                    .child(
                        IconButton::new(
                            format!("settings-slider-reset-{key}"),
                            icon("restart_alt"),
                            self.t("恢复默认", "Reset to default"),
                        )
                        .button_size(ButtonSize::Small)
                        .disabled(value == spec.default)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            reset_slider.update(cx, |slider, cx| {
                                slider.set_value(spec.default, window, cx)
                            });
                            control.update(cx, |state, _| {
                                state.dragging = false;
                                state.saved_value = spec.default;
                            });
                            this.set_setting(key, spec.preference(spec.default), cx);
                        }))
                        .map(|button| {
                            crate::ui_test::probe(format!("settings-slider-reset-{key}"), button)
                        }),
                    ),
            )
            .child(
                MaterialSlider::new(&slider, tr(label))
                    .id(format!("settings-slider-{key}"))
                    .size(SliderSize::XSmall)
                    .stops(spec.step > 1. || key == "listDensity")
                    .format(move |value| spec.format(value, chinese).into())
                    .map(|slider| crate::ui_test::probe(format!("settings-slider-{key}"), slider)),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_size(crate::theme::text_size(12.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(spec.format(spec.min, chinese))
                    .child(spec.format(spec.max, chinese)),
            )
            .map(|row| self.setting_anchor(key, row))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::NumericSetting;

    #[test]
    fn slider_limits_and_defaults_match_saved_preferences() {
        let defaults = aether_core::Settings::default();
        for key in [
            "listZoom",
            "gridZoom",
            "columnZoom",
            "gridWidth",
            "gridHeight",
            "gridGap",
            "columnWidth",
            "columnHeight",
            "mediaGridWidth",
            "mediaGridHeight",
            "transparency",
            "liquidGlassRange",
            "wallpaperBlur",
            "aiOpsHistoryRetentionDays",
            "fontSize",
            "fontWeight",
        ] {
            let spec = NumericSetting::for_key(key);
            assert_eq!(defaults.number(key), spec.default as f64, "{key}");
            for value in [spec.min, spec.max, spec.default] {
                assert!(
                    defaults.clone().set(key, (value as i32).into()).is_ok(),
                    "{key}={value}"
                );
            }
            for value in [spec.min - 1., spec.max + 1.] {
                assert!(
                    defaults.clone().set(key, (value as i32).into()).is_err(),
                    "{key}={value}"
                );
            }
            assert_eq!((spec.max - spec.min) % spec.step, 0.);
        }
    }

    #[test]
    fn numeric_values_display_their_units() {
        assert_eq!(
            NumericSetting::for_key("gridZoom").format(110., true),
            "110%"
        );
        assert_eq!(
            NumericSetting::for_key("gridGap").format(12., false),
            "12 px"
        );
        let days = NumericSetting::for_key("aiOpsHistoryRetentionDays");
        assert_eq!(days.format(7., true), "7 天");
        assert_eq!(days.format(1., false), "1 day");
        assert_eq!(days.format(7., false), "7 days");
    }

    #[test]
    fn density_slider_preserves_the_four_string_preferences() {
        let mut settings = aether_core::Settings::default();
        let spec = NumericSetting::for_key("listDensity");
        assert_eq!(spec.saved(&settings, "listDensity"), spec.default);
        for (index, name) in ["relaxed", "normal", "compact", "ultra"]
            .into_iter()
            .enumerate()
        {
            let value = spec.preference(index as f32);
            assert_eq!(value, serde_json::json!(name));
            settings.set("listDensity", value).unwrap();
            assert_eq!(spec.saved(&settings, "listDensity"), index as f32);
        }
        assert_eq!(spec.preference(spec.default), serde_json::json!("normal"));
    }
}
