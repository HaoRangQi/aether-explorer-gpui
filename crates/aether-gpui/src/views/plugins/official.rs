use super::*;
use aether_core::{material_plugins::MaterialRegistry, theme_plugins::ThemeRegistry};

impl Explorer {
    pub(super) fn render_official_plugin_actions(&self, cx: &mut Context<Self>) -> AnyElement {
        let installed = !PluginRegistry::from_settings(&self.settings)
            .bundled
            .is_empty()
            || ThemeRegistry::from_settings(&self.settings)
                .packages
                .iter()
                .any(|p| p.bundled)
            || MaterialRegistry::from_settings(&self.settings)
                .packages
                .iter()
                .any(|p| p.bundled)
            || self
                .plugin_workbench
                .registry
                .installed
                .iter()
                .any(|p| p.source == aether_core::plugins::PluginSource::Official);
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .children(
                [
                    (true, "enable", "全部开启", "Enable all"),
                    (false, "disable", "全部关闭", "Disable all"),
                ]
                .into_iter()
                .map(|(enabled, action, zh, en)| {
                    let id = format!("plugins-official-{action}-all");
                    MaterialButton::new(id.clone())
                        .variant(if enabled {
                            ButtonVariant::Tonal
                        } else {
                            ButtonVariant::Text
                        })
                        .disabled(
                            (!enabled && !installed)
                                || self.plugin_workbench.busy
                                || self.settings_edit_in_progress(),
                        )
                        .child(self.t(zh, en))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.review_official_plugins(enabled, cx)
                        }))
                        .map(|view| crate::ui_test::probe(id, view))
                }),
            )
            .into_any_element()
    }

    fn review_official_plugins(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.plugin_workbench.busy || self.settings_edit_in_progress() {
            return;
        }
        self.plugin_workbench.busy = true;
        let service = self.services.plugins.clone();
        self.job(
            move || {
                if !enabled {
                    return service.review_official_plugins(false).map_err(Into::into);
                }
                use std::io::Read;
                let directory = runtime::bundled_directory()
                    .ok_or("Official plugin directory is unavailable")?;
                let mut packages = Vec::new();
                for entry in runtime::available_packages()? {
                    let mut bytes = Vec::new();
                    std::fs::File::open(directory.join(entry.file))?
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
                    sidebar: packages::bundled_packages().to_vec(),
                    themes: vec![
                        themes::available_package()?
                            .ok_or("Official theme package is unavailable")?,
                    ],
                    materials: materials::available_packages().to_vec(),
                    code: Vec::new(),
                };
                service
                    .review_official_installations(&catalog, &packages)
                    .map_err(Into::into)
            },
            move |this, result, cx| {
                this.plugin_workbench.busy = false;
                match result {
                    Ok(plan) => this.show_plugin_review(
                        reviewed::ReviewedPluginChange::Official(std::sync::Arc::new(plan)),
                        if enabled {
                            this.t("安装并全部开启", "Install & enable all")
                        } else {
                            this.t("全部关闭并撤回授权", "Disable all & revoke")
                        },
                        cx,
                    ),
                    Err(error) => {
                        this.error = Some(format!(
                            "{}\n{}",
                            this.t(
                                "无法批量变更，请查看以下原因。",
                                "Cannot change all plugins. Review the reason below."
                            ),
                            error
                        ));
                        this.reload_code_plugins(cx);
                    }
                }
            },
            cx,
        );
    }
}
