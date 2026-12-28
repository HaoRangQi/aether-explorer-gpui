use super::*;
use aether_core::language_plugins::{self, LanguagePackage};

pub(super) fn available_packages() -> &'static [LanguagePackage] {
    language_plugins::bundled_packages()
}

impl Explorer {
    pub(crate) fn change_language_plugins(
        &mut self,
        change: impl FnOnce(&mut aether_core::Settings) -> aether_core::Result<()>,
        cx: &mut Context<Self>,
    ) {
        if self.reconcile_settings_draft(cx) {
            return;
        }
        let mut settings = self.settings.clone();
        match change(&mut settings) {
            Ok(()) => self.set_setting(
                "languageOptions",
                settings.values["languageOptions"].clone(),
                cx,
            ),
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    pub(super) fn render_language_plugins(
        &self,
        rows: &mut PluginRows,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let official = self.plugin_editor.category == PluginCategory::Official;
        let options = language_plugins::options(&self.settings);
        let mut section = div().min_w_0().flex().flex_col().gap_3()
            .child(div().text_size(px(17.)).font_weight(FontWeight::MEDIUM).child(self.t("语言插件", "Language plugins")))
            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("中文与英文已内置。启用语言插件后，在外观中选择界面语言。", "Chinese and English are built in. Enable a language plugin, then choose it in Appearance.")));
        for entry in options
            .iter()
            .filter(|p| language_plugins::is_plugin(p) && (p["bundled"] == true) == official)
        {
            let id = language_plugins::plugin_id(entry);
            let Some(row) = rows.installed(
                PluginKey::declarative(PluginKind::Language, entry["bundled"] == true, &id),
                &[
                    entry["nativeLabel"].as_str().unwrap_or_default(),
                    entry["label"].as_str().unwrap_or_default(),
                    entry["description"].as_str().unwrap_or_default(),
                ],
            ) else {
                continue;
            };
            let enabled = entry["enabled"] == true;
            let mut actions = div().flex().items_center().gap_2();
            if entry["bundled"] == true
                && let Some(update) = available_packages()
                    .iter()
                    .find(|package| package.id == id && entry["version"] != package.version)
            {
                let update = update.clone();
                let probe = format!("language-update:{id}");
                actions = actions.child(
                    MaterialButton::new(probe.clone())
                        .variant(ButtonVariant::Text)
                        .child(self.t("安装随附版本", "Install bundled version"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_language_plugins(
                                |settings| language_plugins::install(settings, &update, true),
                                cx,
                            )
                        }))
                        .map(|button| crate::ui_test::probe(probe, button)),
                );
            }
            for action in [
                Some(if enabled { "disable" } else { "enable" }),
                (!official).then_some("uninstall"),
            ]
            .into_iter()
            .flatten()
            {
                let id = id.clone();
                let probe = format!("language-{action}:{id}");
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
                            this.change_language_plugins(
                                |settings| {
                                    if action == "uninstall" {
                                        language_plugins::uninstall(settings, &id)
                                    } else {
                                        language_plugins::set_enabled(
                                            settings,
                                            &id,
                                            action == "enable",
                                        )
                                    }
                                },
                                cx,
                            )
                        }))
                        .map(|v| crate::ui_test::probe(probe, v)),
                );
            }
            section = section.child(self.plugin_row(
                row,
                "language",
                entry["nativeLabel"].as_str().unwrap_or_default().to_owned(),
                format!(
                    "{} · {}",
                    entry["version"].as_str().unwrap_or_default(),
                    self.t(
                        "在外观中选择界面语言",
                        "Choose the interface language in Appearance",
                    )
                ),
                Some(if enabled {
                    self.t("已启用", "Enabled")
                } else {
                    self.t("已禁用", "Disabled")
                }),
                actions,
                cx,
            ));
        }
        if official {
            for package in available_packages().iter().filter(|p| {
                !options
                    .iter()
                    .any(|entry| language_plugins::plugin_id(entry) == p.id)
            }) {
                let Some(row) = rows.available(
                    PluginKind::Language,
                    &package.id,
                    false,
                    &[
                        &package.name,
                        &package.description,
                        &package.contributes.language.native_label,
                    ],
                ) else {
                    continue;
                };
                let install = package.clone();
                let probe = format!("language-install:{}", package.id);
                section = section.child(
                    self.plugin_row(
                        row,
                        "language",
                        package.contributes.language.native_label.clone(),
                        self.t(
                            "在外观中选择界面语言",
                            "Choose the interface language in Appearance",
                        ),
                        None,
                        MaterialButton::new(probe.clone())
                            .variant(ButtonVariant::Tonal)
                            .child(self.t("安装", "Install"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_language_plugins(
                                    |settings| language_plugins::install(settings, &install, true),
                                    cx,
                                )
                            }))
                            .map(|v| crate::ui_test::probe(probe, v)),
                        cx,
                    ),
                );
            }
        }
        section.into_any_element()
    }
}
