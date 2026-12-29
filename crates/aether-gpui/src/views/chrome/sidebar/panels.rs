//! 暮岚导航只切换共享分组的展示，不拥有导航业务数据。
use super::*;

impl Explorer {
    fn show_sidebar_section(&mut self, section: Option<Section>, cx: &mut Context<Self>) {
        self.sidebar.section = section;
        self.sidebar.section_menu_open = false;
        self.sidebar.scroll.set_offset(Point::default());
        if let Some(section) = section {
            self.sidebar.collapsed[section as usize] = false;
        }
        cx.notify();
    }

    pub(crate) fn render_sidebar_navigation(&self, cx: &mut Context<Self>) -> AnyElement {
        let groups = self.sidebar_groups();
        let section = self
            .sidebar
            .section
            .filter(|section| groups.iter().any(|group| group.section == *section));
        let tokens = self.navigation_tokens();
        let mut selector = div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .px_2()
            .py_2()
            .gap_1();
        for (target, id, zh, en) in [
            (None, "sidebar-folders", "目录", "Folders"),
            (Some(Section::Devices), "sidebar-devices", "设备", "Devices"),
            (Some(Section::Tags), "sidebar-tags", "标签", "Tags"),
        ] {
            if target.is_some_and(|target| !groups.iter().any(|group| group.section == target)) {
                continue;
            }
            let selected = target == section;
            selector = selector.child(crate::ui_test::probe(
                id,
                MaterialButton::new(id)
                    .variant(ButtonVariant::Text)
                    .button_size(ButtonSize::ExtraSmall)
                    .toggle(true)
                    .selected(selected)
                    .flex_1()
                    .min_w_0()
                    .h(px(32.))
                    .px_1()
                    .rounded(px(10.))
                    .bg(if selected { tokens.inset } else { rgba(0) })
                    .text_color(if selected {
                        tokens.text
                    } else {
                        tokens.secondary
                    })
                    .text_size(theme::text_size(13.))
                    .child(self.t(zh, en))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.show_sidebar_section(target, cx);
                    })),
            ));
        }
        let mut menu =
            crate::views::contextmenu::themed_menu("sidebar-navigation-menu").width(200.);
        for group in groups {
            let target = group.section;
            if matches!(target, Section::Devices | Section::Tags) {
                continue;
            }
            let (zh, en) = section_labels(target);
            menu = menu.item(
                MaterialMenuItem::new(self.t(zh, en))
                    .selected(section == Some(target))
                    .leading(crate::ui_test::probe(
                        format!("sidebar-panel:{}", target.id()),
                        icon(match target {
                            Section::Favorites => "star",
                            Section::Types => "category",
                            Section::Locations => "place",
                            _ => "cloud",
                        }),
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.show_sidebar_section(Some(target), cx);
                    })),
            );
        }
        selector = selector.child(
            MenuPopup::new(
                "sidebar-navigation-popup",
                crate::ui_test::probe(
                    "sidebar-more",
                    IconButton::new(
                        "sidebar-more",
                        icon("more_horiz").color(tokens.secondary),
                        self.t("更多导航", "More navigation"),
                    )
                    .button_size(ButtonSize::ExtraSmall),
                ),
                menu,
            )
            .open(self.sidebar.section_menu_open)
            .on_open_change(cx.listener(|this, open, _, cx| {
                this.sidebar.section_menu_open = *open;
                cx.notify();
            })),
        );
        div()
            .id("sidebar-navigation")
            .role(accesskit::Role::Navigation)
            .aria_label(self.t("侧边栏", "Sidebar"))
            .on_key_down(|event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "up" => window.focus_prev(cx),
                    "down" => window.focus_next(cx),
                    _ => return,
                }
                cx.stop_propagation();
            })
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(selector)
            .map(|d| match section {
                None => d.child(self.render_navigation_tree(cx)),
                Some(section) => d.child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .px_2()
                        .child(self.render_sidebar_sections(Some(section), cx)),
                ),
            })
            .into_any_element()
    }
}
