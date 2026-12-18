use super::*;
use aether_core::{
    language_plugins, material_plugins::MaterialRegistry, menu_plugins::MenuRegistry,
    theme_plugins::ThemeRegistry,
};
use std::collections::BTreeSet;

impl Explorer {
    fn plugin_ids(&self, visible_only: bool) -> BTreeSet<String> {
        let official = self.plugin_editor.category == PluginCategory::Official;
        let accepts = |bundled| !visible_only || bundled == official;
        let mut ids = BTreeSet::new();
        ids.extend(
            aether_core::icon_plugins::IconRegistry::from_settings(&self.settings)
                .packages
                .into_iter()
                .filter(|p| accepts(p.bundled))
                .map(|p| p.package.id),
        );
        let sidebar = PluginRegistry::from_settings(&self.settings);
        ids.extend(
            sidebar
                .packages
                .iter()
                .filter(|p| accepts(sidebar.is_bundled(&p.id)))
                .map(|p| p.id.clone()),
        );
        ids.extend(
            ThemeRegistry::from_settings(&self.settings)
                .packages
                .into_iter()
                .filter(|p| accepts(p.bundled))
                .map(|p| p.package.id),
        );
        ids.extend(
            MaterialRegistry::from_settings(&self.settings)
                .packages
                .into_iter()
                .filter(|p| accepts(p.bundled))
                .map(|p| p.package.id),
        );
        ids.extend(
            MenuRegistry::from_settings(&self.settings)
                .packages
                .into_iter()
                .filter(|p| accepts(p.bundled))
                .map(|p| p.package.id),
        );
        ids.extend(
            language_plugins::options(&self.settings)
                .iter()
                .filter(|p| language_plugins::is_plugin(p) && accepts(p["bundled"] == true))
                .map(language_plugins::plugin_id),
        );
        ids.extend(
            self.plugin_workbench
                .registry
                .installed
                .iter()
                .filter(|p| accepts(p.source == aether_core::plugins::PluginSource::Official))
                .map(|p| p.manifest.id.clone()),
        );
        if visible_only && official {
            ids.extend(
                aether_core::icon_plugins::bundled_packages()
                    .iter()
                    .map(|p| p.id.clone()),
            );
            ids.extend(packages::bundled_packages().iter().map(|p| p.id.clone()));
            ids.extend(
                self.plugin_workbench
                    .available_themes
                    .iter()
                    .map(|p| p.id.clone()),
            );
            ids.extend(
                self.plugin_workbench
                    .available_materials
                    .iter()
                    .map(|p| p.id.clone()),
            );
            ids.insert(aether_core::menu_plugins::bundled_package().id);
            ids.extend(languages::available_packages().iter().map(|p| p.id.clone()));
            ids.extend(
                self.plugin_workbench
                    .available
                    .iter()
                    .map(|p| p.manifest.id.clone()),
            );
        }
        ids
    }

    pub(super) fn render_official_plugin_actions(&self, cx: &mut Context<Self>) -> AnyElement {
        let visible = self.plugin_ids(true);
        let checked = self
            .plugin_editor
            .checked
            .intersection(&visible)
            .cloned()
            .collect::<BTreeSet<_>>();
        let installed = self.plugin_ids(false);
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
                            this.plugin_ids(true)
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
                    MaterialButton::new(id.clone())
                        .variant(if enabled {
                            ButtonVariant::Tonal
                        } else {
                            ButtonVariant::Text
                        })
                        .disabled(
                            busy || checked.is_empty()
                                || (!enabled && checked.is_disjoint(&installed)),
                        )
                        .child(self.t(zh, en))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.review_selected_plugins(enabled, cx)
                        }))
                        .map(|v| crate::ui_test::probe(id, v))
                }),
            )
            .into_any_element()
    }

    fn review_selected_plugins(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.plugin_workbench.busy || self.settings_edit_in_progress() {
            return;
        }
        let visible = self.plugin_ids(true);
        let installed = self.plugin_ids(false);
        let selected = self
            .plugin_editor
            .checked
            .intersection(if enabled { &visible } else { &installed })
            .cloned()
            .collect::<BTreeSet<_>>();
        self.review_plugin_selection(enabled, selected, cx);
    }

    pub(super) fn review_plugin_selection(
        &mut self,
        enabled: bool,
        mut selected: BTreeSet<String>,
        cx: &mut Context<Self>,
    ) {
        if selected.is_empty() || self.plugin_workbench.busy || self.settings_edit_in_progress() {
            return;
        }
        let installed = self.plugin_ids(false);
        if enabled && self.plugin_editor.category == PluginCategory::Official {
            for material in &self.plugin_workbench.available_materials {
                if selected.contains(&material.id)
                    && !installed.contains(&material.id)
                    && let Some(field) = &material.contributes.material.surface_field
                    && field.provider(&self.plugin_workbench.registry).is_none()
                    && self.plugin_workbench.available.iter().any(|p| {
                        p.manifest.id == field.plugin_id
                            && p.manifest
                                .contributes
                                .surface_field
                                .as_ref()
                                .is_some_and(|s| s.id == field.service_id)
                    })
                {
                    selected.insert(field.plugin_id.clone());
                }
            }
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
                        .review_selected_plugins(enabled, &selected)
                        .map_err(Into::into);
                }
                use std::io::Read;
                let mut packages = Vec::new();
                for entry in available.iter().filter(|p| {
                    selected.contains(&p.manifest.id) && !installed.contains(&p.manifest.id)
                }) {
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
                        .filter(|p| selected.contains(&p.id))
                        .cloned()
                        .collect(),
                    themes: themes
                        .into_iter()
                        .filter(|p| {
                            selected.contains(&p.id) && crate::theme::supports_theme_plugin(&p.id)
                        })
                        .collect(),
                    materials: materials
                        .into_iter()
                        .filter(|p| selected.contains(&p.id))
                        .collect(),
                    menus: [aether_core::menu_plugins::bundled_package()]
                        .into_iter()
                        .filter(|p| selected.contains(&p.id))
                        .collect(),
                    languages: languages::available_packages()
                        .iter()
                        .filter(|p| selected.contains(&p.id))
                        .cloned()
                        .collect(),
                    code: Vec::new(),
                    icons: aether_core::icon_plugins::bundled_packages()
                        .iter()
                        .filter(|p| selected.contains(&p.id))
                        .cloned()
                        .collect(),
                };
                service
                    .review_selected_installations(&catalog, &packages, &selected)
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
