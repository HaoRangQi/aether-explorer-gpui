use super::*;
use crate::state::{location_title, projection, projection::Row};

impl Explorer {
    pub(crate) fn render_palette_preview(
        &self,
        id: &str,
        tokens: theme::WorkbenchTokens,
    ) -> AnyElement {
        let backed = tokens.workspace != tokens.app;
        div()
            .w_full()
            .min_w_0()
            .p_2()
            .rounded(px(14.))
            .bg(tokens.app)
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .when(backed, |row| {
                        row.bg(tokens.panel).rounded(px(7.)).px_2().py_1()
                    })
                    .text_size(crate::theme::text_size(12.))
                    .child(
                        div()
                            .text_color(tokens.secondary)
                            .child(self.t("背景", "Background")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_color(if backed { tokens.text } else { tokens.icon })
                            .child(
                                div()
                                    .size(px(10.))
                                    .rounded_full()
                                    .bg(tokens.icon)
                                    .map(|mark| {
                                        crate::ui_test::probe(
                                            format!("theme-preview-accent:{id}"),
                                            mark,
                                        )
                                    }),
                            )
                            .child(self.t("强调", "Accent")),
                    ),
            )
            .child(
                div()
                    .min_w_0()
                    .p_1()
                    .rounded(px(10.))
                    .bg(tokens.panel)
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .h(px(28.))
                            .px_2()
                            .flex()
                            .items_center()
                            .text_size(crate::theme::text_size(12.))
                            .text_color(tokens.text)
                            .child(self.t("内容", "Content")),
                    )
                    .child(
                        div()
                            .h(px(28.))
                            .px_2()
                            .rounded(px(7.))
                            .bg(tokens.selected_bg)
                            .text_color(tokens.selected_fg)
                            .text_size(crate::theme::text_size(12.))
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("check").size(px(14.)).color(tokens.selected_fg))
                            .child(self.t("选中", "Selected"))
                            .map(|row| {
                                crate::ui_test::probe(format!("theme-preview-selected:{id}"), row)
                            }),
                    )
                    .map(|panel| crate::ui_test::probe(format!("theme-preview-panel:{id}"), panel)),
            )
            .map(|preview| crate::ui_test::probe(format!("theme-preview-app:{id}"), preview))
    }

    pub(super) fn render_theme_preview(&self) -> AnyElement {
        let tokens = theme::tokens();
        let pane = self.tab().pane();
        let name = theme::active_palette(&self.settings)
            .map(|palette| palette.name.clone())
            .or_else(|| {
                theme::SEEDS
                    .iter()
                    .find(|(_, seed)| *seed == self.seed)
                    .map(|(name, _)| tr(name))
            })
            .unwrap_or_else(|| self.t("自定义", "Custom"));
        let location = tr(&location_title(&pane.location));
        let entries = pane
            .projected
            .rows
            .iter()
            .enumerate()
            .filter_map(|(row, item)| match item {
                Row::Entry(index) => pane.entries.get(*index).map(|entry| {
                    (
                        entry.clone(),
                        pane.selection.selected.contains(&entry.key),
                        self.settings.bool("alternatingFileRows")
                            && pane
                                .projected
                                .alternating_rows
                                .get(row)
                                .copied()
                                .unwrap_or(false),
                    )
                }),
                Row::Header(_) => None,
            })
            .take(3)
            .collect::<Vec<_>>();
        let empty = entries.is_empty();
        let mut files = div().w_full().min_w_0().flex().flex_col().gap_1();
        for (index, (entry, selected, alternate)) in entries.into_iter().enumerate() {
            files = files.child(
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
                    .bg(if selected {
                        tokens.selected_bg
                    } else if alternate {
                        gpui_kit_material::tokens::state::layer(tokens.panel, tokens.text, 0.035)
                    } else {
                        tokens.panel
                    })
                    .child(
                        self.cached_thumbnail_element(&entry, 18.)
                            .unwrap_or_else(|| self.file_icon_element(&entry, 18.)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(crate::theme::text_size(13.))
                            .child(entry.display_name.clone()),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(crate::theme::text_size(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(tr(&projection::kind_label(&entry))),
                    )
                    .map(|row| crate::ui_test::probe(("settings-preview-file", index), row)),
            );
        }
        if empty {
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
                    .child(div().text_size(crate::theme::text_size(13.)).child(self.t(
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
                                    .text_size(crate::theme::text_size(13.))
                                    .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                                    .text_color(tokens.text)
                                    .child(location),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded_full()
                                    .bg(tokens.selected_bg)
                                    .text_color(tokens.selected_fg)
                                    .text_size(crate::theme::text_size(11.))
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
                            .text_size(crate::theme::text_size(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(if self.dark {
                                self.t("深色主题 · 当前配色", "Dark · Current palette")
                            } else {
                                self.t("浅色主题 · 当前配色", "Light · Current palette")
                            }),
                    )
                    .child(
                        div()
                            .text_size(crate::theme::text_size(30.))
                            .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(crate::theme::text_size(12.))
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
