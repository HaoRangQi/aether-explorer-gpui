use super::*;
use crate::state::projection::format_size;

impl Explorer {
    pub(super) fn render_sidebar_storage(&self, cx: &mut Context<Self>) -> AnyElement {
        let volume = self.volumes.iter().find(|volume| volume.is_root);
        let ratio = volume.map(|volume| {
            let used = volume.total_bytes.saturating_sub(volume.available_bytes);
            (used as f32 / volume.total_bytes.max(1) as f32).clamp(0., 1.)
        });
        let selected = self.page == Page::Storage;
        let tokens = self.navigation_tokens();
        let ink = if selected {
            tokens.selected_fg
        } else {
            tokens.text
        };
        let surface = if selected {
            tokens.selected_bg
        } else {
            tokens.panel
        };
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_2()
            .child(
                MaterialButton::new("storage")
                    .variant(ButtonVariant::Text)
                    .button_size(ButtonSize::Medium)
                    .shape(ButtonShape::Square)
                    .w_full()
                    .h_auto()
                    .min_h(px(100.))
                    .p_3()
                    .rounded(px(16.))
                    .bg(surface)
                    .hover(move |style| {
                        style.bg(gpui_kit_material::tokens::state::hovered(surface, ink))
                    })
                    .text_color(ink)
                    .accessibility_label(self.t("存储空间", "Storage"))
                    .aria_selected(selected)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.activate_sidebar(&Destination::Storage, window, cx);
                    }))
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(icon("hard_drive").size(px(17.)).color(ink))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(self.t("存储空间", "Storage")),
                                    )
                                    .when_some(ratio, |d, ratio| {
                                        d.child(
                                            div()
                                                .text_size(px(11.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(format!("{:.0}%", ratio * 100.)),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .h(px(6.))
                                    .rounded_full()
                                    .overflow_hidden()
                                    .bg(tokens.inset)
                                    .child(
                                        div()
                                            .h_full()
                                            .w(relative(ratio.unwrap_or(0.)))
                                            .rounded_full()
                                            .bg(color(ColorRole::PRIMARY)),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .line_height(px(16.))
                                    .text_color(if selected { ink } else { tokens.secondary })
                                    .flex()
                                    .flex_col()
                                    .child(
                                        volume
                                            .map(|volume| {
                                                format!(
                                                    "{} / {}",
                                                    format_size(Some(
                                                        volume
                                                            .total_bytes
                                                            .saturating_sub(volume.available_bytes)
                                                    )),
                                                    format_size(Some(volume.total_bytes)),
                                                )
                                            })
                                            .unwrap_or_else(|| {
                                                self.t(
                                                    "正在读取磁盘信息…",
                                                    "Loading volume information…",
                                                )
                                            }),
                                    )
                                    .when_some(volume, |d, volume| {
                                        d.child(format!(
                                            "{} {}",
                                            self.t("可用", "Free"),
                                            format_size(Some(volume.available_bytes))
                                        ))
                                    }),
                            ),
                    )
                    .map(|element| crate::ui_test::probe("storage", element)),
            )
            .child(self.sidebar_item(
                SidebarRow::action(
                    "history",
                    "restore",
                    self.t("操作历史", "Operation history"),
                    Destination::History,
                ),
                false,
                cx,
            ))
            .into_any_element()
    }
}
