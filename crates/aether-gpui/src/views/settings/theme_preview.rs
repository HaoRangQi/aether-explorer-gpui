use super::*;
use crate::state::{location_title, projection};

impl Explorer {
    pub(super) fn render_theme_preview(&self) -> AnyElement {
        let tokens = theme::tokens();
        let pane = self.tab().pane();
        let name = theme::SEEDS
            .iter()
            .find(|(_, seed)| *seed == self.seed)
            .map(|(name, _)| tr(name))
            .or_else(|| {
                theme::LEGACY_PALETTES
                    .iter()
                    .find(|(_, colors)| colors[0] == self.seed)
                    .map(|(name, _)| tr(name))
            })
            .unwrap_or_else(|| self.t("自定义", "Custom"));
        let mut files = div().w_full().min_w_0().flex().flex_col().gap_1();
        for (index, entry) in pane
            .projected
            .indices
            .iter()
            .take(3)
            .filter_map(|index| pane.entries.get(*index))
            .enumerate()
        {
            let selected = pane.selection.selected.contains(&entry.key);
            files =
                files.child(
                    div()
                        .h(px(34.))
                        .min_w_0()
                        .px_3()
                        .rounded(px(10.))
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_color(if selected {
                            tokens.selected_fg
                        } else {
                            tokens.text
                        })
                        .when(selected, |row| row.bg(tokens.selected_bg))
                        .child(icon(projection::icon_name(entry)).size(px(18.)).color(
                            if selected {
                                tokens.selected_fg
                            } else {
                                tokens.icon
                            },
                        ))
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .truncate()
                                .text_size(px(13.))
                                .child(entry.display_name.clone()),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(12.))
                                .text_color(if selected {
                                    tokens.selected_fg
                                } else {
                                    tokens.secondary
                                })
                                .child(tr(&projection::kind_label(entry))),
                        )
                        .map(|row| crate::ui_test::probe(("settings-preview-file", index), row)),
                );
        }
        if pane.projected.indices.is_empty() {
            files = files.child(
                div()
                    .h(px(106.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .text_color(tokens.secondary)
                    .child(icon("folder_open").size(px(26.)).color(tokens.icon))
                    .child(div().text_size(px(13.)).child(self.t(
                        "当前位置没有可显示的文件",
                        "No files to show in this location",
                    )))
                    .map(|empty| crate::ui_test::probe("settings-preview-empty", empty)),
            );
        }
        let workbench = div()
            .flex_1()
            .min_w(px(248.))
            .p_3()
            .rounded(px(24.))
            .bg(tokens.app)
            .child(
                div()
                    .min_w_0()
                    .rounded(px(16.))
                    .bg(tokens.panel)
                    .p_2()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .h(px(34.))
                            .min_w_0()
                            .px_3()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("folder_open").size(px(18.)).color(tokens.icon))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(tokens.text)
                                    .child(tr(&location_title(&pane.location))),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded_full()
                                    .bg(tokens.selected_bg)
                                    .text_color(tokens.selected_fg)
                                    .text_size(px(11.))
                                    .child(self.t("选中效果", "Selection")),
                            ),
                    )
                    .child(files),
            );
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_5()
            .child(
                div()
                    .w(px(156.))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(self.t("当前配色", "Current palette")),
                    )
                    .child(
                        div()
                            .text_size(px(30.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(format!("#{:06X}", self.seed)),
                    )
                    .child(
                        div()
                            .pt_2()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                MaterialShape::new(
                                    "theme-preview-primary",
                                    ShapeKind::Cookie7Sided,
                                )
                                .size(38.)
                                .color(ColorRole::PRIMARY),
                            )
                            .child(
                                MaterialShape::new("theme-preview-secondary", ShapeKind::Arch)
                                    .size(30.)
                                    .color(ColorRole::SECONDARY),
                            )
                            .child(
                                MaterialShape::new("theme-preview-tertiary", ShapeKind::Gem)
                                    .size(30.)
                                    .color(ColorRole::TERTIARY),
                            ),
                    ),
            )
            .child(workbench)
            .map(|view| crate::ui_test::probe("settings-theme-preview", view))
    }
}
