use super::*;
use aether_core::material_plugins::{
    MAX_MATERIAL_PACKAGE_BYTES, MaterialPackage, MaterialRegistry, MaterialSource,
};
use std::{collections::BTreeSet, io::Read};

pub(super) fn available_packages() -> Result<Vec<MaterialPackage>, crate::i18n::UiError> {
    // 本地声明式材质与生成的 Wasm 目录互相独立；应用包仍使用随附资源。
    let directory = match runtime::bundled_directory() {
        #[cfg(debug_assertions)]
        dir if dir.as_ref().is_none_or(|p| p.ends_with("plugins/code")) => {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugins/materials")
        }
        Some(dir) => dir.join("Materials"),
        None => return Ok(Vec::new()),
    };
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let mut paths = std::fs::read_dir(directory)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    paths.sort();
    paths
        .into_iter()
        .filter(|p| p.extension().is_some_and(|ext| ext == "json"))
        .map(|path| {
            let mut bytes = Vec::new();
            std::fs::File::open(path)?
                .take((MAX_MATERIAL_PACKAGE_BYTES + 1) as u64)
                .read_to_end(&mut bytes)?;
            MaterialPackage::parse(&bytes).map_err(Into::into)
        })
        .collect()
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

    pub(super) fn render_material_plugins(
        &self,
        rows: &mut PluginRows,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let registry = MaterialRegistry::from_settings(&self.settings);
        let effective = &self.assets.materials;
        let official = self.plugin_editor.category == PluginCategory::Official;
        let mut section = div().min_w_0().flex().flex_col().gap_3()
            .child(div().text_size(px(17.)).font_weight(FontWeight::MEDIUM)
                .child(self.t("表面材质插件", "Surface material plugins")))
            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("工具栏样式启用后立即生效。在「外观」选择窗口材质后，可叠加多套背景色卡。", "Toolbar styles apply immediately. Choose a window material in Appearance to use background preset packs together.")));
        for installed in registry
            .packages
            .iter()
            .filter(|item| item.bundled == official)
        {
            let package = &installed.package;
            let Some(row) = rows.installed(
                PluginKey::declarative(PluginKind::Material, installed.bundled, &package.id),
                &[&package.name, &package.description],
            ) else {
                continue;
            };
            let mut actions = div().flex().items_center().gap_2();
            let missing = package
                .contributes
                .material
                .surface_field
                .as_ref()
                .filter(|f| {
                    installed.enabled && f.provider(&self.plugin_workbench.registry).is_none()
                });
            if let Some(field) = missing
                && self.plugin_workbench.available.iter().any(|entry| {
                    entry.manifest.id == field.plugin_id
                        && entry
                            .manifest
                            .contributes
                            .surface_field
                            .as_ref()
                            .is_some_and(|s| s.id == field.service_id)
                })
            {
                let service = PluginKey::official(PluginKind::Code, &field.plugin_id);
                actions = actions.child(
                    MaterialButton::new(format!("material-resolve:{}", package.id))
                        .variant(ButtonVariant::Tonal)
                        .child(self.t("审阅依赖", "Review dependency"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.review_plugin_selection(
                                true,
                                [service.clone()].into(),
                                BTreeSet::new(),
                                cx,
                            )
                        })),
                );
            }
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
                row,
                "blur_on",
                format!("{} · {}", package.name, package.version),
                package.description.clone(),
                Some(
                    match (package.contributes.material.source, installed.enabled) {
                        (MaterialSource::Wallpaper, true) if package.contributes.material.surface_field.is_none() => self.t("请更新材质包以指定几何服务，原设置已保留。", "Update this material to select a surface service. Preferences are preserved."),
                        (MaterialSource::Wallpaper, true) if missing.is_some() => {
                            let field = missing.unwrap();
                            format!("{} · {} / {}", self.t("等待安装或启用几何服务", "Waiting for surface service"), field.plugin_id, field.service_id)
                        }
                        (MaterialSource::BackgroundPresets, true)
                            if !effective.packages.iter().any(|p| p.enabled && p.package.id == package.id) =>
                        {
                            self.t(
                                "已启用 · 等待选择可用的窗口材质",
                                "Enabled · waiting for an active window material",
                            )
                        }
                        (MaterialSource::BackgroundPresets, true) => self.t(
                            "已添加到外观 → 高级颜色 → 背景",
                            "Added to Appearance → Advanced colors → Backgrounds",
                        ),
                        (MaterialSource::Toolbar, true) if !self.transparent_surfaces_allowed() => {
                            self.t(
                                "已启用 · 系统辅助功能要求使用不透明工具栏",
                                "Enabled · system accessibility settings require an opaque toolbar",
                            )
                        }
                        (MaterialSource::Toolbar, true) => self.t(
                            "已启用 · 已应用到工具栏",
                            "Enabled · applied to the toolbar",
                        ),
                        (MaterialSource::Toolbar, false) => self.t(
                            "已禁用 · 工具栏恢复原样",
                            "Disabled · the toolbar uses its original surfaces",
                        ),
                        (_, true) => self.t(
                            "已启用 · 前往外观选择材质",
                            "Enabled · choose in Appearance",
                        ),
                        (_, false) => self.t(
                            "已禁用 · 已保留外观参数",
                            "Disabled · preferences preserved",
                        ),
                    },
                ),
                actions,
                cx,
            ));
        }
        if official {
            for package in &self.plugin_workbench.available_materials {
                if registry.packages.iter().any(|installed| {
                    installed.package.id == package.id
                        && installed.package.version == package.version
                }) {
                    continue;
                }
                let id = package.id.clone();
                let Some(row) = rows.available(
                    PluginKind::Material,
                    &package.id,
                    registry.packages.iter().any(|p| p.package.id == package.id),
                    &[&package.name, &package.description],
                ) else {
                    continue;
                };
                let install = package.clone();
                section = section.child(
                    div().id(format!("material-available:{id}")).child(
                        self.plugin_row(
                            row,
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
                                MaterialSource::Toolbar => self.t("工具栏样式", "Toolbar style"),
                                MaterialSource::BackgroundPresets => {
                                    self.t("背景色卡", "Background presets")
                                }
                            }),
                            MaterialButton::new(format!("material-install:{id}"))
                                .variant(ButtonVariant::Tonal)
                                .child(self.t("安装", "Install"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if install.contributes.material.surface_field.is_some()
                                        && !MaterialRegistry::from_settings(&this.settings)
                                            .packages
                                            .iter()
                                            .any(|p| p.package.id == install.id)
                                    {
                                        this.review_plugin_selection(
                                            true,
                                            [PluginKey::official(
                                                PluginKind::Material,
                                                &install.id,
                                            )]
                                            .into(),
                                            BTreeSet::new(),
                                            cx,
                                        );
                                        return;
                                    }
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
