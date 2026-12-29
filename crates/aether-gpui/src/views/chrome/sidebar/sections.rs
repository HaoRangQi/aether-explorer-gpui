//! 两种结构复用同一侧栏分组、标签状态、滚动与激活路径。
use super::*;

impl Explorer {
    pub(super) fn render_sidebar_sections(
        &self,
        focused: Option<Section>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let groups = self
            .sidebar_groups()
            .into_iter()
            .filter(|group| focused.is_none_or(|section| section == group.section))
            .collect::<Vec<_>>();
        let show_tag_status = self.sidebar.all_tags_open
            && (self.sidebar.tags_loading
                || self.sidebar.tags_error.is_some()
                || model::custom_tags(&self.sidebar.tags).is_empty());
        let layout = groups
            .iter()
            .map(|group| SectionLayout {
                expanded: !self.sidebar.collapsed[group.section as usize],
                rows: group.rows.len()
                    + usize::from(group.section == Section::Tags && show_tag_status),
            })
            .collect::<Vec<_>>();
        let selected_top = groups.iter().enumerate().find_map(|(section, group)| {
            group
                .rows
                .iter()
                .position(|row| row.selected(self))
                .and_then(|row| model::selection_top(&layout, section, row))
        });
        let mut locations = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(SECTION_GAP))
            .flex_shrink_0()
            .when_some(selected_top, |view, top| {
                view.child(SelectionPill {
                    top,
                    ink: self.navigation_tokens().text,
                })
            });
        for group in groups {
            let section = group.section as usize;
            let heading = self.sidebar_heading(section, &group, cx);
            let mut content = div()
                .relative()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(ITEM_GAP))
                .child(heading);
            if !self.sidebar.collapsed[section] {
                content = content.children(
                    group
                        .rows
                        .into_iter()
                        .map(|row| div().mx_1().child(self.sidebar_item(row, true, cx))),
                );
                if section == Section::Tags as usize && show_tag_status {
                    let message = if self.sidebar.tags_loading {
                        self.t("正在读取标签…", "Loading tags…")
                    } else if self.sidebar.tags_error.is_some() {
                        self.t(
                            "标签读取失败，请重新展开重试",
                            "Could not load tags. Reopen to retry.",
                        )
                    } else {
                        self.t("暂无自定义标签", "No custom tags yet")
                    };
                    content = content.child(
                        div()
                            .h(px(ROW_HEIGHT))
                            .px_3()
                            .flex()
                            .items_center()
                            .text_size(px(11.))
                            .text_color(self.navigation_tokens().secondary)
                            .child(message),
                    );
                }
            }
            locations = locations.child(content);
        }
        if focused == Some(Section::Devices) {
            locations = locations.child(self.render_sidebar_storage(cx));
        }
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("sidebar-locations")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.sidebar.scroll)
                    .pr(px(GUTTER))
                    .child(locations),
            )
            .child(scrollbars::on_hover(
                Scrollbar::vertical(&self.sidebar.scroll).id("sidebar-scrollbar"),
                "sidebar-locations-scroll-area",
            ))
            .into_any_element()
    }
}
