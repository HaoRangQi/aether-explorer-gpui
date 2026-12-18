use super::*;
use crate::theme::{color_hex, parse_rgba};
use state::ColorEditorState;
mod plane;
mod presets;
mod state;
mod tracks;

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
            .and_then(parse_rgba)
            .unwrap_or(value);
        let source = color_hex(value);
        let explorer = cx.entity().downgrade();
        let state =
            window.use_keyed_state(format!("settings-color-state-{key}"), cx, |window, cx| {
                ColorEditorState::new(key, value, explorer, window, cx)
            });
        if !state.read(cx).interacting && state.read(cx).source != source {
            state.update(cx, |state, cx| state.sync(value, window, cx));
        }
        let expanded = self
            .settings_search
            .active_color
            .get_or_insert_with(|| cx.new(|_| None::<&'static str>))
            .clone();
        let open = *expanded.read(cx) == Some(key);
        let displayed = state.read(cx).draft.rgba();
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
                            .child(presets::swatch(displayed))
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
            let mut controls = div().min_w_0().px_2().pb_3().flex().flex_col().gap_3();
            controls = controls.child(plane::plane(
                key,
                self.t(
                    "调色盘 · 左右调整浓淡，上下调整明暗",
                    "Color palette · Left/right saturation, up/down brightness",
                ),
                &state,
                window,
                cx,
            ));
            controls = controls.child(tracks::color_track(
                key,
                "hue",
                self.t("色相", "Hue"),
                &state,
                window,
                cx,
            ));
            let presets = if theme::transparency::is_background(key) {
                self.assets.materials.selected_color_presets(&self.settings)
            } else {
                Some(Vec::new())
            };
            if key != "accentColor"
                && let Some(presets) = presets
            {
                controls = controls.child(tracks::color_track(
                    key,
                    "alpha",
                    self.t("不透明度", "Opacity"),
                    &state,
                    window,
                    cx,
                ));
                controls = controls.child(self.color_surface_presets(key, displayed, presets, cx));
            }
            row = row.child(gpui_kit_material::motion::disclosure(
                format!("settings-color-expand-{key}"),
                true,
                controls,
            ));
        }
        self.setting_anchor(key, row)
    }
}
