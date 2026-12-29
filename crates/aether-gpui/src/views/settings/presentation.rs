use super::*;

impl Explorer {
    pub(crate) fn settings_surface() -> Div {
        div()
            .w_full()
            .flex_shrink_0()
            .min_w_0()
            .p_3()
            .rounded(px(18.))
            .bg(color(ColorRole::SURFACE_CONTAINER_LOWEST))
            .flex()
            .flex_col()
            .gap_2()
    }
    pub(crate) fn settings_control() -> Div {
        div()
            .w_full()
            .min_w_0()
            .px_3()
            .py_2()
            .rounded(px(14.))
            .bg(color(ColorRole::SURFACE_CONTAINER_LOWEST))
    }
    pub(super) fn settings_section(&self, symbol: &str, zh: &'static str, en: &'static str) -> Div {
        div()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .px_1()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        icon(symbol)
                            .size(px(20.))
                            .color(color(ColorRole::ON_SURFACE_VARIANT)),
                    )
                    .child(
                        div()
                            .text_size(crate::theme::text_size(16.))
                            .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                            .child(self.t(zh, en)),
                    ),
            )
    }
    pub(in crate::views) fn settings_connected_rows() -> Div {
        div()
            .w_full()
            .min_w_0()
            .rounded(px(18.))
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap(px(2.))
    }
    pub(super) fn settings_grid(window: &Window) -> Div {
        let columns = if window.viewport_size().width >= px(1120.) {
            3
        } else {
            2
        };
        div().w_full().min_w_0().grid().grid_cols(columns).gap_2()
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
                        .text_size(crate::theme::text_size(16.))
                        .font_weight(crate::theme::font_weight(FontWeight::SEMIBOLD))
                        .child(self.t(zh, en)),
                ),
        )
    }
    pub(crate) fn section_title(&self, zh: &'static str, en: &'static str) -> AnyElement {
        div()
            .pt_1()
            .text_size(crate::theme::text_size(16.))
            .font_weight(crate::theme::font_weight(FontWeight::SEMIBOLD))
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
        self.setting_switch_on(Self::settings_control(), key, label, description, cx)
    }
    pub(super) fn connected_setting_switch(
        &self,
        key: &'static str,
        label: &'static str,
        description: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.setting_switch_on(
            Self::settings_control().rounded(px(0.)).px_3().py_2(),
            key,
            label,
            description,
            cx,
        )
    }
    fn setting_switch_on(
        &self,
        row: Div,
        key: &'static str,
        label: &'static str,
        description: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        row.flex()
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
                            .text_size(crate::theme::text_size(15.))
                            .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                            .child(tr(label)),
                    )
                    .child(
                        div()
                            .text_size(crate::theme::text_size(13.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(tr(description)),
                    ),
            )
            .child(
                div().flex_shrink_0().child(
                    MaterialSwitch::new(key, tr(label))
                        .disabled(
                            self.sidebar_shell()
                                && matches!(key, "verticalTabs" | "verticalTabsCollapsed"),
                        )
                        .checked(if key == "verticalTabs" {
                            self.vertical_tabs()
                        } else {
                            self.settings.bool(key)
                        })
                        .on_change(cx.listener(move |this, on: &bool, _, cx| {
                            this.set_setting(key, (*on).into(), cx)
                        }))
                        .map(|element| crate::ui_test::probe(key, element)),
                ),
            )
            .map(|row| crate::ui_test::probe(format!("settings-row-{key}"), row))
            .map(|row| self.setting_anchor(key, row))
    }
}
