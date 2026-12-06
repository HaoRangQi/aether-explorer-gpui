use super::*;
use aether_core::theme_plugins::{MAX_THEME_PACKAGE_BYTES, ThemePackage, ThemeRegistry};
use std::{io::Read, path::PathBuf};

pub(super) fn available_package() -> Result<Option<ThemePackage>, crate::i18n::UiError> {
    let exe = std::env::current_exe()?;
    let parent = exe.parent().ok_or("Missing executable directory")?;
    let path = parent.join("../Resources/Plugins/Themes/chinese-colors.json");
    #[cfg(debug_assertions)]
    let path = if path.is_file() {
        path
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugins/themes/chinese-colors.json")
    };
    if !path.is_file() {
        return Ok(None);
    }
    read_package(path).map(Some)
}

fn read_package(path: PathBuf) -> Result<ThemePackage, crate::i18n::UiError> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take((MAX_THEME_PACKAGE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    ThemePackage::parse(&bytes).map_err(Into::into)
}

impl Explorer {
    pub(crate) fn change_theme_plugins(
        &mut self,
        change: impl FnOnce(&mut ThemeRegistry) -> aether_core::Result<()>,
        cx: &mut Context<Self>,
    ) {
        let mut registry = ThemeRegistry::from_settings(&self.settings);
        match change(&mut registry) {
            Ok(()) => self.set_setting(
                "themePlugins",
                serde_json::to_value(registry).expect("serializable theme registry"),
                cx,
            ),
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    pub(crate) fn render_theme_plugins(&self, cx: &mut Context<Self>) -> AnyElement {
        let registry = ThemeRegistry::from_settings(&self.settings);
        let official = self.plugin_editor.category == PluginCategory::Official;
        let mut section = div().min_w_0().flex().flex_col().gap_3().child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight::MEDIUM)
                .child(self.t("主题插件", "Theme plugins")),
        );
        for installed in registry.packages.iter().filter(|p| p.bundled == official) {
            let package = &installed.package;
            let enable = package.id.clone();
            let disable = enable.clone();
            let remove = enable.clone();
            section = section.child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded(px(12.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("{} · {}", package.name, package.version)),
                    )
                    .child(div().text_size(px(13.)).child(package.description.clone()))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(format!(
                                "{} · {} {}",
                                if installed.enabled {
                                    self.t("已启用", "Enabled")
                                } else {
                                    self.t("已停用", "Disabled")
                                },
                                package.contributes.palettes.len(),
                                self.t("种配色", "palettes")
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                MaterialButton::new(format!("theme-enable:{enable}"))
                                    .variant(ButtonVariant::Tonal)
                                    .disabled(installed.enabled)
                                    .child(self.t("启用", "Enable"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.change_theme_plugins(
                                            |r| r.set_enabled(&enable, true),
                                            cx,
                                        )
                                    }))
                                    .map(|v| {
                                        crate::ui_test::probe(
                                            format!("theme-enable:{}", package.id),
                                            v,
                                        )
                                    }),
                            )
                            .child(
                                MaterialButton::new(format!("theme-disable:{disable}"))
                                    .variant(ButtonVariant::Text)
                                    .disabled(!installed.enabled)
                                    .child(self.t("停用", "Disable"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.change_theme_plugins(
                                            |r| r.set_enabled(&disable, false),
                                            cx,
                                        )
                                    }))
                                    .map(|v| {
                                        crate::ui_test::probe(
                                            format!("theme-disable:{}", package.id),
                                            v,
                                        )
                                    }),
                            )
                            .child(
                                MaterialButton::new(format!("theme-uninstall:{remove}"))
                                    .variant(ButtonVariant::Text)
                                    .child(self.t("卸载", "Uninstall"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.change_theme_plugins(|r| r.uninstall(&remove), cx)
                                    }))
                                    .map(|v| {
                                        crate::ui_test::probe(
                                            format!("theme-uninstall:{}", package.id),
                                            v,
                                        )
                                    }),
                            ),
                    )
                    .when(installed.enabled, |view| {
                        view.child(self.theme_palette_choices(package, &registry, cx))
                    }),
            );
        }
        if official
            && let Some(package) = &self.plugin_workbench.available_theme
            && !registry.packages.iter().any(|p| p.package.id == package.id)
        {
            let install = package.clone();
            section = section.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_3()
                    .rounded(px(12.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(package.name.clone()),
                            )
                            .child(div().text_size(px(13.)).child(package.description.clone())),
                    )
                    .child(
                        MaterialButton::new(format!("theme-install:{}", package.id))
                            .variant(ButtonVariant::Tonal)
                            .child(self.t("安装", "Install"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_theme_plugins(|r| r.install(install.clone(), true), cx)
                            }))
                            .map(|v| {
                                crate::ui_test::probe(format!("theme-install:{}", package.id), v)
                            }),
                    ),
            );
        }
        section.into_any_element()
    }

    pub(crate) fn render_theme_palette_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let registry = ThemeRegistry::from_settings(&self.settings);
        let mut section = div().min_w_0().flex().flex_col().gap_3();
        for installed in registry.packages.iter().filter(|p| p.enabled) {
            section = section
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(installed.package.name.clone()),
                )
                .child(self.theme_palette_choices(&installed.package, &registry, cx));
        }
        if registry.packages.iter().all(|p| !p.enabled) {
            section = section.child(
                MaterialButton::new("appearance-theme-plugins")
                    .variant(ButtonVariant::Text)
                    .icon(icon("extension"))
                    .child(self.t("在插件中安装更多主题", "Install more themes in Plugins"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings_section = 8;
                        cx.notify();
                    })),
            );
        }
        section.into_any_element()
    }

    fn theme_palette_choices(
        &self,
        package: &ThemePackage,
        registry: &ThemeRegistry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .min_w_0()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(package.contributes.palettes.iter().map(|palette| {
                let id = package.id.clone();
                let palette_id = palette.id.clone();
                let selected = registry
                    .active
                    .as_ref()
                    .is_some_and(|r| r.plugin_id == id && r.palette_id == palette_id);
                let seed =
                    crate::theme::parse_hex(&palette.seed).unwrap_or(crate::theme::DEFAULT_SEED);
                let tokens = crate::theme::preview_tokens(seed, self.dark, &self.settings);
                MaterialButton::new(format!("theme-palette:{id}:{palette_id}"))
                    .variant(if selected {
                        ButtonVariant::Tonal
                    } else {
                        ButtonVariant::Text
                    })
                    .toggle(true)
                    .selected(selected)
                    .accessibility_label(palette.name.clone())
                    .min_w(px(132.))
                    .flex_1()
                    .h_auto()
                    .py_2()
                    .px_3()
                    .flex_col()
                    .items_start()
                    .gap_2()
                    .child(
                        div().flex().gap_1().children(
                            [rgb(seed), tokens.panel, tokens.text, tokens.selected_bg]
                                .into_iter()
                                .map(|c| {
                                    div()
                                        .size(px(16.))
                                        .rounded_full()
                                        .border_1()
                                        .border_color(color(ColorRole::OUTLINE_VARIANT))
                                        .bg(c)
                                }),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(palette.name.clone())
                            .when(selected, |v| v.child(icon("check").size(px(14.)))),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_theme_plugins(|r| r.select(&id, &palette_id), cx)
                    }))
                    .map(|v| {
                        crate::ui_test::probe(
                            format!("theme-palette:{}:{}", package.id, palette.id),
                            v,
                        )
                    })
            }))
            .into_any_element()
    }
}
