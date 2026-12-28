use super::contributions::{ContributionContext, contribution_entries};
use super::*;
use aether_core::FileEntry;
use aether_plugin_protocol::ContributionKind;

impl Explorer {
    pub(crate) fn open_data_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let context = ContributionContext::for_pane(self.tab().pane());
        let state = &self.plugin_workbench;
        if let Some(provider) = context.preferred_preview(&state.registry, &state.profiles) {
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
        let profiles = &self.plugin_workbench.profiles;
        let revision = profiles.revision;
        let active = profiles.active_profile();
        let choice = active.and_then(|p| p.preferences.previews.get(&extension));
        let preferred = match choice {
            Some(id) => id.as_deref(),
            None => self.plugin_workbench.registry.preferred_preview(&extension),
        };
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
        if providers.is_empty() && choice.is_none() {
            return div().into_any_element();
        }
        let unavailable = choice
            .and_then(Option::as_ref)
            .filter(|id| !providers.iter().any(|(key, _, _)| key == *id));
        let scoped = active.is_some();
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
                    .whitespace_normal()
                    .child(match active {
                        Some(profile) => format!(
                            "{} · .{} · {}",
                            self.t("方案预览器", "Profile preview"),
                            extension,
                            profile.name
                        ),
                        None => self.t("数据预览器", "Data preview provider").to_string(),
                    }),
            )
            .when_some(unavailable, |view, id| {
                view.child(div().text_size(px(13.)).whitespace_normal().child(format!(
                    "{} · {id}",
                    self.t(
                        "预览器不可用，暂用内置",
                        "Provider unavailable. Using built-in"
                    )
                )))
            })
            .when(scoped, |view| {
                view.child(
                    div().flex().flex_wrap().gap_1().children(
                        [
                            (
                                "plugin-preview-inherit",
                                self.t("跟随全局", "Use global"),
                                choice.is_none(),
                            ),
                            (
                                "plugin-preview-builtin",
                                self.t("内置", "Built-in"),
                                choice == Some(&None),
                            ),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(index, (id, label, selected))| {
                            let ext = extension.clone();
                            MaterialButton::new(id)
                                .variant(if selected {
                                    ButtonVariant::Tonal
                                } else {
                                    ButtonVariant::Text
                                })
                                .aria_selected(selected)
                                .button_size(ButtonSize::Small)
                                .child(label)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if selected {
                                        return;
                                    }
                                    let ext = ext.clone();
                                    this.edit_workbench(
                                        revision,
                                        move |profile| {
                                            if index == 0 {
                                                profile.preferences.previews.remove(&ext);
                                            } else {
                                                profile.preferences.previews.insert(ext, None);
                                            }
                                        },
                                        cx,
                                    );
                                }))
                                .map(|v| crate::ui_test::probe(id, v))
                        }),
                    ),
                )
            })
            .children(providers.into_iter().map(|(qualified, reference, name)| {
                let extension = extension.clone();
                let is_default = preferred == Some(qualified.as_str());
                let pinned = scoped && is_default && choice.is_some();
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
                            .child(if pinned {
                                self.t("方案默认 · 跟随全局", "Profile default · Use global")
                            } else if scoped {
                                self.t("设为方案默认", "Set for profile")
                            } else if is_default {
                                self.t("默认预览器 · 恢复内置", "Default · Use built-in")
                            } else {
                                self.t("设为默认预览器", "Set as default")
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let ext = extension.clone();
                                let qualified = qualified.clone();
                                if scoped {
                                    this.edit_workbench(
                                        revision,
                                        move |profile| {
                                            if pinned {
                                                profile.preferences.previews.remove(&ext);
                                            } else {
                                                profile
                                                    .preferences
                                                    .previews
                                                    .insert(ext, Some(qualified));
                                            }
                                        },
                                        cx,
                                    );
                                    return;
                                }
                                if this.plugin_workbench.profiles.revision != revision {
                                    return;
                                }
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
