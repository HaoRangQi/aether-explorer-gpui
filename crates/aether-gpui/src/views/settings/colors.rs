use super::*;
use gpui_kit::base::{ColorPickerState, slider::SliderEvent};

struct SettingColorState {
    picker: Entity<ColorPickerState>,
    source: String,
    interacting: bool,
    _subscriptions: Vec<Subscription>,
}

fn color_hex(value: impl Into<Rgba>) -> String {
    let value = value.into();
    let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u8;
    format!(
        "#{:02X}{:02X}{:02X}",
        channel(value.r),
        channel(value.g),
        channel(value.b),
    )
}

impl Explorer {
    pub(super) fn setting_color(
        &mut self,
        key: &'static str,
        label: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tokens = theme::tokens();
        let value = match key {
            "accentColor" => rgb(self.seed),
            "colorIcon" => tokens.icon,
            "colorSelectedFg" => tokens.selected_fg,
            "colorSelectedBg" => tokens.selected_bg,
            "colorHoverFg" => tokens.hover_fg,
            "colorHoverBg" => tokens.hover_bg,
            "colorPanelBg" => tokens.panel,
            "colorTextPrimary" => tokens.text,
            "colorTextSecondary" => tokens.secondary,
            "colorBorder" => tokens.border,
            "colorDivider" => tokens.divider,
            "colorShadow" => tokens.shadow,
            "colorActiveIconBg" => tokens.active_icon,
            "colorTagSelected" => tokens.selected_tag,
            "colorSearchBg" => tokens.search,
            "colorAppBg" => tokens.app,
            _ => unreachable!("unsupported color setting"),
        };
        let value = self
            .settings
            .values
            .get(key)
            .and_then(Value::as_str)
            .and_then(theme::parse_hex)
            .map(rgb)
            .unwrap_or(value);
        let source = color_hex(value);
        let explorer = cx.entity().downgrade();
        let state = window.use_keyed_state(
            format!("settings-color-state-{key}"),
            cx,
            |window, cx: &mut Context<SettingColorState>| {
                let picker = cx.new(|cx| ColorPickerState::new(window, cx).default_value(value));
                picker.update(cx, |picker, cx| picker.sync_pending_value(window, cx));
                let sliders = picker.read(cx).sliders().clone();
                let subscriptions = [sliders.hue(), sliders.saturation(), sliders.lightness()]
                    .into_iter()
                    .map(|slider| {
                        let explorer = explorer.clone();
                        cx.subscribe_in(slider, window, move |this, _, event, _, cx| {
                            match event {
                                SliderEvent::Change(_) => this.interacting = true,
                                SliderEvent::Release(_) => {
                                    this.interacting = false;
                                    let sliders = this.picker.read(cx).sliders();
                                    let color = hsla(
                                        sliders.hue().read(cx).value().start(),
                                        sliders.saturation().read(cx).value().start(),
                                        sliders.lightness().read(cx).value().start(),
                                        1.,
                                    );
                                    let hex = color_hex(color);
                                    this.source = hex.clone();
                                    let _ = explorer.update(cx, |this, cx| {
                                        if this.settings.string(key) != hex {
                                            this.set_setting(key, hex.into(), cx);
                                        }
                                    });
                                }
                            }
                            cx.notify();
                        })
                    })
                    .collect();
                SettingColorState {
                    picker,
                    source: source.clone(),
                    interacting: false,
                    _subscriptions: subscriptions,
                }
            },
        );
        let picker = state.read(cx).picker.clone();
        if !state.read(cx).interacting && state.read(cx).source != source {
            state.update(cx, |state, cx| {
                state.source = source;
                state
                    .picker
                    .update(cx, |picker, cx| picker.set_value(value, window, cx));
            });
        }
        let expanded =
            window.use_keyed_state("settings-active-color", cx, |_, _| None::<&'static str>);
        let open = *expanded.read(cx) == Some(key);
        if picker.read(cx).is_open() != open {
            picker.update(cx, |picker, cx| picker.set_open(open, cx));
        }
        let displayed = picker
            .read(cx)
            .displayed_color()
            .unwrap_or_else(|| value.into());
        let hex = color_hex(displayed);
        let customized = self.settings.values.get(key).is_some_and(Value::is_string);
        let label = if key == "accentColor" {
            self.t("自定义强调色", "Custom accent")
        } else {
            tr(label)
        };
        let mut row = Self::settings_control()
            .px_2()
            .py_1()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        MaterialButton::new(format!("settings-color-{key}"))
                            .variant(ButtonVariant::Text)
                            .tone(ButtonTone::Neutral)
                            .flex_1()
                            .min_w_0()
                            .min_h(px(48.))
                            .h_auto()
                            .px_1()
                            .py_2()
                            .justify_start()
                            .gap_2()
                            .accessibility_label(format!("{label} · {hex}"))
                            .child(
                                div()
                                    .size(px(26.))
                                    .flex_shrink_0()
                                    .rounded_full()
                                    .border_1()
                                    .border_color(color(ColorRole::OUTLINE_VARIANT))
                                    .bg(displayed),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_size(crate::theme::text_size(14.))
                                            .truncate()
                                            .child(label),
                                    )
                                    .child(
                                        div()
                                            .id(format!("settings-color-value-{key}"))
                                            .role(accesskit::Role::Label)
                                            .aria_label(hex.clone())
                                            .text_size(crate::theme::text_size(12.))
                                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(hex)
                                            .map(|value| {
                                                crate::ui_test::probe(
                                                    format!("settings-color-value-{key}"),
                                                    value,
                                                )
                                            }),
                                    ),
                            )
                            .child(
                                icon(if open { "expand_less" } else { "expand_more" })
                                    .size(px(20.)),
                            )
                            .on_click(cx.listener(move |_, _, _, cx| {
                                expanded.update(cx, |active, cx| {
                                    *active = if *active == Some(key) {
                                        None
                                    } else {
                                        Some(key)
                                    };
                                    cx.notify();
                                });
                                cx.notify();
                            }))
                            .map(|button| {
                                crate::ui_test::probe(format!("settings-color-{key}"), button)
                            }),
                    )
                    .when(key != "accentColor", |row| {
                        row.child(
                            IconButton::new(
                                format!("settings-color-reset-{key}"),
                                icon("restart_alt"),
                                self.t("跟随主题", "Use theme"),
                            )
                            .button_size(ButtonSize::Small)
                            .disabled(!customized)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_setting(key, Value::Null, cx);
                            }))
                            .map(|button| {
                                crate::ui_test::probe(format!("settings-color-reset-{key}"), button)
                            }),
                        )
                    }),
            );
        if open {
            let sliders = picker.read(cx).sliders().clone();
            let mut controls = div().min_w_0().px_2().pb_3().flex().flex_col().gap_3();
            for (name, zh, en, slider) in [
                ("hue", "色相", "Hue", sliders.hue()),
                ("saturation", "饱和度", "Saturation", sliders.saturation()),
                ("lightness", "明度", "Lightness", sliders.lightness()),
            ] {
                let hue = name == "hue";
                let format_value = move |value: f32| -> SharedString {
                    if hue {
                        format!("{:.0}°", value * 360.).into()
                    } else {
                        format!("{:.0}%", value * 100.).into()
                    }
                };
                let label = self.t(zh, en);
                controls = controls.child(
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
                                .child(label.clone())
                                .child(format_value(slider.read(cx).value().start())),
                        )
                        .child(
                            MaterialSlider::new(slider, label)
                                .id(format!("settings-color-{key}-{name}"))
                                .size(SliderSize::XSmall)
                                .format(format_value)
                                .map(|slider| {
                                    crate::ui_test::probe(
                                        format!("settings-color-{key}-{name}"),
                                        slider,
                                    )
                                }),
                        ),
                );
            }
            row = row.child(gpui_kit_material::motion::disclosure(
                format!("settings-color-expand-{key}"),
                true,
                controls,
            ));
        }
        row.into_any_element()
    }
}
