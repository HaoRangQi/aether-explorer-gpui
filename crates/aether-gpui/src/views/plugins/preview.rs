use super::*;
use aether_core::{FileEntry, Location};
use aether_plugin_protocol::{ContributionKind, ContributionRef};

impl Explorer {
    pub(crate) fn open_data_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let selected = self.selected();
        let [entry] = selected.as_slice() else {
            return;
        };
        if entry.is_dir || !matches!(entry.key.0, Location::Local(_)) {
            return;
        }
        let extension = entry
            .path
            .extension()
            .map(|ext| ext.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let registry = &self.plugin_workbench.registry;
        let provider = registry
            .preferred_preview(&extension)
            .and_then(|preferred| {
                registry
                    .installed
                    .iter()
                    .filter(|package| package.enabled)
                    .find_map(|package| {
                        package
                            .manifest
                            .contributes
                            .previews
                            .iter()
                            .find(|preview| {
                                package.manifest.qualified_preview_id(&preview.id) == preferred
                            })
                            .map(|preview| {
                                (
                                    package.manifest.id.clone(),
                                    ContributionRef {
                                        kind: ContributionKind::Preview,
                                        plugin_id: package.manifest.id.clone(),
                                        contribution_id: preview.id.clone(),
                                    },
                                    preview.name.clone(),
                                )
                            })
                    })
            });
        if let Some((_id, reference, title)) = provider {
            self.run_plugin_contribution(reference, title, window, cx);
        } else {
            self.dismiss_plugin_results();
            self.show_preview = true;
            self.load_preview(window, cx);
            cx.notify();
        }
    }

    pub(crate) fn render_plugin_preview_choices(
        &self,
        entry: &FileEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let extension = entry
            .path
            .extension()
            .map(|ext| ext.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let preferred = self.plugin_workbench.registry.preferred_preview(&extension);
        let mut providers = super::contributions::contribution_entries(
            &self.plugin_workbench.registry,
            Some(&extension),
        )
        .into_iter()
        .filter(|entry| entry.reference.kind == ContributionKind::Preview)
        .filter_map(|entry| {
            let package = self
                .plugin_workbench
                .registry
                .installed
                .iter()
                .find(|package| package.manifest.id == entry.reference.plugin_id)?;
            let name = if entry.replaced {
                format!(
                    "{} · {} {}",
                    entry.title,
                    self.t("由", "Provided by"),
                    entry.provider
                )
            } else {
                entry.title
            };
            Some((
                entry.reference.plugin_id.clone(),
                package
                    .manifest
                    .qualified_preview_id(&entry.reference.contribution_id),
                entry.reference,
                name,
            ))
        })
        .collect::<Vec<_>>();
        providers.sort_by_key(|(_, qualified, _, _)| preferred != Some(qualified.as_str()));
        if providers.is_empty() {
            return div().into_any_element();
        }
        div()
            .mb_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                MaterialButton::new("plugin-preview-open")
                    .variant(ButtonVariant::Filled)
                    .child(self.t("打开数据预览", "Open data preview"))
                    .on_click(cx.listener(|this, _, window, cx| this.open_data_preview(window, cx)))
                    .map(|v| crate::ui_test::probe("plugin-preview-open", v)),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .child(self.t("数据预览器", "Data preview provider")),
            )
            .children(
                providers
                    .into_iter()
                    .map(|(_id, qualified, reference, name)| {
                        let extension = extension.clone();
                        let is_default = preferred == Some(qualified.as_str());
                        let preference_probe = format!("plugin-prefer:{qualified}");
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1()
                            .child(
                                MaterialButton::new(format!("plugin-preview:{qualified}"))
                                    .variant(ButtonVariant::Tonal)
                                    .child(name.clone())
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.run_plugin_contribution(
                                            reference.clone(),
                                            name.clone(),
                                            window,
                                            cx,
                                        )
                                    })),
                            )
                            .child(
                                MaterialButton::new(preference_probe.clone())
                                    .variant(ButtonVariant::Text)
                                    .child(if is_default {
                                        self.t("默认预览器 · 恢复内置", "Default · Use built-in")
                                    } else {
                                        self.t("设为默认预览器", "Set as default")
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let ext = extension.clone();
                                        let qualified = qualified.clone();
                                        this.change_code_plugins(
                                            move |registry| {
                                                registry.prefer_preview(
                                                    &ext,
                                                    if is_default {
                                                        None
                                                    } else {
                                                        Some(&qualified)
                                                    },
                                                )
                                            },
                                            cx,
                                        );
                                    }))
                                    .map(|v| crate::ui_test::probe(preference_probe, v)),
                            )
                    }),
            )
            .into_any_element()
    }
}
