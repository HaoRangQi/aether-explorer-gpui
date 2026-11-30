use super::*;

impl Explorer {
    pub(crate) fn settings_surface() -> Div {
        div()
            .w_full()
            .flex_shrink_0()
            .min_w_0()
            .p_5()
            .rounded(px(24.))
            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
            .flex()
            .flex_col()
            .gap_3()
    }
    pub(crate) fn settings_control() -> Div {
        div()
            .w_full()
            .min_w_0()
            .px_4()
            .py_3()
            .rounded(px(14.))
            .bg(color(ColorRole::SURFACE_CONTAINER))
    }
    pub(in crate::views) fn settings_group(
        &self,
        symbol: &str,
        zh: &'static str,
        en: &'static str,
    ) -> Div {
        Self::settings_surface().child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .pb_1()
                .child(
                    icon(symbol)
                        .size(px(20.))
                        .color(color(ColorRole::ON_SURFACE_VARIANT)),
                )
                .child(
                    div()
                        .text_size(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(self.t(zh, en)),
                ),
        )
    }
    pub(crate) fn section_title(&self, zh: &'static str, en: &'static str) -> AnyElement {
        div()
            .pt_3()
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(self.t(zh, en))
            .into_any_element()
    }
    pub(crate) fn setting_switch(
        &self,
        key: &'static str,
        label: &'static str,
        description: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        Self::settings_control()
            .flex()
            .items_center()
            .gap_4()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(tr(label)),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(tr(description)),
                    ),
            )
            .child(
                div().flex_shrink_0().child(
                    MaterialSwitch::new(key, tr(label))
                        .checked(self.settings.bool(key))
                        .on_change(cx.listener(move |this, on: &bool, _, cx| {
                            this.set_setting(key, (*on).into(), cx)
                        }))
                        .map(|element| crate::ui_test::probe(key, element)),
                ),
            )
            .map(|row| crate::ui_test::probe(format!("settings-row-{key}"), row))
    }
    pub(crate) fn setting_input(
        &mut self,
        key: &'static str,
        label: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.setting_inputs.contains_key(key) {
            let value = self
                .settings
                .values
                .get(key)
                .map(|v| {
                    v.as_str().map(str::to_owned).unwrap_or_else(|| {
                        if v.is_null() {
                            String::new()
                        } else {
                            v.to_string()
                        }
                    })
                })
                .unwrap_or_default();
            let input = cx.new(|cx| {
                let mut state = InputState::new(window, cx);
                state.set_value(value, window, cx);
                state
            });
            let subscription = cx.subscribe_in(&input, window, move |this, input, event, _, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let text = input.read(cx).value().to_string();
                    let numeric = this.settings.values.get(key).is_some_and(Value::is_number);
                    let value = if numeric {
                        match text.parse::<f64>() {
                            Ok(n) => Value::from(n),
                            Err(_) => {
                                this.error = Some(tr("请输入有效数字"));
                                cx.notify();
                                return;
                            }
                        }
                    } else if key.starts_with("color") && text.is_empty() {
                        Value::Null
                    } else {
                        Value::String(text)
                    };
                    this.set_setting(key, value, cx);
                }
            });
            self.setting_subscriptions.insert(key.into(), subscription);
            self.setting_inputs.insert(key.into(), input);
        }
        TextField::new(key, &self.setting_inputs[key])
            .label(tr(label))
            .density(TextFieldDensity::Compact)
            .outlined()
            .shape(TextFieldShape::Rounded)
            .min_w_0()
            .w_full()
            .map(|field| crate::ui_test::probe(format!("settings-input-{key}"), field))
    }
}
