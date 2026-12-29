//! 暮岚导航只切换共享分组的展示，不拥有导航业务数据。
use super::*;

impl Explorer {
    pub(crate) fn scene_navigation(
        &self,
        rail: bool,
        extent: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let width = if rail { 0. } else { extent };
        let tokens = self.navigation_tokens();
        let mut bar = div()
            .flex()
            .items_center()
            .gap_1()
            .flex_shrink_0()
            .when(rail, |d| {
                d.flex_col().w(px(70.)).h_full().pt_2().bg(tokens.block)
            })
            .when(!rail, |d| {
                d.px_1().rounded(px(18.)).bg(tokens.block.opacity(0.94))
            });
        let groups = self.sidebar_groups();
        let mut actions = vec![(
            None,
            "sidebar-folders",
            "folder_open",
            self.t("目录", "Folders"),
        )];
        for (section, key, symbol) in [
            (Section::Devices, "sidebar-devices", "hard_drive"),
            (Section::Tags, "sidebar-tags", "sell"),
        ] {
            if groups.iter().any(|group| group.section == section) {
                let label = if section == Section::Devices {
                    self.t("设备", "Devices")
                } else {
                    self.t("标签", "Tags")
                };
                actions.push((Some(section), key, symbol, label));
            }
        }
        let make = |id: &'static str, symbol, label: String, selected| {
            MaterialButton::new(id)
                .variant(ButtonVariant::Text)
                .button_size(ButtonSize::ExtraSmall)
                .toggle(true)
                .selected(selected)
                .when(rail, |b| b.flex_col().w(px(60.)).h(px(54.)).gap_1().px_0())
                .when(!rail, |b| b.px_2().h(px(34.)).gap_1())
                .rounded(px(12.))
                .bg(if selected { tokens.inset } else { rgba(0) })
                .text_color(tokens.text)
                .text_size(theme::text_size(12.))
                .child(icon(symbol).size(px(17.)).color(tokens.secondary))
                .child(label)
        };
        if (rail && extent >= 500.) || width >= 940. {
            for row in groups
                .iter()
                .filter(|g| g.section == Section::Favorites)
                .flat_map(|g| &g.rows)
            {
                let (id, symbol) = match row.key.as_str() {
                    "home-directory" if rail || width >= 1120. => ("scene-home", "home"),
                    "desktop" if (rail && extent >= 630.) || width >= 1220. => {
                        ("scene-desktop", "desktop_windows")
                    }
                    "downloads" => ("scene-downloads", "download"),
                    "documents" if (rail && extent >= 570.) || width >= 1160. => {
                        ("scene-documents", "description")
                    }
                    _ => continue,
                };
                let destination = row.destination.clone();
                let label = if id == "scene-home" {
                    self.t("个人", "Home")
                } else {
                    row.label.clone()
                };
                bar = bar.child(
                    make(id, symbol, label, row.selected(self)).on_click(cx.listener(
                        move |this, _, window, cx| this.activate_sidebar(&destination, window, cx),
                    )),
                );
            }
            bar = bar.child(
                div()
                    .bg(tokens.divider)
                    .when(rail, |d| d.w(px(32.)).h(px(1.)).my_1())
                    .when(!rail, |d| d.w(px(1.)).h(px(18.)).mx_1()),
            );
        }
        for (section, id, symbol, label) in actions {
            let active = self.sidebar.drawer_open && self.sidebar.section == section;
            bar = bar.child(crate::ui_test::probe(
                id,
                make(id, symbol, label, active).on_click(cx.listener(move |this, _, _, cx| {
                    if this.page == Page::Settings {
                        this.page = Page::Files;
                    }
                    this.sidebar.drawer_open = !active;
                    this.show_sidebar_section(section, cx);
                })),
            ));
        }
        let settings = IconButton::new(
            "settings",
            icon("settings").color(tokens.text),
            self.t("设置", "Settings"),
        )
        .button_size(ButtonSize::ExtraSmall)
        .on_click(cx.listener(|this, _, window, cx| {
            this.sidebar.drawer_open = false;
            this.page = Page::Settings;
            this.workspace_focus.focus(window, cx);
            cx.notify();
        }));
        bar.when(rail, |d| d.child(div().flex_1()))
            .child(
                IconButton::new(
                    "scene-history",
                    icon("history").color(tokens.secondary),
                    self.t("操作历史", "History"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.activate_sidebar(&Destination::History, window, cx)
                })),
            )
            .child(crate::ui_test::probe("settings", settings))
            .into_any_element()
    }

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
                if self.sidebar.drawer_open {
                    format!("drawer-{id}")
                } else {
                    id.to_string()
                },
                MaterialButton::new(if self.sidebar.drawer_open {
                    format!("drawer-{id}")
                } else {
                    id.to_string()
                })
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
