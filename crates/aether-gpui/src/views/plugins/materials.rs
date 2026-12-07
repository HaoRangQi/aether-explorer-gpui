use super::*;
use aether_core::material_plugins::{MaterialPackage, MaterialRegistry, MaterialSource};

pub(super) fn available_packages() -> [MaterialPackage; 2] {
    [
        include_bytes!("../../../../../plugins/materials/native-glass.json").as_slice(),
        include_bytes!("../../../../../plugins/materials/wallpaper-refraction.json").as_slice(),
    ]
    .map(|bytes| MaterialPackage::parse(bytes).expect("validated bundled material package"))
}

impl Explorer {
    pub(crate) fn change_material_plugins(
        &mut self,
        change: impl FnOnce(&mut MaterialRegistry) -> aether_core::Result<()>,
        cx: &mut Context<Self>,
    ) {
        let mut registry = MaterialRegistry::from_settings(&self.settings);
        match change(&mut registry) {
            Ok(()) => self.set_setting(
                "materialPlugins",
                serde_json::to_value(registry).expect("serializable material registry"),
                cx,
            ),
            Err(error) => {
                self.error = Some(if error.code == "material.conflict" {
                    format!("{}\n{}", self.t("材质提供方冲突，请先停用已启用的同类插件。", "Material provider conflict. Disable the enabled plugin for this source first."), error.detail)
                } else {
                    crate::i18n::display_error(error)
                });
                cx.notify();
            }
        }
    }

    pub(crate) fn render_material_plugins(&self, cx: &mut Context<Self>) -> AnyElement {
        let registry = MaterialRegistry::from_settings(&self.settings);
        let official = self.plugin_editor.category == PluginCategory::Official;
        let mut section = div().min_w_0().flex().flex_col().gap_3()
            .child(div().text_size(px(17.)).font_weight(FontWeight::MEDIUM)
                .child(self.t("表面材质插件", "Surface material plugins")))
            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("启用后可在外观中打开 Liquid Glass 并选择材质。同类材质需先停用当前提供方。", "After enabling, open Liquid Glass in Appearance and choose the material. Disable the current provider before enabling another for the same source.")));
        for installed in registry
            .packages
            .iter()
            .filter(|item| item.bundled == official)
        {
            let package = &installed.package;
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
                let probe = format!("material-{action}:{id}");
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
                            this.change_material_plugins(
                                |registry| match action {
                                    "enable" => registry.set_enabled(&id, true),
                                    "disable" => registry.set_enabled(&id, false),
                                    _ => registry.uninstall(&id),
                                },
                                cx,
                            );
                        }))
                        .map(|view| crate::ui_test::probe(probe, view)),
                );
            }
            section = section.child(self.plugin_row(
                &package.id,
                "blur_on",
                format!("{} · {}", package.name, package.version),
                package.description.clone(),
                Some(if installed.enabled {
                    self.t(
                        "已启用 · 前往外观选择材质",
                        "Enabled · choose in Appearance",
                    )
                } else {
                    self.t(
                        "已禁用 · 已保留外观参数",
                        "Disabled · preferences preserved",
                    )
                }),
                actions,
                cx,
            ));
        }
        if official {
            for package in available_packages() {
                if registry.packages.iter().any(|installed| {
                    installed.package.id == package.id
                        && installed.package.version == package.version
                }) {
                    continue;
                }
                let id = package.id.clone();
                let install = package.clone();
                section = section.child(
                    div().id(format!("material-available:{id}")).child(
                        self.plugin_row(
                            &package.id,
                            "blur_on",
                            format!("{} · {}", package.name, package.version),
                            package.description.clone(),
                            Some(match package.contributes.material.source {
                                MaterialSource::Native => {
                                    self.t("系统原生材质", "System native material")
                                }
                                MaterialSource::Wallpaper => {
                                    self.t("壁纸折射材质", "Wallpaper refraction material")
                                }
                            }),
                            MaterialButton::new(format!("material-install:{id}"))
                                .variant(ButtonVariant::Tonal)
                                .child(self.t("安装", "Install"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.change_material_plugins(
                                        |registry| registry.install(install.clone(), true),
                                        cx,
                                    )
                                }))
                                .map(|view| {
                                    crate::ui_test::probe(format!("material-install:{id}"), view)
                                }),
                            cx,
                        ),
                    ),
                );
            }
        }
        section.into_any_element()
    }
}
