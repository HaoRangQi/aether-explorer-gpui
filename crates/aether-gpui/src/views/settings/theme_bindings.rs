use super::*;
use aether_core::settings::theme_bindings::ThemeBinding;

impl Explorer {
    pub(super) fn render_theme_bindings(&self, cx: &mut Context<Self>) -> AnyElement {
        let bindings = self.settings.theme_bindings().unwrap_or_default();
        let mut view = div()
            .min_w_0()
            .flex()
            .flex_wrap()
            .gap_3()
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
            let title = self.t(
                if dark { "深色主题" } else { "浅色主题" },
                if dark { "Dark theme" } else { "Light theme" },
            );
            let slot_view = div()
                .flex_basis(px(288.))
                .flex_grow(1.)
                .min_w_0()
                .px_3()
                .py(px(10.))
                .rounded(px(12.))
                .border_1()
                .border_color(color(ColorRole::ON_SURFACE).opacity(if active {
                    0.36
                } else {
                    0.14
                }))
                .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            icon(if dark { "dark_mode" } else { "light_mode" })
                                .size(px(17.))
                                .color(color(ColorRole::ON_SURFACE_VARIANT)),
                        )
                        .child(
                            div()
                                .text_size(theme::text_size(13.))
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(title.clone()),
                        )
                        .when(active, |header| {
                            header.child(
                                div()
                                    .text_size(theme::text_size(12.))
                                    .font_weight(theme::font_weight(FontWeight::MEDIUM))
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .text_color(color(ColorRole::ON_SURFACE))
                                    .child(icon("check").size(px(14.)))
                                    .child(self.t("使用中", "Active")),
                            )
                        }),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .size(px(18.))
                                .flex_shrink_0()
                                .rounded(px(5.))
                                .border_1()
                                .border_color(color(ColorRole::OUTLINE_VARIANT))
                                .bg(swatch),
                        )
                        .child(crate::ui_test::probe(
                            format!("theme-binding-name-{slot}"),
                            div()
                                .id(format!("theme-binding-name-{slot}"))
                                .flex_1()
                                .max_w(px(185.))
                                .min_w_0()
                                .truncate()
                                .text_size(theme::text_size(15.))
                                .font_weight(theme::font_weight(FontWeight::MEDIUM))
                                .role(accesskit::Role::Label)
                                .aria_label(name.clone())
                                .child(name),
                        ))
                        .child(
                            MaterialButton::new(format!("theme-bind-current-{slot}"))
                                .variant(ButtonVariant::Outlined)
                                .tone(ButtonTone::Neutral)
                                .h(px(34.))
                                .px_3()
                                .flex_shrink_0()
                                .accessibility_label(format!(
                                    "{title} · {}",
                                    self.t("使用当前配色", "Use current palette")
                                ))
                                .child(self.t("使用当前配色", "Use current"))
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
                                    crate::ui_test::probe(
                                        format!("theme-bind-current-{slot}"),
                                        button,
                                    )
                                }),
                        )
                        .child(
                            IconButton::new(
                                format!("theme-bind-reset-{slot}"),
                                icon("restart_alt"),
                                format!("{title} · {}", self.t("恢复默认绑定", "Reset binding")),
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
            view = view.child(crate::ui_test::probe(
                format!("theme-binding-slot-{slot}"),
                slot_view,
            ));
        }
        view.map(|view| self.setting_anchor("themeBindings", view))
            .into_any_element()
    }
}
