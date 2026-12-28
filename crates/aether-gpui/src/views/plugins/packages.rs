use super::*;

pub(super) fn bundled_packages() -> &'static [PluginPackage] {
    static PACKAGES: std::sync::LazyLock<Vec<PluginPackage>> = std::sync::LazyLock::new(|| {
        vec![
            PluginPackage::parse(include_bytes!(
                "../../../../../plugins/sidebar-customizer/aether-plugin.json"
            ))
            .expect("valid bundled sidebar plugin"),
        ]
    });
    &PACKAGES
}

impl Explorer {
    pub(super) fn render_plugin_packages(
        &self,
        registry: &PluginRegistry,
        scope: &mut PluginRows,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let category = self.plugin_editor.category;
        let scroll = window
            .use_keyed_state(
                format!("plugin-package-list:{}", category.id()),
                cx,
                |_, _| ScrollHandle::new(),
            )
            .read(cx)
            .clone();
        let mut rows = registry
            .packages
            .iter()
            .filter(|p| category.contains(registry, &p.id))
            .filter_map(|p| {
                let bundled = registry.is_bundled(&p.id);
                let row = scope.installed(
                    PluginKey::declarative(PluginKind::Sidebar, bundled, &p.id),
                    &[&p.name, &p.description],
                )?;
                Some(self.installed_plugin_row(
                    row,
                    p,
                    registry.active.as_deref() == Some(&p.id),
                    bundled,
                    cx,
                ))
            })
            .collect::<Vec<_>>();
        if category == PluginCategory::Official {
            rows.extend(
                bundled_packages()
                    .iter()
                    .filter(|p| !registry.is_bundled(&p.id))
                    .filter_map(|p| {
                        let occupied = registry
                            .packages
                            .iter()
                            .any(|installed| installed.id == p.id);
                        let row = scope.available(
                            PluginKind::Sidebar,
                            &p.id,
                            occupied,
                            &[&p.name, &p.description],
                        )?;
                        Some(self.available_plugin_row(row, p, cx))
                    }),
            );
        }
        let mut content = div().min_w_0().flex().flex_col().gap_3();
        if rows.is_empty() && scope.unfiltered() {
            content = content.child(
                div()
                    .py_4()
                    .text_size(px(14.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "还没有自定义侧栏布局，选择 JSON 文件即可安装。",
                        "No custom sidebar layouts yet. Install one from a JSON file.",
                    )),
            );
        } else if !rows.is_empty() {
            content = content.child(
                div()
                    .relative()
                    .max_h(px(176.))
                    .child(
                        div()
                            .id("plugin-package-scroll")
                            .max_h(px(176.))
                            .overflow_y_scroll()
                            .map(|view| {
                                gpui_kit_material::components::contain_scroll(view, &scroll)
                            })
                            .pr(px(10.))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .children(rows),
                    )
                    .child(crate::views::scrollbars::on_hover(
                        Scrollbar::vertical(&scroll),
                        "plugin-package-scroll-area",
                    )),
            );
        }
        let active = registry
            .packages
            .iter()
            .find(|p| registry.active.as_deref() == Some(&p.id));
        content
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "在“外观 → 侧栏布局”中调整顺序和显示内容。",
                        "Arrange entries and visibility in Appearance → Sidebar layout.",
                    )),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(match active {
                        Some(p) => {
                            format!("{}{}", self.t("当前侧栏：", "Current sidebar: "), p.name)
                        }
                        None => self.t("当前使用默认侧栏", "Using the default sidebar"),
                    }),
            )
            .into_any_element()
    }

    fn available_plugin_row(
        &self,
        row: PluginRow,
        package: &PluginPackage,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let install = package.clone();
        div()
            .child(
                self.plugin_row(
                    row,
                    "view_sidebar",
                    package.name.clone(),
                    package.description.clone(),
                    None,
                    MaterialButton::new(format!("plugin-install-bundled:{}", package.id))
                        .variant(ButtonVariant::Tonal)
                        .child(self.t("安装", "Install"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.install_plugin_package(
                                install.clone(),
                                PluginCategory::Official,
                                cx,
                            )
                        }))
                        .map(|view| {
                            crate::ui_test::probe(
                                format!("plugin-install-bundled:{}", package.id),
                                view,
                            )
                        }),
                    cx,
                ),
            )
            .map(|view| crate::ui_test::probe(format!("plugin-available:{}", package.id), view))
            .into_any_element()
    }

    fn installed_plugin_row(
        &self,
        row: PluginRow,
        package: &PluginPackage,
        active: bool,
        bundled: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let activate = package.id.clone();
        let remove = package.id.clone();
        self.plugin_row(
            row,
            "view_sidebar",
            package.name.clone(),
            package.description.clone(),
            Some(format!(
                "{} · {}",
                package.version,
                if active {
                    self.t("已启用", "Enabled")
                } else {
                    self.t("已禁用", "Disabled")
                }
            )),
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    MaterialButton::new(format!("plugin-enable:{}", package.id))
                        .variant(if active {
                            ButtonVariant::Text
                        } else {
                            ButtonVariant::Tonal
                        })
                        .child(if active {
                            self.t("禁用", "Disable")
                        } else {
                            self.t("启用", "Enable")
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.change_plugins(
                                |registry| {
                                    registry.activate(if !active { Some(&activate) } else { None })
                                },
                                cx,
                            ) && !active
                            {
                                this.plugin_editor.selected = Some(activate.clone());
                            }
                        }))
                        .map(|view| {
                            crate::ui_test::probe(format!("plugin-enable:{}", package.id), view)
                        }),
                )
                .when(!bundled, |actions| {
                    actions.child(
                        IconButton::new(
                            format!("plugin-uninstall:{}", package.id),
                            icon("delete"),
                            self.t("卸载，保留配置", "Uninstall, keep configuration"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_plugins(
                                |registry| {
                                    registry.uninstall(&remove);
                                    Ok(())
                                },
                                cx,
                            );
                        }))
                        .map(|view| {
                            crate::ui_test::probe(format!("plugin-uninstall:{}", package.id), view)
                        }),
                    )
                }),
            cx,
        )
    }
}
