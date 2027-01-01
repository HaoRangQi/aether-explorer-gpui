use super::*;
use aether_core::settings::shortcuts::SHORTCUTS;
use std::collections::BTreeSet;
mod content;
mod windows;

pub(super) fn heading<'a>(zh: &'a str, en: &'a str) -> (&'a str, &'a str) {
    if cfg!(windows) {
        windows::heading(zh, en)
    } else {
        (zh, en)
    }
}

pub(super) fn entries() -> impl Iterator<Item = (&'static str, &'static str)> {
    content::TOPICS
        .iter()
        .flat_map(|topic| topic.rows.iter().map(|&(zh, en, _, _)| (zh, en)))
}

impl Explorer {
    pub(super) fn render_operation_guide(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let expanded = self
            .settings_search
            .guide_expanded
            .get_or_insert_with(|| cx.new(|_| BTreeSet::from([0usize])))
            .clone();
        if let Some((super::search_catalog::Reveal::Guide, key)) =
            self.settings_search.reveal.take()
            && let Some(index) = content::TOPICS
                .iter()
                .position(|topic| topic.rows.iter().any(|row| row.0 == key))
        {
            expanded.update(cx, |open, _| {
                open.insert(index);
            });
        }
        let all_open = expanded.read(cx).len() == content::TOPICS.len() + 1;
        let all = expanded.clone();
        let mut guide = div().w_full().min_w_0().flex().flex_col().gap_3().child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    MaterialButton::new("guide-expand-all")
                        .variant(ButtonVariant::Tonal)
                        .child(self.t(
                            if all_open {
                                "收起全部"
                            } else {
                                "展开全部"
                            },
                            if all_open {
                                "Collapse all"
                            } else {
                                "Expand all"
                            },
                        ))
                        .on_click(cx.listener(move |_, _, _, cx| {
                            all.update(cx, |open, cx| {
                                *open = if all_open {
                                    BTreeSet::new()
                                } else {
                                    (0..=content::TOPICS.len()).collect()
                                };
                                cx.notify();
                            });
                            cx.notify();
                        }))
                        .map(|button| crate::ui_test::probe("guide-expand-all", button)),
                )
                .child(
                    MaterialButton::new("guide-customize-shortcuts")
                        .variant(ButtonVariant::Text)
                        .icon(icon("keyboard"))
                        .child(self.t("修改快捷键", "Customize shortcuts"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.show_shortcut_settings(window, cx)
                        }))
                        .map(|button| crate::ui_test::probe("guide-customize-shortcuts", button)),
                ),
        );
        for index in 0..=content::TOPICS.len() {
            let open = expanded.read(cx).contains(&index);
            let state = expanded.clone();
            let (symbol, title) = if let Some(topic) = content::TOPICS.get(index) {
                let (zh, en) = heading(topic.zh, topic.en);
                (topic.symbol, self.t(zh, en))
            } else {
                ("keyboard", self.t("当前快捷键", "Current shortcuts"))
            };
            let header = MaterialButton::new(("guide-topic", index))
                .variant(ButtonVariant::Text)
                .w_full()
                .min_w_0()
                .min_h(px(48.))
                .justify_start()
                .px_2()
                .gap_3()
                .aria_expanded(open)
                .accessibility_label(title.clone())
                .icon(icon(symbol))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(theme::text_size(16.))
                        .font_weight(theme::font_weight(FontWeight::MEDIUM))
                        .child(title),
                )
                .child(icon(if open { "expand_less" } else { "expand_more" }))
                .on_click(cx.listener(move |_, _, _, cx| {
                    state.update(cx, |open, cx| {
                        if !open.remove(&index) {
                            open.insert(index);
                        }
                        cx.notify();
                    });
                    cx.notify();
                }));
            let mut section = Self::settings_surface()
                .p_2()
                .gap_0()
                .child(crate::ui_test::probe(("guide-topic", index), header));
            if open {
                let mut rows = div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .px_3()
                    .pt_2()
                    .pb_3();
                if let Some(topic) = content::TOPICS.get(index) {
                    for &(zh, en, description_zh, description_en) in topic.rows {
                        let (label_zh, label_en) = heading(zh, en);
                        let title = self.t(label_zh, label_en);
                        let body = if cfg!(windows) {
                            windows::description(zh, description_zh, description_en)
                        } else {
                            self.t(description_zh, description_en)
                        };
                        rows = rows.child(
                            self.setting_anchor(
                                zh,
                                div()
                                    .min_w_0()
                                    .px_2()
                                    .py_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .id(format!("guide-entry-{zh}"))
                                            .role(accesskit::Role::Label)
                                            .aria_label(title.clone())
                                            .text_size(theme::text_size(14.))
                                            .font_weight(theme::font_weight(FontWeight::MEDIUM))
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .text_size(theme::text_size(14.))
                                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(body),
                                    ),
                            ),
                        );
                    }
                } else {
                    let os = cx.platform_info().os;
                    rows = rows.child(div().text_size(theme::text_size(14.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t("这里显示你的实际按键配置。文件快捷键在文件区生效，文本输入框使用自己的编辑快捷键。", "These are your current bindings. File shortcuts apply in the file area; text inputs retain their editing shortcuts.")));
                    for command in SHORTCUTS {
                        let keys = crate::views::shortcuts::labels(command, &self.settings, os)
                            .collect::<Vec<_>>()
                            .join(" / ");
                        rows = rows.child(
                            div()
                                .id(format!("guide-shortcut-{}", command.id))
                                .role(accesskit::Role::Label)
                                .aria_label(format!("{}: {}", self.t(command.zh, command.en), keys))
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .text_size(theme::text_size(14.))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(180.))
                                        .child(self.t(command.zh, command.en)),
                                )
                                .child(
                                    div()
                                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                        .child(if keys.is_empty() {
                                            self.t("未设置", "Unassigned")
                                        } else {
                                            keys
                                        }),
                                ),
                        );
                    }
                }
                section = section.child(crate::ui_test::probe(("guide-content", index), rows));
            }
            guide = guide.child(section);
        }
        crate::ui_test::probe("settings-operation-guide", guide)
    }
}
