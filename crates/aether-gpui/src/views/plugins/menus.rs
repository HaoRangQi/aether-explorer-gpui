use super::*;
use aether_core::menu_plugins::{MenuRegistry, bundled_package};

impl Explorer {
    pub(crate) fn change_menu_plugins(
        &mut self,
        change: impl FnOnce(&mut MenuRegistry) -> aether_core::Result<()>,
        cx: &mut Context<Self>,
    ) {
        let mut registry = MenuRegistry::from_settings(&self.settings);
        match change(&mut registry) {
            Ok(()) => self.set_setting(
                "menuPlugins",
                serde_json::to_value(registry).expect("serializable menu registry"),
                cx,
            ),
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    pub(super) fn render_menu_plugins(
        &self,
        rows: &mut PluginRows,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let registry = MenuRegistry::from_settings(&self.settings);
        let official = self.plugin_editor.category == PluginCategory::Official;
        let mut section = div().min_w_0().flex().flex_col().gap_3().child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight::MEDIUM)
                .child(self.t("菜单插件", "Menu plugins")),
        );
        for installed in registry.packages.iter().filter(|p| p.bundled == official) {
            let package = &installed.package;
            let Some(row) = rows.installed(
                PluginKey::declarative(PluginKind::Menu, installed.bundled, &package.id),
                &[&package.name, &package.description],
            ) else {
                continue;
            };
            let mut actions = div().flex().items_center().gap_2();
            for action in [
                Some(if installed.enabled {
                    "disable"
                } else {
                    "enable"
                }),
                (!installed.bundled).then_some("uninstall"),
            ]
            .into_iter()
            .flatten()
            {
                let id = package.id.clone();
                let probe = format!("menu-{action}:{id}");
                actions = actions.child(
                    MaterialButton::new(probe.clone())
                        .variant(if action == "enable" {
                            ButtonVariant::Tonal
                        } else {
                            ButtonVariant::Text
                        })
                        .child(match action {
                            "enable" => self.t("启用", "Enable"),
                            "disable" => self.t("禁用", "Disable"),
                            _ => self.t("卸载", "Uninstall"),
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_menu_plugins(
                                |registry| match action {
                                    "enable" => registry.set_enabled(&id, true),
                                    "disable" => registry.set_enabled(&id, false),
                                    _ => registry.uninstall(&id),
                                },
                                cx,
                            )
                        }))
                        .map(|view| crate::ui_test::probe(probe, view)),
                );
            }
            section = section.child(self.plugin_row(
                row,
                "touch_app",
                format!("{} · {}", package.name, package.version),
                package.description.clone(),
                Some(
                    if installed.enabled && self.settings.bool("useSystemContextMenu") {
                        self.t("已启用 · 使用系统菜单", "Enabled · system menus")
                    } else if installed.enabled {
                        self.t(
                            "已启用 · 当前使用 MD 菜单",
                            "Enabled · currently using MD menus",
                        )
                    } else {
                        self.t("已禁用 · 使用应用菜单", "Disabled · app menus")
                    },
                ),
                actions,
                cx,
            ));
        }
        let package = bundled_package();
        if official
            && !registry.packages.iter().any(|p| p.package.id == package.id)
            && let Some(row) = rows.available(
                PluginKind::Menu,
                &package.id,
                false,
                &[&package.name, &package.description],
            )
        {
            let install = package.clone();
            let probe = format!("menu-install:{}", package.id);
            section = section.child(
                self.plugin_row(
                    row,
                    "touch_app",
                    package.name.clone(),
                    package.description.clone(),
                    None,
                    MaterialButton::new(probe.clone())
                        .variant(ButtonVariant::Tonal)
                        .child(self.t("安装", "Install"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_menu_plugins(
                                |registry| registry.install(install.clone(), true),
                                cx,
                            )
                        }))
                        .map(|view| crate::ui_test::probe(probe, view)),
                    cx,
                ),
            );
        }
        section
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "菜单样式可在“外观 → 右键菜单”中切换。",
                        "Choose your menu style in Appearance → Context menu.",
                    )),
            )
            .into_any_element()
    }
}
