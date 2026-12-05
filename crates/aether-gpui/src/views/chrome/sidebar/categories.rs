use super::*;
use crate::state::{
    LoadState,
    categories::{FAMILIES, Filter, KINDS},
};

impl Explorer {
    pub(super) fn category_sidebar_rows(&self, all: bool) -> Vec<SidebarRow> {
        let mut rows = Vec::new();
        for family in FAMILIES {
            let mut filters = vec![Filter::Family(family)];
            if all || self.sidebar.category_expanded[family as usize] {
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
        let count = self
            .tab()
            .pane()
            .category_scope
            .as_ref()
            .map(|scope| scope.stats.counts.count(filter));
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
                count
                    .map(|count| count.to_string())
                    .unwrap_or_else(|| "—".into()),
                self.t("项", "items"),
                self.t("从根目录查找", "Search from the root")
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
                    .child(
                        count
                            .map(|count| count.to_string())
                            .unwrap_or_else(|| "—".into()),
                    ),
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
        self.dismiss_plugin_results();
        self.page = Page::Files;
        if let Some(Filter::Family(family)) = filter {
            self.sidebar.category_expanded[family as usize] = true;
        }
        let previous = self
            .tab()
            .pane()
            .category_scope
            .as_ref()
            .map(|scope| scope.return_location.clone())
            .unwrap_or_else(|| self.tab().pane().location.clone());
        let next = filter.filter(|filter| Some(*filter) != self.tab().pane().category_filter);
        let Some(filter) = next else {
            self.navigate(previous, window, cx);
            return;
        };
        self.tab_mut().navigate(
            aether_core::Location::Local(std::path::PathBuf::from("/")),
            true,
        );
        let pane = self.tab_mut().pane_mut();
        pane.category_filter = Some(filter);
        pane.category_scope = Some(crate::state::categories::Scope {
            return_location: previous,
            root: std::path::PathBuf::from("/"),
            stats: Default::default(),
            stopped: false,
        });
        pane.selection.clear();
        // Old projection rows must not be actionable while the new filter is computing.
        pane.set_projection(crate::state::projection::Projection {
            category_counts: pane.projected.category_counts.clone(),
            ..Default::default()
        });
        pane.scroll
            .0
            .borrow()
            .base_handle
            .set_offset(Point::default());
        self.load_preview(window, cx);
        self.path_input
            .update(cx, |input, cx| input.set_value("/", window, cx));
        self.load_active(cx);
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn render_category_filter(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pane = self.tab().pane();
        let filter = pane.category_filter?;
        let label = filter.label();
        let scope = pane.category_scope.as_ref();
        let mut bar = div()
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
                    .child(if let Some(scope) = scope {
                        let status = if scope.stopped {
                            self.t("已停止", "Stopped")
                        } else if pane.loading == LoadState::Loading {
                            self.t("正在查找", "Searching")
                        } else {
                            self.t("查找完成", "Search complete")
                        };
                        if self.language == crate::i18n::Language::Chinese {
                            format!(
                                "全盘 / · {status} · {} 个目录 · {} 项 · {} 处无法读取",
                                scope.stats.directories,
                                scope.stats.counts.count(filter),
                                scope.stats.inaccessible
                            )
                        } else {
                            format!(
                                "All files / · {status} · {} folders · {} matches · {} unreadable",
                                scope.stats.directories,
                                scope.stats.counts.count(filter),
                                scope.stats.inaccessible
                            )
                        }
                    } else {
                        self.t("全盘 / · 按所在目录分组", "All files / · Grouped by folder")
                    }),
            );
        if pane.loading == LoadState::Loading {
            bar = bar.child(
                MaterialButton::new("stop-category-scan")
                    .variant(ButtonVariant::Text)
                    .button_size(ButtonSize::Small)
                    .child(self.t("停止", "Stop"))
                    .on_click(cx.listener(|this, _, _, cx| this.stop_category_scan(cx)))
                    .map(|button| crate::ui_test::probe("stop-category-scan", button)),
            );
        }
        if let Some(path) = scope.and_then(|scope| scope.stats.first_denied.clone()) {
            bar = bar.child(
                MaterialButton::new("category-access-help")
                    .variant(ButtonVariant::Text)
                    .button_size(ButtonSize::Small)
                    .child(self.t("访问权限", "File access"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = Page::Settings;
                        this.settings_section = 5;
                        this.check_file_access(Some(path.clone()), cx);
                    })),
            );
        }
        Some(crate::ui_test::probe("category-filter-bar", bar))
    }
}
