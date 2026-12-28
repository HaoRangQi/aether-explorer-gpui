use super::contributions::{ContributionContext, contribution_entries};
use super::*;
use aether_core::FileEntry;
use aether_plugin_protocol::ContributionKind;

impl Explorer {
    pub(crate) fn open_data_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let context = ContributionContext::for_pane(self.tab().pane());
        if let Some(provider) = context.preferred_preview(&self.plugin_workbench.registry) {
            self.run_plugin_contribution(provider.reference, provider.title, window, cx);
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
        let context = ContributionContext::for_entry(entry, &self.tab().pane().location);
        let Some(extension) = context.preview_extension() else {
            return div().into_any_element();
        };
        let extension = extension.to_owned();
        let preferred = self.plugin_workbench.registry.preferred_preview(&extension);
        let mut providers = contribution_entries(&self.plugin_workbench.registry, &context)
            .into_iter()
            .filter(|entry| entry.reference.kind == ContributionKind::Preview)
            .map(|entry| {
                let qualified = entry.qualified_id();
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
                (qualified, entry.reference, name)
            })
            .collect::<Vec<_>>();
        providers.sort_by_key(|(qualified, _, _)| preferred != Some(qualified.as_str()));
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
            .children(providers.into_iter().map(|(qualified, reference, name)| {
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
                                            if is_default { None } else { Some(&qualified) },
                                        )
                                    },
                                    cx,
                                );
                            }))
                            .map(|v| crate::ui_test::probe(preference_probe, v)),
                    )
            }))
            .into_any_element()
    }
}
