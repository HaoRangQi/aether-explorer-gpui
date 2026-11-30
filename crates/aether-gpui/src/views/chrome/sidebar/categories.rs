use super::*;
use crate::state::{
    LoadState,
    categories::{FAMILIES, Filter, KINDS},
};

impl Explorer {
    pub(super) fn category_sidebar_rows(&self) -> Vec<SidebarRow> {
        let mut rows = Vec::new();
        for family in FAMILIES {
            let mut filters = vec![Filter::Family(family)];
            if self.sidebar.category_expanded[family as usize] {
                filters.extend(
                    KINDS
                        .iter()
                        .filter(|kind| kind.info().family == family)
                        .copied()
                        .map(Filter::Kind),
                );
            }
            rows.extend(filters.into_iter().map(|filter| {
                let label = filter.label();
                SidebarRow::action(
                    label.id,
                    label.icon,
                    self.t(label.zh, label.en),
                    Destination::Category(filter),
                )
            }));
        }
        rows
    }

    pub(super) fn category_sidebar_item(
        &self,
        filter: Filter,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = filter.label();
        let selected =
            self.page == Page::Files && self.tab().pane().category_filter == Some(filter);
        let count = self.tab().pane().projected.category_counts.count(filter);
        let parent = matches!(filter, Filter::Family(_));
        let foreground = if selected {
            theme::tokens().selected_fg
        } else {
            theme::tokens().text
        };
        let row = MaterialButton::new(label.id)
            .variant(ButtonVariant::Text)
            .button_size(ButtonSize::Medium)
            .shape(ButtonShape::Square)
            .h(px(ROW_HEIGHT))
            .min_h(px(ROW_HEIGHT))
            .min_w_0()
            .flex_1()
            .px_2()
            .rounded(px(14.))
            .bg(rgba(0))
            .justify_start()
            .gap_2()
            .text_color(foreground)
            .aria_selected(selected)
            .accessibility_label(format!(
                "{} · {} {} · {}",
                self.t(label.zh, label.en),
                count,
                self.t("项", "items"),
                self.t("仅此位置已加载内容", "loaded items in this location only")
            ))
            .hover(move |style| {
                style.bg(if selected {
                    theme::tokens().selected_fg.opacity(0.05)
                } else {
                    theme::tokens().hover_bg
                })
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.toggle_category_filter(Some(filter), window, cx)
            }))
            .child(
                icon(label.icon)
                    .size(px(if parent { 20. } else { 17. }))
                    .color(if selected {
                        foreground
                    } else if self.dark {
                        rgb(label.rgb)
                    } else {
                        color(ColorRole::PRIMARY)
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(13.))
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else if parent {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .child(self.t(label.zh, label.en)),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .min_w(px(24.))
                    .px_1()
                    .py(px(1.))
                    .rounded_full()
                    .bg(color(ColorRole::SURFACE_CONTAINER))
                    .text_size(px(11.))
                    .text_center()
                    .text_color(if selected {
                        foreground
                    } else {
                        theme::tokens().secondary
                    })
                    .child(count.to_string()),
            );
        let mut row = div()
            .w_full()
            .min_w_0()
            .h(px(ROW_HEIGHT))
            .flex()
            .items_center()
            .when(!parent, |row| row.pl_4())
            .child(crate::ui_test::probe(label.id, row));
        if let Filter::Family(family) = filter {
            let expanded = self.sidebar.category_expanded[family as usize];
            let id = SharedString::from(format!("expand-{}", label.id));
            row = row.child(
                IconButton::new(
                    id.clone(),
                    icon(if expanded {
                        "expand_more"
                    } else {
                        "chevron_right"
                    }),
                    format!(
                        "{} {}",
                        self.t(
                            if expanded { "收起" } else { "展开" },
                            if expanded { "Collapse" } else { "Expand" }
                        ),
                        self.t(label.zh, label.en)
                    ),
                )
                .button_size(ButtonSize::ExtraSmall)
                .flex_shrink_0()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.sidebar.category_expanded[family as usize] = !expanded;
                    cx.notify();
                }))
                .map(|element| crate::ui_test::probe(id, element)),
            );
        }
        RevealFocus::new(
            SharedString::from(format!("{}-reveal", label.id)),
            row,
            self.sidebar.scroll.clone(),
        )
        .into_any_element()
    }

    pub(crate) fn toggle_category_filter(
        &mut self,
        filter: Option<Filter>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.page = Page::Files;
        let pane = self.tab_mut().pane_mut();
        pane.category_filter = filter.filter(|filter| Some(*filter) != pane.category_filter);
        pane.selection.clear();
        // Old projection rows must not be actionable while the new filter is computing.
        pane.projected = crate::state::projection::Projection {
            category_counts: pane.projected.category_counts.clone(),
            ..Default::default()
        };
        pane.scroll
            .0
            .borrow()
            .base_handle
            .set_offset(Point::default());
        self.load_preview(window, cx);
        self.reproject(cx);
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn render_category_filter(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pane = self.tab().pane();
        let filter = pane.category_filter?;
        let label = filter.label();
        let bar = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .py_2()
            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
            .child(
                MaterialButton::new("clear-category-filter")
                    .variant(ButtonVariant::Tonal)
                    .button_size(ButtonSize::Small)
                    .icon(icon(label.icon))
                    .child(self.t(label.zh, label.en))
                    .child(icon("close").size(px(16.)))
                    .accessibility_label(self.t("清除类型筛选", "Clear type filter"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.toggle_category_filter(None, window, cx)
                    }))
                    .map(|element| crate::ui_test::probe("clear-category-filter", element)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(theme::tokens().secondary)
                    .child(if pane.loading == LoadState::Loading {
                        self.t("仅当前层 · 正在读取…", "This level only · Loading…")
                    } else {
                        self.t(
                            "仅当前层 · 可与名称搜索组合",
                            "This level only · Works with name search",
                        )
                    }),
            );
        Some(crate::ui_test::probe("category-filter-bar", bar))
    }
}
