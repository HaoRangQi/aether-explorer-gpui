use super::*;
use std::collections::BTreeSet;

fn include_material_dependencies(
    workbench: &runtime::PluginWorkbench,
    selected: &mut BTreeSet<PluginKey>,
    installed: &BTreeSet<PluginKey>,
) {
    for material in &workbench.available_materials {
        let key = PluginKey::official(PluginKind::Material, &material.id);
        if selected.contains(&key)
            && !installed.contains(&key)
            && let Some(field) = &material.contributes.material.surface_field
            && field.provider(&workbench.registry).is_none()
            && workbench.available.iter().any(|p| {
                p.manifest.id == field.plugin_id
                    && p.manifest
                        .contributes
                        .surface_field
                        .as_ref()
                        .is_some_and(|s| s.id == field.service_id)
            })
        {
            selected.insert(PluginKey::official(PluginKind::Code, &field.plugin_id));
        }
    }
}

impl Explorer {
    pub(super) fn render_official_plugin_actions(
        &self,
        rows: PluginRows,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let checked = rows.selected(&self.plugin_editor.checked, true);
        let visible = rows.visible.clone();
        let state = if checked.is_empty() {
            CheckboxState::Unchecked
        } else if checked == visible {
            CheckboxState::Checked
        } else {
            CheckboxState::Indeterminate
        };
        let busy = self.plugin_workbench.busy || self.settings_edit_in_progress();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                MaterialCheckbox::new("plugins-select-all", self.t("全选", "Select all"))
                    .show_label(true)
                    .state(state)
                    .disabled(busy || visible.is_empty())
                    .on_change(cx.listener(move |this, checked, _, cx| {
                        this.plugin_editor.checked = if *checked == CheckboxState::Checked {
                            visible.clone()
                        } else {
                            BTreeSet::new()
                        };
                        cx.notify();
                    }))
                    .map(|v| crate::ui_test::probe("plugins-select-all", v)),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(format!("{} {}", self.t("已选", "Selected"), checked.len())),
            )
            .children(
                [
                    (true, "enable", "启用所选", "Enable selected"),
                    (false, "disable", "禁用所选", "Disable selected"),
                ]
                .into_iter()
                .map(|(enabled, action, zh, en)| {
                    let id = format!("plugins-{action}-selected");
                    let selected = rows.selected(&checked, enabled);
                    let installed = rows.installed.clone();
                    MaterialButton::new(id.clone())
                        .variant(if enabled {
                            ButtonVariant::Tonal
                        } else {
                            ButtonVariant::Text
                        })
                        .disabled(busy || selected.is_empty())
                        .child(self.t(zh, en))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.review_plugin_selection(
                                enabled,
                                selected.clone(),
                                installed.clone(),
                                cx,
                            )
                        }))
                        .map(|v| crate::ui_test::probe(id, v))
                }),
            )
            .into_any_element()
    }

    pub(super) fn review_plugin_selection(
        &mut self,
        enabled: bool,
        mut selected: BTreeSet<PluginKey>,
        mut installed: BTreeSet<PluginKey>,
        cx: &mut Context<Self>,
    ) {
        if selected.is_empty() || self.plugin_workbench.busy || self.settings_edit_in_progress() {
            return;
        }
        if enabled {
            // 依赖可被搜索过滤掉；按真实来源识别已安装代码，不由可见行推断。
            installed.extend(
                self.plugin_workbench
                    .registry
                    .installed
                    .iter()
                    .map(|p| PluginKey::new(PluginKind::Code, p.source, &p.manifest.id)),
            );
            include_material_dependencies(&self.plugin_workbench, &mut selected, &installed);
        }
        let needs_install = enabled && !selected.is_subset(&installed);
        self.plugin_workbench.busy = true;
        let service = self.services.plugins.clone();
        let available = self.plugin_workbench.available.clone();
        let themes = self.plugin_workbench.available_themes.clone();
        let materials = self.plugin_workbench.available_materials.clone();
        self.job(
            move || {
                if !needs_install {
                    return service
                        .review_plugin_keys(enabled, &selected)
                        .map_err(Into::into);
                }
                use std::io::Read;
                let missing = |kind, id: &str| {
                    let key = PluginKey::official(kind, id);
                    selected.contains(&key) && !installed.contains(&key)
                };
                let mut packages = Vec::new();
                for entry in available
                    .iter()
                    .filter(|p| missing(PluginKind::Code, &p.manifest.id))
                {
                    let directory = runtime::bundled_directory()
                        .ok_or("Official plugin directory is unavailable")?;
                    let mut bytes = Vec::new();
                    std::fs::File::open(directory.join(&entry.file))?
                        .take((aether_plugin_protocol::package::MAX_PACKAGE_BYTES + 1) as u64)
                        .read_to_end(&mut bytes)?;
                    let bundle = aether_plugin_protocol::package::PluginBundle::parse(&bytes)
                        .map_err(|error| crate::i18n::UiError::from(error.to_string()))?;
                    if bundle.manifest != entry.manifest {
                        return Err("Official plugin package differs from its catalog entry".into());
                    }
                    packages.push(bytes);
                }
                let catalog = aether_core::plugins::OfficialPluginCatalog {
                    sidebar: packages::bundled_packages()
                        .iter()
                        .filter(|p| missing(PluginKind::Sidebar, &p.id))
                        .cloned()
                        .collect(),
                    themes: themes
                        .into_iter()
                        .filter(|p| {
                            missing(PluginKind::Theme, &p.id)
                                && crate::theme::supports_theme_plugin(&p.id)
                        })
                        .collect(),
                    materials: materials
                        .into_iter()
                        .filter(|p| missing(PluginKind::Material, &p.id))
                        .collect(),
                    menus: [aether_core::menu_plugins::bundled_package()]
                        .into_iter()
                        .filter(|p| missing(PluginKind::Menu, &p.id))
                        .collect(),
                    languages: languages::available_packages()
                        .iter()
                        .filter(|p| missing(PluginKind::Language, &p.id))
                        .cloned()
                        .collect(),
                    code: Vec::new(),
                    icons: aether_core::icon_plugins::bundled_packages()
                        .iter()
                        .filter(|p| missing(PluginKind::Icon, &p.id))
                        .cloned()
                        .collect(),
                };
                service
                    .review_installation_keys(&catalog, &packages, &selected)
                    .map_err(Into::into)
            },
            move |this, result, cx| {
                this.plugin_workbench.busy = false;
                match result {
                    Ok(plan) => this.show_plugin_review(
                        reviewed::ReviewedPluginChange::Official(std::sync::Arc::new(plan)),
                        if enabled {
                            this.t("启用所选插件", "Enable selected plugins")
                        } else {
                            this.t("禁用所选并撤回授权", "Disable selected & revoke")
                        },
                        cx,
                    ),
                    Err(error) => {
                        this.error = Some(error);
                        this.reload_code_plugins(cx);
                    }
                }
            },
            cx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn dependency_is_an_official_code_key_only_for_the_selected_material() {
        let material = aether_core::material_plugins::MaterialPackage::parse(include_bytes!(
            "../../../../../plugins/materials/wallpaper-refraction.json"
        ))
        .unwrap();
        let service = aether_plugin_protocol::catalog::BundledPackage {
            file: "refraction.aether-plugin".into(),
            manifest: aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
                "../../../../../examples/plugin-refraction/aether-plugin.json"
            ))
            .unwrap(),
        };
        let dependency = PluginKey::official(PluginKind::Code, &service.manifest.id);
        let wanted = PluginKey::official(PluginKind::Material, &material.id);
        let mut selected = BTreeSet::from([
            PluginKey::official(PluginKind::Menu, &material.id),
            PluginKey::declarative(PluginKind::Material, false, &material.id),
            PluginKey::official(PluginKind::Language, &service.manifest.id),
        ]);
        let workbench = runtime::PluginWorkbench {
            available_materials: vec![material],
            available: vec![service],
            ..Default::default()
        };
        include_material_dependencies(&workbench, &mut selected, &BTreeSet::new());
        assert_eq!(selected.len(), 3);
        selected.insert(wanted.clone());
        include_material_dependencies(&workbench, &mut selected, &[wanted].into());
        assert_eq!(selected.len(), 4);
        include_material_dependencies(&workbench, &mut selected, &BTreeSet::new());
        assert_eq!(selected.len(), 5);
        assert!(selected.contains(&dependency));
    }
}
