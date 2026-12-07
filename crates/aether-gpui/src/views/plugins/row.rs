use super::*;

/// 各类插件共享布局，安装来源与生命周期操作仍由各自的 Registry 决定。
pub(super) fn plugin_row(
    id: &str,
    icon_name: &str,
    title: impl IntoElement,
    description: impl Into<SharedString>,
    status: Option<String>,
    actions: impl IntoElement,
) -> AnyElement {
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
                        .map(|view| crate::ui_test::probe(format!("plugin-row-title:{id}"), view)),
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
