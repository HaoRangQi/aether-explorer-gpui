use super::*;

/// 各类插件共享布局，安装来源与生命周期操作仍由各自的 Registry 决定。
impl Explorer {
    #[allow(clippy::too_many_arguments)] // 同一行的内容与动作插槽，六类插件共用。
    pub(super) fn plugin_row(
        &self,
        id: &str,
        icon_name: &str,
        title: impl IntoElement,
        description: impl Into<SharedString>,
        status: Option<String>,
        actions: impl IntoElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected_id = id.to_owned();
        let probe = format!("plugin-check:{id}");
        div()
            .min_w_0()
            .min_h(px(88.))
            .flex_shrink_0()
            .p_3()
            .flex()
            .items_center()
            .gap_3()
            .rounded(px(12.))
            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
            .child(
                MaterialCheckbox::new(probe.clone(), self.t("选择插件", "Select plugin"))
                    .show_label(false)
                    .state(if self.plugin_editor.checked.contains(id) {
                        CheckboxState::Checked
                    } else {
                        CheckboxState::Unchecked
                    })
                    .disabled(self.plugin_workbench.busy)
                    .on_change(cx.listener(move |this, checked, _, cx| {
                        if *checked == CheckboxState::Checked {
                            this.plugin_editor.checked.insert(selected_id.clone());
                        } else {
                            this.plugin_editor.checked.remove(&selected_id);
                        }
                        cx.notify();
                    }))
                    .map(|view| crate::ui_test::probe(probe, view)),
            )
            .child(
                div().flex_shrink_0().child(
                    icon(icon_name)
                        .size(px(24.))
                        .color(color(ColorRole::PRIMARY)),
                ),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .min_w_0()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title)
                            .map(|view| {
                                crate::ui_test::probe(format!("plugin-row-title:{id}"), view)
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(description.into()),
                    )
                    .when_some(status, |view, status| {
                        view.child(
                            div()
                                .text_size(px(12.))
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(status),
                        )
                    }),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .child(actions)
                    .map(|view| crate::ui_test::probe(format!("plugin-row-actions:{id}"), view)),
            )
            .map(|view| crate::ui_test::probe(format!("plugin-row:{id}"), view))
            .into_any_element()
    }
}
