use super::*;
use crate::state::ViewMode;
use aether_core::settings::FILE_ZOOM_MAX;

impl Explorer {
    pub(super) fn render_file_zoom_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.section_title("文件视图缩放", "File view zoom"))
            .children(
                [
                    (ViewMode::List, "view_list", "列表", "List"),
                    (ViewMode::Grid, "grid_view", "网格", "Grid"),
                    (ViewMode::Columns, "view_column", "分栏", "Columns"),
                ]
                .into_iter()
                .enumerate()
                .map(|(index, (mode, symbol, zh, en))| {
                    let percent = self.settings.number(mode.zoom_key()) as i32;
                    let minimum = mode.minimum_zoom_percent();
                    let label = self.t(zh, en);
                    Self::settings_control()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(icon(symbol).size(px(20.)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(14.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(label.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(
                                    IconButton::new(
                                        ("zoom-out", index),
                                        icon("remove"),
                                        format!("{label} −10%"),
                                    )
                                    .button_size(ButtonSize::Small)
                                    .disabled(percent <= minimum)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.step_view_zoom(mode, -1, cx)
                                    }))
                                    .map(|button| {
                                        crate::ui_test::probe(("zoom-out", index), button)
                                    }),
                                )
                                .child(
                                    MaterialButton::new(("zoom-reset", index))
                                        .variant(ButtonVariant::Tonal)
                                        .button_size(ButtonSize::Small)
                                        .min_w(px(76.))
                                        .accessibility_label(format!(
                                            "{label} {percent}% · {}",
                                            self.t("恢复 100%", "Reset to 100%")
                                        ))
                                        .child(format!("{percent}%"))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.set_setting(mode.zoom_key(), 100.into(), cx)
                                        }))
                                        .map(|button| {
                                            crate::ui_test::probe(("zoom-reset", index), button)
                                        }),
                                )
                                .child(
                                    IconButton::new(
                                        ("zoom-in", index),
                                        icon("add"),
                                        format!("{label} +10%"),
                                    )
                                    .button_size(ButtonSize::Small)
                                    .disabled(percent >= FILE_ZOOM_MAX)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.step_view_zoom(mode, 1, cx)
                                    }))
                                    .map(|button| {
                                        crate::ui_test::probe(("zoom-in", index), button)
                                    }),
                                ),
                        )
                }),
            )
            .into_any_element()
    }
}
