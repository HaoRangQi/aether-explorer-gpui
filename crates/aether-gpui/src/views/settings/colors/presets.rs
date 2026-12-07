use super::*;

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
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let background = theme::transparency::is_background(key);
        div()
            .flex()
            .flex_wrap()
            .gap_1()
            .children(
                [
                    ("solid", "不透明", "Opaque", 1.0),
                    ("glass", "透明玻璃", "Glass", 0.16),
                    ("clear", "全透明", "Clear", 0.0),
                ]
                .into_iter()
                .filter(|(id, _, _, _)| {
                    *id != "glass" || (background && self.material_glass_available())
                })
                .map(|(id, zh, en, alpha)| {
                    MaterialButton::new(format!("settings-color-{key}-{id}"))
                        .variant(ButtonVariant::Tonal)
                        .tone(ButtonTone::Neutral)
                        .h(px(32.))
                        .px_2()
                        .child(self.t(zh, en))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let mut updates =
                                vec![(key, Value::String(color_hex(value.alpha(alpha))))];
                            if background && alpha < 1.0 {
                                // 背景共享现有玻璃源，去掉根底布后由各颜色自己的 alpha 控制。
                                updates.extend([
                                    ("enableLiquidGlass", Value::Bool(true)),
                                    ("transparency", 0.into()),
                                    ("liquidGlassAutoContrast", Value::Bool(false)),
                                ]);
                            }
                            this.preference_batch(updates, cx);
                        }))
                        .map(|button| {
                            crate::ui_test::probe(format!("settings-color-{key}-{id}"), button)
                        })
                }),
            )
            .into_any_element()
    }
}
