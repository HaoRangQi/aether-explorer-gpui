use super::*;
use crate::views::icon;
use gpui_kit::prelude::*;
use gpui_kit_material::prelude::*;
use serde_json::Value;

fn label(key: &str) -> String {
    match key {
        "mode" => crate::i18n::text("主题模式", "Theme"),
        "fontSize" => crate::i18n::text("字号", "Font size"),
        "fontWeight" => crate::i18n::text("字重", "Font weight"),
        _ => crate::i18n::text("壁纸", "Wallpaper"),
    }
}
fn value(value: &Value) -> String {
    match value.as_str() {
        Some("light") => crate::i18n::text("浅色", "Light"),
        Some("dark") => crate::i18n::text("深色", "Dark"),
        Some("auto") => crate::i18n::text("跟随系统", "System"),
        Some("") => crate::i18n::text("无", "None"),
        Some(text) => text.into(),
        None => value.to_string(),
    }
}
fn difference(diff: &aether_core::ai::SettingsDiff) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .gap_1()
        .py_2()
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(label(&diff.key)),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(format!("{} → {}", value(&diff.before), value(&diff.after))),
        )
        .into_any_element()
}

fn history_difference(diff: &aether_core::ai::SettingsDiff) -> AnyElement {
    let cell = |text: String| {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(text)
    };
    div()
        .flex()
        .items_center()
        .gap_3()
        .py_1()
        .text_size(px(13.))
        .child(
            div()
                .w(px(72.))
                .flex_none()
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(label(&diff.key)),
        )
        .child(cell(value(&diff.before)).text_color(color(ColorRole::ON_SURFACE_VARIANT)))
        .child(
            icon("arrow_forward")
                .size(px(16.))
                .color(color(ColorRole::ON_SURFACE_VARIANT)),
        )
        .child(cell(value(&diff.after)).font_weight(FontWeight::MEDIUM))
        .into_any_element()
}

