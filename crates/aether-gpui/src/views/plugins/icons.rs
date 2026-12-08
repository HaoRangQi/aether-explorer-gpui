use super::*;
use aether_core::icon_plugins::{IconPackage, IconRegistry, bundled_packages, original_package};

impl Explorer {
    pub(crate) fn change_icon_plugins(
        &mut self,
        change: impl FnOnce(&mut IconRegistry) -> aether_core::Result<()>,
        cx: &mut Context<Self>,
    ) {
        if self.reconcile_settings_draft(cx) {
            return;
        }
        let mut registry = IconRegistry::from_settings(&self.settings);
        match change(&mut registry) {
            Ok(()) => self.set_setting(
                "iconPlugins",
                serde_json::to_value(registry).expect("serializable icon registry"),
                cx,
            ),
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    pub(super) fn render_icon_plugins(&self, cx: &mut Context<Self>) -> AnyElement {
        let registry = IconRegistry::from_settings(&self.settings);
        let official = self.plugin_editor.category == PluginCategory::Official;
        let mut section = div().min_w_0().flex().flex_col().gap_3()
            .child(div().flex().items_center().gap_2()
                .child(div().flex_1().text_size(px(17.)).font_weight(FontWeight::MEDIUM).child(self.t("文件图标", "File icons")))
                .when(registry.active.is_some(), |view| view.child(
                    MaterialButton::new("icons-restore-original").variant(ButtonVariant::Text)
                        .child(self.t("恢复原版", "Restore original"))
                        .on_click(cx.listener(|this, _, _, cx| this.change_icon_plugins(|r| r.select(None), cx)))
                        .map(|v| crate::ui_test::probe("icons-restore-original", v)))))
            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("安装后点击“使用”切换。照片缩略图与颜色标签保持原样。", "Install, then choose Use. Photo thumbnails and color tags keep their appearance.")));
        for installed in registry.packages.iter().filter(|p| p.bundled == official) {
            let package = &installed.package;
            let active = registry.active.as_deref() == Some(package.id.as_str());
            let mut actions = div().flex().items_center().gap_1();
            if installed.bundled
                && let Some(update) = bundled_packages()
                    .iter()
                    .find(|p| p.id == package.id && *p != package)
            {
                let update = update.clone();
                let probe = format!("icons-update:{}", package.id);
                actions = actions.child(
                    MaterialButton::new(probe.clone())
                        .variant(ButtonVariant::Text)
                        .child(self.t("安装随附版本", "Install bundled version"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_icon_plugins(|r| r.install(update.clone(), true), cx)
                        }))
                        .map(|v| crate::ui_test::probe(probe, v)),
                );
            }
            for action in [
                (installed.enabled && !active).then_some("use"),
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
                let probe = format!("icons-{action}:{id}");
                actions = actions.child(
                    MaterialButton::new(probe.clone())
                        .variant(if action == "use" {
                            ButtonVariant::Tonal
                        } else {
                            ButtonVariant::Text
                        })
                        .child(match action {
                            "use" => self.t("使用", "Use"),
                            "enable" => self.t("启用", "Enable"),
                            "disable" => self.t("禁用", "Disable"),
                            _ => self.t("卸载", "Uninstall"),
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_icon_plugins(
                                |r| match action {
                                    "use" => r.select(Some(&id)),
                                    "enable" => r.set_enabled(&id, true),
                                    "disable" => r.set_enabled(&id, false),
                                    _ => r.uninstall(&id),
                                },
                                cx,
                            )
                        }))
                        .map(|v| crate::ui_test::probe(probe, v)),
                );
            }
            section = section.child(self.plugin_row(
                &package.id,
                "folder",
                self.icon_package_title(package),
                self.icon_package_description(package),
                Some(if active {
                    self.t("使用中", "In use")
                } else if installed.enabled {
                    self.t("已启用", "Enabled")
                } else {
                    self.t("已禁用", "Disabled")
                }),
                actions,
                cx,
            ));
        }
        if official {
            for package in bundled_packages()
                .iter()
                .filter(|p| !registry.packages.iter().any(|i| i.package.id == p.id))
            {
                let original = package.id == original_package().id;
                let install = package.clone();
                let probe = format!("icons-install:{}", package.id);
                section = section.child(
                    self.plugin_row(
                        &package.id,
                        "folder",
                        self.icon_package_title(package),
                        self.icon_package_description(package),
                        Some(if original && registry.active.is_none() {
                            self.t("内置 · 使用中", "Built in · In use")
                        } else if original {
                            self.t("内置 · 随时可恢复", "Built in · Always available")
                        } else {
                            self.t("可安装", "Available")
                        }),
                        MaterialButton::new(probe.clone())
                            .variant(ButtonVariant::Tonal)
                            .child(self.t("安装", "Install"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_icon_plugins(|r| r.install(install.clone(), true), cx)
                            }))
                            .map(|v| crate::ui_test::probe(probe, v)),
                        cx,
                    ),
                );
            }
        }
        self.setting_anchor("iconPlugins", section)
    }

    fn icon_package_title(&self, package: &IconPackage) -> AnyElement {
        let name = match package.id.as_str() {
            "official.icons-original" => self.t("原版", "Original"),
            "official.icons-soft-color" => self.t("轻彩", "Soft color"),
            _ => package.name.clone(),
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(name)
            .child(
                div().flex().items_center().gap_1().children(
                    ["folder", "document", "image", "code", "archive"].map(|role| {
                        crate::views::appearance::file_icons::preview(package, role, 28.)
                    }),
                ),
            )
            .into_any_element()
    }

    fn icon_package_description(&self, package: &IconPackage) -> String {
        match package.id.as_str() {
            "official.icons-original" => self.t(
                "原有彩色文件与文件夹图标",
                "Original colorful file and folder icons",
            ),
            "official.icons-soft-color" => self.t(
                "柔和底色、简洁轮廓与彩色文件标识",
                "Soft colors, clean outlines and colorful file labels",
            ),
            _ => package.description.clone(),
        }
    }
}
