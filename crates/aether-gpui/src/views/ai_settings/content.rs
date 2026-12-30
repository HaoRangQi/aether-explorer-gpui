use super::{Scope, *};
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
        let settings = self.ai_settings.scope == Scope::Software;
        let history = self.ai_settings.history;
        let scope = div()
            .pt_2()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(crate::ui_test::probe(
                "ai-dialog-title",
                div()
                    .flex_1()
                    .text_size(px(21.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.t("智能操作", "Smart Actions")),
            ))
            .children(
                [
                    (
                        Scope::Organize,
                        "ai-scope-files",
                        self.t("智能整理", "Smart Organize"),
                    ),
                    (
                        Scope::Find,
                        "ai-scope-find",
                        self.t("智能查找", "Smart Find"),
                    ),
                    (
                        Scope::Folders,
                        "ai-scope-folders",
                        self.t("目录工具", "Folder tools"),
                    ),
                    (
                        Scope::Software,
                        "ai-scope-settings",
                        self.t("软件操作", "App actions"),
                    ),
                ]
                .into_iter()
                .map(|(selected, id, label)| {
                    crate::ui_test::probe(
                        id,
                        MaterialButton::new(id)
                            .variant(if !history && self.ai_settings.scope == selected {
                                ButtonVariant::Filled
                            } else {
                                ButtonVariant::Text
                            })
                            .aria_selected(!history && self.ai_settings.scope == selected)
                            .button_size(ButtonSize::Small)
                            .labeled(label)
                            .disabled(self.ai_settings.committing)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this.ai_settings.scope == selected && !this.ai_settings.history {
                                    return;
                                }
                                this.switch_ai_scope(selected, cx);
                                if selected == Scope::Find {
                                    this.form["smart-query"].focus_handle(cx).focus(window, cx);
                                }
                            })),
                    )
                }),
            )
            .when(settings, |row| {
                row.child(crate::ui_test::probe(
                    "ai-settings-history",
                    MaterialButton::new("ai-settings-history")
                        .variant(if history {
                            ButtonVariant::Filled
                        } else {
                            ButtonVariant::Text
                        })
                        .aria_selected(history)
                        .button_size(ButtonSize::Small)
                        .labeled(self.t("设置记录", "Settings history"))
                        .disabled(self.ai_settings.committing)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.invalidate_ai();
                            this.ai_settings.history = true;
                            this.refresh_settings_changes(cx);
                            cx.notify();
                        })),
                ))
            });
        let mut content = div().flex().flex_col().gap_3().child(scope);
        if history {
            return content
                .child(self.render_settings_change_history(cx))
                .into_any_element();
        }
        if self.ai_settings.scope == Scope::Folders {
            return content
                .child(self.render_folder_tools(cx))
                .into_any_element();
        }
        if self.ai_settings.scope == Scope::Find {
            return content.child(self.render_search(cx)).into_any_element();
        }
        if !settings {
            return content.child(self.render_organizer(cx)).into_any_element();
        }
        if self.ai_settings.preview.is_none() && !self.dialog_busy {
            content = content.child(self.render_shortcuts(cx));
            if self.ai_settings.quick.is_some() {
                return content.into_any_element();
            }
            let provider = self.organize_provider();
            content = content.child(
                super::review::row()
                    .mt_2()
                    .child(icon("auto_awesome").size(px(18.)))
                    .child(self.t("用 AI 调整外观", "Customize appearance with AI"))
                    .when_some(provider, |row, p| {
                        row.child(
                            super::review::muted()
                                .min_w_0()
                                .truncate()
                                .child(format!("{} · {}", p.name, p.model)),
                        )
                    }),
            );
            if provider.is_none() {
                return content
                    .child(self.render_ai_instruction(cx))
                    .child(super::review::muted().child(self.t(
                        "配置模型后，可预览主题、字号、字重和壁纸的变化。",
                        "Set up a model to preview theme, font size, weight and wallpaper changes.",
                    )))
                    .child(self.setup_provider_button(cx))
                    .into_any_element();
            }
        }
        let scope_text=self.t("可调整主题、字号、字重和壁纸。仅向所选提供商发送这些偏好的当前值和你的要求。", "Change theme, font size, weight and wallpaper. Only these preferences and your request are sent to the selected provider.");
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
            .when(self.ai_settings.preview.is_none(), |d| {
                d.child(super::review::muted().child(scope_text))
            })
            .when(!self.previewing_settings_undo(), |d| {
                d.child(self.render_ai_instruction(cx))
            });
        if let Some(preview) = &self.ai_settings.preview {
            content = content.child(crate::ui_test::probe(
                "ai-settings-preview",
                div()
                    .id("ai-settings-preview")
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .when_some(preview.sample.as_ref(), |d, sample| {
                        d.child(sample.render())
                    })
                    .rounded(px(16.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .p_3()
                    .children(preview.plan.changes().iter().map(|diff| {
                        if diff.key == "wallpaperUrl" {
                            return super::review::muted()
                                .child(format!(
                                    "{}: {} → {}",
                                    label(&diff.key),
                                    value(&diff.before),
                                    value(&diff.after)
                                ))
                                .into_any_element();
                        }
                        history_difference(diff)
                    }))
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
                                                .labeled(self.t("撤回…", "Undo…"))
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
                                                .labeled(self.t(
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
