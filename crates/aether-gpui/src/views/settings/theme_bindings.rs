use super::*;
use aether_core::settings::theme_bindings::ThemeBinding;

impl Explorer {
    pub(super) fn render_theme_bindings(&self, cx: &mut Context<Self>) -> AnyElement {
        let bindings = self.settings.theme_bindings().unwrap_or_default();
        let mut view = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .pt_3()
            .border_t_1()
            .border_color(color(ColorRole::OUTLINE_VARIANT).opacity(0.35));
        for dark in [false, true] {
            let slot = if dark { "dark" } else { "light" };
            let binding = bindings.get(dark);
            let swatch = binding
                .colors
                .get("colorAppBg")
                .map(String::as_str)
                .or(binding.surface_seed.as_deref())
                .unwrap_or(&binding.accent_color);
            let swatch = theme::parse_rgba(swatch).unwrap_or_else(|| rgb(0));
            let active = self.dark == dark;
            let name = if theme::SEEDS.iter().any(|(name, _)| *name == binding.name) {
                tr(&binding.name)
            } else {
                binding.name.clone()
            };
            view = view.child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .py_1()
                    .child(
                        div()
                            .size(px(16.))
                            .rounded(px(4.))
                            .border_1()
                            .border_color(color(ColorRole::OUTLINE_VARIANT))
                            .bg(swatch),
                    )
                    .child(
                        div()
                            .w(px(64.))
                            .text_size(theme::text_size(13.))
                            .child(self.t(
                                if dark { "深色使用" } else { "浅色使用" },
                                if dark { "Dark uses" } else { "Light uses" },
                            )),
                    )
                    .child(crate::ui_test::probe(
                        format!("theme-binding-name-{slot}"),
                        div()
                            .id(format!("theme-binding-name-{slot}"))
                            .flex_1()
                            .min_w(px(80.))
                            .truncate()
                            .text_size(theme::text_size(14.))
                            .font_weight(theme::font_weight(FontWeight::MEDIUM))
                            .role(accesskit::Role::Label)
                            .aria_label(name.clone())
                            .child(name),
                    ))
                    .when(active, |row| {
                        row.child(
                            icon("check")
                                .size(px(16.))
                                .color(color(ColorRole::ON_SURFACE_VARIANT)),
                        )
                    })
                    .child(
                        MaterialButton::new(format!("theme-bind-current-{slot}"))
                            .variant(ButtonVariant::Text)
                            .tone(ButtonTone::Neutral)
                            .h(px(36.))
                            .px_2()
                            .child(self.t("使用当前配色", "Use current palette"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let mut next = this.settings.clone();
                                let name = this
                                    .settings
                                    .theme_bindings()
                                    .ok()
                                    .map(|b| b.get(this.dark).name.clone());
                                match next.remember_theme_binding(dark, name.as_deref()) {
                                    Ok(()) => this.set_setting(
                                        "themeBindings",
                                        next.values["themeBindings"].clone(),
                                        cx,
                                    ),
                                    Err(error) => {
                                        this.error = Some(crate::i18n::display_error(error));
                                        cx.notify();
                                    }
                                }
                            }))
                            .map(|button| {
                                crate::ui_test::probe(format!("theme-bind-current-{slot}"), button)
                            }),
                    )
                    .child(
                        IconButton::new(
                            format!("theme-bind-reset-{slot}"),
                            icon("restart_alt"),
                            self.t("恢复默认绑定", "Reset binding"),
                        )
                        .button_size(ButtonSize::Small)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Ok(mut bindings) = this.settings.theme_bindings() {
                                if dark {
                                    bindings.dark = ThemeBinding::base(true);
                                } else {
                                    bindings.light = ThemeBinding::base(false);
                                }
                                if let Ok(value) = serde_json::to_value(bindings) {
                                    this.set_setting("themeBindings", value, cx);
                                }
                            }
                        }))
                        .map(|button| {
                            crate::ui_test::probe(format!("theme-bind-reset-{slot}"), button)
                        }),
                    ),
            );
        }
        view.child(
            div()
                .pt_1()
                .text_size(theme::text_size(12.))
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t(
                    if self.dark {
                        "正在调整深色主题：在下方选配色会自动更新深色绑定。"
                    } else {
                        "正在调整浅色主题：在下方选配色会自动更新浅色绑定。"
                    },
                    if self.dark {
                        "Editing the dark theme. Choosing a palette below updates its binding."
                    } else {
                        "Editing the light theme. Choosing a palette below updates its binding."
                    },
                )),
        )
        .map(|view| self.setting_anchor("themeBindings", view))
        .into_any_element()
    }
}
