use super::*;
use aether_core::finder_plugins::{FinderServiceRegistry, bundled_package};

impl Explorer {
    fn change_finder_plugins(
        &mut self,
        change: impl FnOnce(&mut FinderServiceRegistry) -> aether_core::Result<()>,
        cx: &mut Context<Self>,
    ) {
        let mut registry = FinderServiceRegistry::from_settings(&self.settings);
        match change(&mut registry) {
            Ok(()) => self.set_setting(
                "finderPlugins",
                serde_json::to_value(registry).expect("serializable Finder service registry"),
                cx,
            ),
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    fn set_finder_service_enabled(&mut self, id: &str, enabled: bool, cx: &mut Context<Self>) {
        if !enabled {
            let registry = FinderServiceRegistry::from_settings(&self.settings);
            let injected = registry
                .packages
                .iter()
                .any(|p| p.package.id == id && p.injected);
            if injected && let Err(error) = aether_platform::finder_services::remove() {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
                return;
            }
        }
        self.change_finder_plugins(|registry| registry.set_enabled(id, enabled), cx);
    }

    fn set_finder_service_injected(&mut self, id: &str, injected: bool, cx: &mut Context<Self>) {
        let result = if injected {
            aether_platform::finder_services::install().map(|_| ())
        } else {
            aether_platform::finder_services::remove().map(|_| ())
        };
        if let Err(error) = result {
            self.error = Some(crate::i18n::display_error(error));
            cx.notify();
            return;
        }
        self.change_finder_plugins(|registry| registry.set_injected(id, injected), cx);
    }

    pub(crate) fn render_finder_service_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let registry = FinderServiceRegistry::from_settings(&self.settings);
        let package = bundled_package();
        let installed = registry
            .packages
            .iter()
            .find(|p| p.package.id == package.id);
        let mut body = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.section_title("访达服务", "Finder services"))
            .child(
                div()
                    .text_size(crate::theme::text_size(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "在 Finder 中选择文件，右键打开“服务 → 在 Aether 中显示”，即可把选区带回 Aether。",
                        "Select files in Finder, then choose Services → Show in Aether to bring the selection back to Aether.",
                    )),
            );

        if let Some(installed) = installed {
            let id = package.id.clone();
            let enabled = installed.enabled;
            let mut actions = div().flex().items_center().gap_2();
            let probe = format!("finder-{}:{id}", if enabled { "disable" } else { "enable" });
            actions = actions.child(
                MaterialButton::new(probe.clone())
                    .variant(if enabled {
                        ButtonVariant::Text
                    } else {
                        ButtonVariant::Tonal
                    })
                    .child(if enabled {
                        self.t("禁用插件", "Disable plugin")
                    } else {
                        self.t("启用插件", "Enable plugin")
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_finder_service_enabled(&id, !enabled, cx)
                    }))
                    .map(|element| crate::ui_test::probe(probe, element)),
            );
            let status = if enabled && installed.injected {
                self.t("已启用 · 已加入访达服务", "Enabled · in Finder services")
            } else if enabled {
                self.t(
                    "已启用 · 尚未加入访达服务",
                    "Enabled · not in Finder services",
                )
            } else {
                self.t("已禁用", "Disabled")
            };
            body = body.child(
                Self::settings_control()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(crate::theme::text_size(15.))
                                    .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                                    .child(format!("{} · {}", package.name, package.version)),
                            )
                            .child(
                                div()
                                    .text_size(crate::theme::text_size(13.))
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(package.description.clone()),
                            )
                            .child(
                                div()
                                    .text_size(crate::theme::text_size(13.))
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(status),
                            ),
                    )
                    .child(div().flex_shrink_0().child(actions)),
            );
            if enabled {
                let toggle = package.contributes.finder_services.clone();
                let package_id = package.id.clone();
                body = body.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_4()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(crate::theme::text_size(15.))
                                        .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                                        .child(toggle.toggle_title),
                                )
                                .child(
                                    div()
                                        .text_size(crate::theme::text_size(13.))
                                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                        .child(toggle.toggle_description),
                                ),
                        )
                        .child(
                            div().flex_shrink_0().child(
                                MaterialSwitch::new(
                                    "finder-service-inject",
                                    self.t("加入访达服务", "Add to Finder services"),
                                )
                                .checked(installed.injected)
                                .on_change(cx.listener(move |this, on: &bool, _, cx| {
                                    this.set_finder_service_injected(&package_id, *on, cx)
                                }))
                                .map(|element| {
                                    crate::ui_test::probe("finder-service-inject", element)
                                }),
                            ),
                        ),
                );
            }
        } else {
            let install_package = package.clone();
            let probe = format!("finder-install:{}", package.id);
            body = body.child(
                Self::settings_control()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(crate::theme::text_size(15.))
                                    .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                                    .child(format!("{} · {}", package.name, package.version)),
                            )
                            .child(
                                div()
                                    .text_size(crate::theme::text_size(13.))
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(package.description.clone()),
                            ),
                    )
                    .child(
                        div().flex_shrink_0().child(
                            MaterialButton::new(probe.clone())
                                .variant(ButtonVariant::Tonal)
                                .child(self.t("安装插件", "Install plugin"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.change_finder_plugins(
                                        |registry| registry.install(install_package.clone(), true),
                                        cx,
                                    )
                                }))
                                .map(|element| crate::ui_test::probe(probe, element)),
                        ),
                    ),
            );
        }
        body.child(
            div()
                .text_size(crate::theme::text_size(13.))
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t(
                    "开关会安装或移除 Finder 的“在 Aether 中显示”服务；关闭插件也会移除。服务由 macOS 的“系统设置 → 键盘 → 键盘快捷键 → 服务”管理可见性。",
                    "The switch installs or removes the “Show in Aether” Finder service; disabling the plugin removes it too. macOS manages visibility in System Settings → Keyboard → Keyboard Shortcuts → Services.",
                )),
        )
        .into_any_element()
    }
}
