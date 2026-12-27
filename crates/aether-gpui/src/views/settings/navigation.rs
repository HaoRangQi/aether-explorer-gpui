//! 子项和搜索共用入口目录与跳转状态，展开状态只属于当前窗口。
use super::*;
use std::collections::BTreeSet;

impl Explorer {
    pub(super) fn render_settings_quick_access(&self, cx: &mut Context<Self>) -> AnyElement {
        let items = [
            (
                "settings-quick-appearance",
                0usize,
                "palette",
                "外观",
                "Style",
            ),
            (
                "settings-quick-files",
                1usize,
                "folder_open",
                "文件",
                "Files",
            ),
            ("settings-quick-tools", 2usize, "tune", "功能", "Features"),
            (
                "settings-quick-plugins",
                8usize,
                "extension",
                "插件",
                "Plugins",
            ),
        ];
        let mut links = div().w_full().min_w_0().grid().grid_cols(2).gap(px(2.));
        for (id, index, symbol, zh, en) in items {
            links = links.child(
                MaterialButton::new(id)
                    .variant(ButtonVariant::Text)
                    .w_full()
                    .min_w_0()
                    .h(px(36.))
                    .overflow_hidden()
                    .px_1()
                    .justify_start()
                    .gap_1()
                    .rounded(px(16.))
                    .icon(icon(symbol).size(px(18.)))
                    .child(div().min_w_0().flex_1().truncate().child(self.t(zh, en)))
                    .accessibility_label(self.t(SECTIONS[index].1, SECTIONS[index].2))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.settings_section = index;
                        this.clear_settings_search(window, cx);
                    }))
                    .map(|element| crate::ui_test::probe(id, element)),
            );
        }
        div()
            .id("settings-quick-access")
            .w_full()
            .min_w_0()
            .px_2()
            .pt_1()
            .pb_2()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .px_3()
                    .text_size(crate::theme::text_size(12.))
                    .font_weight(crate::theme::font_weight(FontWeight::SEMIBOLD))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t("常用", "Quick access")),
            )
            .child(links)
            .into_any_element()
    }

    pub(super) fn settings_category_navigation(
        &self,
        index: usize,
        expanded: &Entity<BTreeSet<usize>>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let (symbol, zh, en) = SECTIONS[index];
        let selected = index == self.settings_section;
        let ink = color(if selected {
            ColorRole::ON_SECONDARY_CONTAINER
        } else {
            ColorRole::ON_SURFACE_VARIANT
        });
        let open = expanded.read(cx).contains(&index);
        let toggles = expanded.clone();
        let mut rows = vec![
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    MaterialButton::new(("settings-section", index))
                        .variant(if selected {
                            ButtonVariant::Tonal
                        } else {
                            ButtonVariant::Text
                        })
                        .flex_1()
                        .min_w_0()
                        .h(px(40.))
                        .justify_start()
                        .px_3()
                        .gap_3()
                        .rounded(px(26.))
                        .text_size(crate::theme::text_size(14.))
                        .text_color(ink)
                        .child(crate::ui_test::probe(
                            ("settings-nav-mark", index),
                            crate::views::expressive::nav_mark(
                                ("settings-nav-mark-shape", index),
                                symbol,
                                selected,
                                ColorRole::PRIMARY,
                            ),
                        ))
                        .child(div().flex_1().min_w_0().truncate().child(self.t(zh, en)))
                        .accessibility_label(self.t(zh, en))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.settings_section = index;
                            this.clear_settings_search(window, cx);
                        }))
                        .map(|element| crate::ui_test::probe(("settings-section", index), element)),
                )
                .child(
                    IconButton::new(
                        format!("settings-expand-{index}"),
                        icon(if open { "expand_less" } else { "expand_more" })
                            .color(color(ColorRole::ON_SURFACE_VARIANT).opacity(0.58)),
                        format!(
                            "{} · {}",
                            self.t(zh, en),
                            self.t(
                                if open { "收起子项" } else { "展开子项" },
                                if open {
                                    "Collapse subitems"
                                } else {
                                    "Expand subitems"
                                }
                            )
                        ),
                    )
                    .button_size(ButtonSize::ExtraSmall)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        toggles.update(cx, |items, cx| {
                            if !items.remove(&index) {
                                items.insert(index);
                            }
                            cx.notify();
                        });
                        cx.notify();
                    }))
                    .map(|element| {
                        crate::ui_test::probe(format!("settings-expand-{index}"), element)
                    }),
                )
                .into_any_element(),
        ];
        if open {
            rows.extend(
                search_catalog::section_items(index, &self.settings, &self.assets.materials)
                    .into_iter()
                    .map(|hit| {
                        MaterialButton::new(format!("settings-subitem-{}", hit.key))
                            .variant(ButtonVariant::Text)
                            .w_full()
                            .min_w_0()
                            .h(px(32.))
                            .pl_6()
                            .pr_2()
                            .justify_start()
                            .button_size(ButtonSize::Small)
                            .child(div().min_w_0().truncate().child(self.t(hit.zh, hit.en)))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.jump_to_setting(hit, window, cx)
                            }))
                            .map(|element| {
                                crate::ui_test::probe(
                                    format!("settings-subitem-{}", hit.key),
                                    element,
                                )
                            })
                            .into_any_element()
                    }),
            );
        }
        rows
    }
}
