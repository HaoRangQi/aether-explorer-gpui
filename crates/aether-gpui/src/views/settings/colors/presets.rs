use super::*;
use aether_core::material_plugins::{ColorPreset, MaterialRegistry};

pub(in crate::views::settings) fn swatch(value: Rgba) -> AnyElement {
    div()
        .size(px(26.))
        .flex_shrink_0()
        .relative()
        .overflow_hidden()
        .rounded_full()
        .border_1()
        .border_color(color(ColorRole::OUTLINE_VARIANT))
        .bg(rgb(0xffffff))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size(px(13.))
                .bg(rgb(0xc9c9c9)),
        )
        .child(
            div()
                .absolute()
                .bottom_0()
                .right_0()
                .size(px(13.))
                .bg(rgb(0xc9c9c9)),
        )
        .child(div().absolute().inset_0().bg(value))
        .into_any_element()
}

impl Explorer {
    pub(super) fn color_surface_presets(
        &self,
        key: &'static str,
        value: Rgba,
        presets: Vec<(&str, &ColorPreset)>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let background = theme::transparency::is_background(key);
        let button = |id: String| {
            MaterialButton::new(id)
                .variant(ButtonVariant::Tonal)
                .tone(ButtonTone::Neutral)
                .h(px(32.))
                .px_2()
        };
        div()
            .flex()
            .flex_wrap()
            .gap_1()
            .children(
                [
                    ("solid", "不透明", "Opaque", 1.0),
                    ("clear", "全透明", "Clear", 0.0),
                ]
                .into_iter()
                .map(|(id, zh, en, alpha)| {
                    button(format!("settings-color-{key}-{id}"))
                        .child(self.t(zh, en))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !background || this.material_glass_available() {
                                this.apply_surface_color(
                                    key,
                                    value.alpha(alpha),
                                    (background && alpha == 0.).then_some(0),
                                    cx,
                                );
                            }
                        }))
                        .map(|button| {
                            crate::ui_test::probe(format!("settings-color-{key}-{id}"), button)
                        })
                }),
            )
            .children(presets.into_iter().map(|(owner, preset)| {
                let probe = format!("settings-color-{key}-preset:{owner}:{}", preset.id);
                let label = crate::i18n::text(&preset.label, &preset.english);
                let owner = owner.to_owned();
                let spec = preset.clone();
                let tint = spec.color.as_deref().and_then(parse_rgba);
                button(probe.clone())
                    .when_some(tint, |button, tint| {
                        button.child(div().size(px(12.)).rounded_full().bg(tint))
                    })
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        // 指针按下后，另一个窗口可能已经替换或停用了贡献。
                        let registry = MaterialRegistry::from_settings(&this.settings);
                        if registry
                            .selected_color_presets(&this.settings)
                            .is_some_and(|items| items.contains(&(owner.as_str(), &spec)))
                        {
                            let applied = tint.unwrap_or(value).alpha(f32::from(spec.alpha) / 100.);
                            this.apply_surface_color(key, applied, spec.surface_opacity, cx);
                        }
                    }))
                    .map(|button| crate::ui_test::probe(probe, button))
            }))
            .into_any_element()
    }

    fn apply_surface_color(
        &mut self,
        key: &'static str,
        color: Rgba,
        surface_opacity: Option<u8>,
        cx: &mut Context<Self>,
    ) {
        let mut updates = vec![(key, Value::String(color_hex(color)))];
        if let Some(opacity) = surface_opacity {
            updates.extend([
                ("enableLiquidGlass", Value::Bool(true)),
                ("transparency", opacity.into()),
                ("liquidGlassAutoContrast", Value::Bool(false)),
            ]);
        }
        self.preference_batch(updates, cx);
    }
}
