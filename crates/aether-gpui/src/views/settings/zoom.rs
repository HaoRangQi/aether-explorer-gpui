use super::*;

impl Explorer {
    pub(super) fn render_file_zoom_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut controls = Self::settings_connected_rows();
        for (key, label) in [
            ("listZoom", "列表"),
            ("gridZoom", "网格"),
            ("columnZoom", "分栏"),
        ] {
            controls = controls.child(self.setting_slider(key, label, window, cx));
        }
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.section_title("文件视图缩放", "File view zoom"))
            .child(controls)
            .into_any_element()
    }
}