impl Explorer {
    pub(crate) fn render_ai_content(&self, cx: &mut Context<Self>) -> AnyElement {
        let settings = self.ai_settings.scope;
        let history = self.ai_settings.history;
        let scope = div()
            .flex()
            .items_center()
            .gap_2()
            .children(
                [
                    (false, "ai-scope-files", self.t("文件", "Files")),
                    (
                        true,
                        "ai-scope-settings",
                        self.t("软件设置", "App settings"),
                    ),
                ]
                .into_iter()
                .map(|(selected, id, label)| {
                    crate::ui_test::probe(
                        id,
                        MaterialButton::new(id)
                            .variant(if !history && settings == selected {
                                ButtonVariant::Tonal
                            } else {
                                ButtonVariant::Text
                            })
                            .aria_selected(!history && settings == selected)
                            .button_size(ButtonSize::Small)
                            .child(label)
                            .disabled(self.ai_settings.committing)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.switch_ai_scope(selected, cx)
                            })),
                    )
                }),
            )
            .child(div().flex_1())
            .when(settings, |row| {
                row.child(crate::ui_test::probe(
                    "ai-settings-history",
                    MaterialButton::new("ai-settings-history")
                        .variant(if history {
                            ButtonVariant::Tonal
                        } else {
                            ButtonVariant::Text
                        })
                        .aria_selected(history)
                        .button_size(ButtonSize::Small)
                        .child(self.t("设置记录", "Settings history"))
                        .disabled(self.ai_settings.committing)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.invalidate_ai();
                            this.ai_settings.history = true;
                            this.refresh_settings_changes(cx);
                            cx.notify();
                        })),
                ))
            });
        let mut content = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(crate::ui_test::probe(
                "ai-dialog-title",
                div()
                    .pt_2()
                    .text_size(px(18.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.t("AI 助手", "AI assistant")),
            ))
            .child(scope);
        if history {
            return content
                .child(self.render_settings_change_history(cx))
                .into_any_element();
        }
        let scope_text = if settings {
            self.t("可调整主题、字号、字重和壁纸。仅向所选提供商发送这些偏好的当前值和你的要求。", "Change theme, font size, weight and wallpaper. Only these preferences and your request are sent to the selected provider.")
        } else {
            format!(
                "{} {} · {}",
                self.ai_file_sources().len(),
                self.t("项", "items"),
                if self.dialog_selection.is_empty() {
                    self.t("当前目录中显示的项目", "Visible items in this directory")
                } else {
                    self.t("当前选区", "Selected items")
                }
            )
        };
        content = content
            .when(self.dialog_busy, |d| {
                d.child(
                    super::super::expressive::wave_progress(
                        "ai-thinking",
                        self.t("正在准备计划", "Preparing your plan"),
                        None,
                    )
                    .growing_wave(std::time::Duration::from_secs(8))
                    .map(|element| crate::ui_test::probe("ai-thinking", element)),
                )
            })
            .child(
                div()
                    .p_3()
                    .rounded(px(16.))
                    .bg(color(ColorRole::SECONDARY_CONTAINER))
                    .text_size(px(13.))
                    .child(scope_text)
                    .when(!settings, |d| {
                        d.child(
                            div()
                                .w_full()
                                .min_w_0()
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(crate::app::location_display(
                                    self.dialog_location
                                        .as_ref()
                                        .unwrap_or(&self.tab().pane().location),
                                )),
                        )
                    }),
            )
            .child(self.render_ai_instruction(cx))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "先审阅差异，再确认执行。",
                        "Review the changes, then confirm.",
                    )),
            );
        if let Some(preview) = &self.ai_settings.preview {
            content = content.child(crate::ui_test::probe(
                "ai-settings-preview",
                div()
                    .id("ai-settings-preview")
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(preview.plan.summary().to_owned()),
                    )
                    .children(preview.plan.changes().iter().map(difference))
                    .when_some(preview.preview.clone(), |d, path| {
                        d.child(crate::ui_test::probe(
                            "ai-settings-wallpaper-image",
                            img(path)
                                .h(px(100.))
                                .flex_shrink_0()
                                .w_full()
                                .object_fit(ObjectFit::Cover)
                                .rounded(px(12.)),
                        ))
                    }),
            ));
        }
        if let Some(plan) = &self.ai_plan {
            if crate::views::archive::ai_uses_archive(plan) {
                content = content.child(self.render_archive_provider(true, cx));
            }
            content = content.child(
                div()
                    .id("ai-plan-preview")
                    .max_h(px(260.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(plan.summary.clone())
                    .children(
                        plan.preview()
                            .into_iter()
                            .map(|line| div().text_size(px(13.)).child(line)),
                    )
                    .children(
                        plan.risks()
                            .into_iter()
                            .map(|risk| div().text_color(color(ColorRole::ERROR)).child(risk)),
                    ),
            );
        }
        content.into_any_element()
    }

    fn render_settings_change_history(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("ai-settings-history-list")
            .max_h(px(350.))
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(16.))
            .when(self.ai_settings.records.is_empty(), |d| {
                d.child(self.t("尚无设置变更记录。", "No settings changes yet."))
            })
            .children(
                self.ai_settings
                    .records
                    .iter()
                    .enumerate()
                    .map(|(index, record)| {
                        let undo = record.id.clone();
                        let export = record.id.clone();
                        let timestamp =
                            chrono::DateTime::from_timestamp_millis(record.created_at_ms)
                                .map(|time| {
                                    time.with_timezone(&chrono::Local)
                                        .format("%m-%d %H:%M")
                                        .to_string()
                                })
                                .unwrap_or_default();
                        let status = if record.undone_by.is_some() {
                            self.t("已撤回", "Undone")
                        } else if record.undo_of.is_some() {
                            self.t("已恢复", "Restored")
                        } else {
                            self.t("已应用", "Applied")
                        };
                        crate::ui_test::probe(
                            ("ai-settings-record", index),
                            div()
                                .flex_shrink_0()
                                .min_w_0()
                                .p(px(16.))
                                .rounded(px(16.))
                                .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                                .border_1()
                                .border_color(color(ColorRole::OUTLINE_VARIANT))
                                .flex()
                                .flex_col()
                                .gap_3()
                                .child(
                                    div()
                                        .flex()
                                        .items_start()
                                        .gap_3()
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_size(px(15.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(record.summary.clone()),
                                        )
                                        .child(
                                            div()
                                                .flex_none()
                                                .px_2()
                                                .py_1()
                                                .rounded_full()
                                                .text_size(px(12.))
                                                .bg(color(ColorRole::SURFACE_CONTAINER_HIGHEST))
                                                .child(status),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                        .child(format!(
                                            "{timestamp} · r{} → r{}",
                                            record.before_revision, record.after_revision,
                                        )),
                                )
                                .child(crate::ui_test::probe(
                                    ("ai-settings-changes", index),
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .py_2()
                                        .border_t_1()
                                        .border_b_1()
                                        .border_color(color(ColorRole::OUTLINE_VARIANT))
                                        .children(record.changes.iter().map(history_difference)),
                                ))
                                .child(crate::ui_test::probe(
                                    ("ai-settings-actions", index),
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_2()
                                        .child(crate::ui_test::probe(
                                            ("ai-settings-undo", index),
                                            MaterialButton::new(("ai-settings-undo", index))
                                                .variant(ButtonVariant::Tonal)
                                                .button_size(ButtonSize::Small)
                                                .icon(icon("undo"))
                                                .child(self.t("撤回…", "Undo…"))
                                                .disabled(
                                                    self.dialog_busy
                                                        || record.undone_by.is_some()
                                                        || record.undo_of.is_some(),
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.preview_settings_undo(undo.clone(), cx)
                                                })),
                                        ))
                                        .child(crate::ui_test::probe(
                                            ("ai-settings-backup", index),
                                            MaterialButton::new(("ai-settings-backup", index))
                                                .variant(ButtonVariant::Text)
                                                .button_size(ButtonSize::Small)
                                                .child(self.t(
                                                    "导出变更前配置",
                                                    "Export previous settings",
                                                ))
                                                .disabled(self.dialog_busy)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.export_settings_change(export.clone(), cx)
                                                })),
                                        )),
                                )),
                        )
                    }),
            )
            .into_any_element()
    }
}
