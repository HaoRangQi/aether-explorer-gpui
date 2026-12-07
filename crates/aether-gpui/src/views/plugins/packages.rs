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
        selected: Option<&str>,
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
            .map(|p| {
                self.installed_plugin_row(
                    p,
                    registry.active.as_deref() == Some(&p.id),
                    selected == Some(&p.id),
                    registry.is_bundled(&p.id),
                    cx,
                )
            })
            .collect::<Vec<_>>();
        if category == PluginCategory::Official {
            rows.extend(
                bundled_packages()
                    .iter()
                    .filter(|p| !registry.is_bundled(&p.id))
                    .map(|p| self.available_plugin_row(p, cx)),
            );
        }
        let mut content = div().min_w_0().flex().flex_col().gap_3();
        if rows.is_empty() {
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
        } else {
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
                    .child(match active {
                        Some(p) => {
                            format!("{}{}", self.t("当前侧栏：", "Current sidebar: "), p.name)
                        }
                        None => self.t("当前使用默认侧栏", "Using the default sidebar"),
                    }),
            )
            .into_any_element()
    }

    fn available_plugin_row(&self, package: &PluginPackage, cx: &mut Context<Self>) -> AnyElement {
        let install = package.clone();
        div()
            .child(row::plugin_row(
                &package.id,
                "view_sidebar",
                package.name.clone(),
                package.description.clone(),
                None,
                MaterialButton::new(format!("plugin-install-bundled:{}", package.id))
                    .variant(ButtonVariant::Tonal)
                    .child(self.t("安装", "Install"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.install_plugin_package(install.clone(), PluginCategory::Official, cx)
                    }))
                    .map(|view| {
                        crate::ui_test::probe(
                            format!("plugin-install-bundled:{}", package.id),
                            view,
                        )
                    }),
            ))
            .map(|view| crate::ui_test::probe(format!("plugin-available:{}", package.id), view))
            .into_any_element()
    }

    fn installed_plugin_row(
        &self,
        package: &PluginPackage,
        active: bool,
        selected: bool,
        bundled: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let choose = package.id.clone();
        let activate = package.id.clone();
        let remove = package.id.clone();
        row::plugin_row(
            &package.id,
            "view_sidebar",
            MaterialButton::new(format!("plugin-select:{}", package.id))
                .variant(ButtonVariant::Text)
                .justify_start()
                .min_w_0()
                .h(px(24.))
                .px_0()
                .toggle(true)
                .selected(selected)
                .child(package.name.clone())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.plugin_editor.selected = Some(choose.clone());
                    cx.notify();
                }))
                .map(|view| crate::ui_test::probe(format!("plugin-select:{}", package.id), view)),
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
        )
    }
}
