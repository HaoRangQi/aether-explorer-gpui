use super::*;

impl Explorer {
    pub(super) fn render_file_zoom_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut controls = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.setting_switch(
                "wheelZoomEnabled",
                "按住修饰键并滚轮缩放",
                "按住 Command / Ctrl 并滚动调整文件视图大小；关闭后滚轮只负责滚动。",
                cx,
            ))
            .child(
                div()
                    .text_size(crate::theme::text_size(12.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "以下尺寸对应 100% 缩放。",
                        "These dimensions apply at 100% zoom.",
                    )),
            );
        for (id, zh, en, settings) in [
            (
                "list",
                "列表",
                "List",
                &[("listZoom", "列表缩放"), ("listDensity", "列表密度")][..],
            ),
            (
                "grid",
                "网格",
                "Grid",
                &[
                    ("gridZoom", "网格缩放"),
                    ("gridWidth", "网格宽度"),
                    ("gridHeight", "网格高度"),
                    ("gridGap", "网格间距"),
                ][..],
            ),
            (
                "columns",
                "分栏",
                "Columns",
                &[
                    ("columnZoom", "分栏缩放"),
                    ("columnWidth", "分栏宽度"),
                    ("columnHeight", "分栏条目高度"),
                ][..],
            ),
        ] {
            let mut sliders = Self::settings_grid(window);
            for &(key, label) in settings {
                sliders = sliders.child(self.setting_slider(key, label, window, cx));
            }
            let mut group = div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_3()
                .border_t_1()
                .border_color(color(ColorRole::OUTLINE_VARIANT))
                .pt_3()
                .child(self.section_title(zh, en))
                .child(sliders);
            if id == "grid" {
                group = group.child(self.setting_switch(
                    "mediaGridLinked",
                    "媒体网格使用常规尺寸",
                    "关闭后为图片和视频使用独立的网格尺寸",
                    cx,
                ));
                if !self.settings.bool("mediaGridLinked") {
                    group = group.child(
                        Self::settings_grid(window)
                            .child(self.setting_slider(
                                "mediaGridWidth",
                                "媒体网格宽度",
                                window,
                                cx,
                            ))
                            .child(self.setting_slider(
                                "mediaGridHeight",
                                "媒体网格高度",
                                window,
                                cx,
                            )),
                    );
                }
            }
            controls = controls.child(crate::ui_test::probe(
                format!("settings-layout-{id}"),
                group,
            ));
        }
        controls.into_any_element()
    }
}
