use super::*;
use crate::theme;
use aether_core::theme_plugins::{
    MAX_THEME_PACKAGE_BYTES, ThemeCategory, ThemePackage, ThemePalette, ThemeRegistry,
};
use std::{io::Read, path::PathBuf};

pub(super) fn available_packages() -> Result<Vec<ThemePackage>, crate::i18n::UiError> {
    let exe = std::env::current_exe()?;
    let parent = exe.parent().ok_or("Missing executable directory")?;
    let path = theme_package_directory(parent).join("chinese-elegance-v2.json");
    if path.is_file() {
        Ok(vec![read_package(path)?])
    } else {
        Ok(Vec::new())
    }
}

pub(super) fn theme_package_directory(parent: &std::path::Path) -> PathBuf {
    let directory = if cfg!(target_os = "macos") {
        parent.join("../Resources/Plugins/Themes")
    } else {
        parent.join("plugins/Themes")
    };
    #[cfg(debug_assertions)]
    {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugins/themes");
        if source.is_dir() {
            return source;
        }
    }
    directory
}

fn read_package(path: PathBuf) -> Result<ThemePackage, crate::i18n::UiError> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take((MAX_THEME_PACKAGE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    ThemePackage::parse(&bytes).map_err(Into::into)
}

impl Explorer {
    fn select_theme_palette(&mut self, id: &str, palette: &str, cx: &mut Context<Self>) {
        if self.reconcile_settings_draft(cx) {
            return;
        }
        let mut next = self.settings.clone();
        match next.select_theme_palette(id, palette) {
            Ok(()) => {
                let registry = next.values["themePlugins"].clone();
                self.settings = next;
                self.set_setting("themePlugins", registry, cx);
            }
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    pub(crate) fn change_theme_plugins(
        &mut self,
        change: impl FnOnce(&mut ThemeRegistry) -> aether_core::Result<()>,
        cx: &mut Context<Self>,
    ) {
        let mut registry = ThemeRegistry::from_settings(&self.settings);
        let previous = registry
            .packages
            .iter()
            .map(|installed| installed.package.id.clone())
            .collect::<std::collections::HashSet<_>>();
        match change(&mut registry) {
            Ok(()) => {
                if registry.packages.iter().any(|installed| {
                    !theme::supports_theme_plugin(&installed.package.id)
                        && !previous.contains(&installed.package.id)
                }) {
                    self.error = Some(self.t(
                        "当前仅支持国风雅色主题插件。",
                        "Only the Chinese Elegance theme plugin is currently supported.",
                    ));
                    cx.notify();
                    return;
                }
                self.set_setting(
                    "themePlugins",
                    serde_json::to_value(registry).expect("serializable theme registry"),
                    cx,
                )
            }
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    pub(super) fn render_theme_plugins(
        &self,
        rows: &mut PluginRows,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let registry = ThemeRegistry::from_settings(&self.settings);
        let official = self.plugin_editor.category == PluginCategory::Official;
        let mut section = div().min_w_0().flex().flex_col().gap_3().child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight::MEDIUM)
                .child(self.t("主题插件", "Theme plugins")),
        );
        for installed in registry
            .packages
            .iter()
            .filter(|p| p.bundled == official && theme::supports_theme_plugin(&p.package.id))
        {
            let package = &installed.package;
            let Some(row) = rows.installed(
                PluginKey::declarative(PluginKind::Theme, installed.bundled, &package.id),
                &[&package.name, &package.description],
            ) else {
                continue;
            };
            let id = package.id.clone();
            let enabled = installed.enabled;
            let action = if enabled { "disable" } else { "enable" };
            let probe = format!("theme-{action}:{id}");
            let actions = div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    MaterialButton::new(probe.clone())
                        .variant(if enabled {
                            ButtonVariant::Text
                        } else {
                            ButtonVariant::Tonal
                        })
                        .child(if enabled {
                            self.t("禁用", "Disable")
                        } else {
                            self.t("启用", "Enable")
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_theme_plugins(|r| r.set_enabled(&id, !enabled), cx)
                        }))
                        .map(|view| crate::ui_test::probe(probe, view)),
                )
                .when(!installed.bundled, |actions| {
                    let remove = package.id.clone();
                    actions.child(
                        MaterialButton::new(format!("theme-uninstall:{remove}"))
                            .variant(ButtonVariant::Text)
                            .child(self.t("卸载", "Uninstall"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_theme_plugins(|r| r.uninstall(&remove), cx)
                            }))
                            .map(|v| {
                                crate::ui_test::probe(format!("theme-uninstall:{}", package.id), v)
                            }),
                    )
                });
            section = section.child(self.plugin_row(
                row,
                "palette",
                format!("{} · {}", package.name, package.version),
                package.description.clone(),
                Some(format!(
                    "{} · {} {} · {}",
                    if enabled {
                        self.t("已启用", "Enabled")
                    } else {
                        self.t("已禁用", "Disabled")
                    },
                    package.contributes.palettes.len(),
                    self.t("种配色", "palettes"),
                    if self.settings.bool("showMorePalettes") {
                        self.t("前往外观选择", "Choose in Appearance")
                    } else {
                        self.t("更多配色已隐藏", "More palettes hidden")
                    }
                )),
                actions,
                cx,
            ));
        }
        for package in
            self.plugin_workbench
                .available_themes
                .iter()
                .filter(|package| {
                    official
                        && theme::supports_theme_plugin(&package.id)
                        && !registry.packages.iter().any(|p| {
                            p.package.id == package.id && p.package.version == package.version
                        })
                })
        {
            let install = package.clone();
            let update = registry.packages.iter().any(|p| p.package.id == package.id);
            let Some(row) = rows.available(
                PluginKind::Theme,
                &package.id,
                update,
                &[&package.name, &package.description],
            ) else {
                continue;
            };
            section = section.child(
                div().id(format!("theme-available:{}", package.id)).child(
                    self.plugin_row(
                        row,
                        "palette",
                        format!("{} · {}", package.name, package.version),
                        package.description.clone(),
                        None,
                        MaterialButton::new(format!("theme-install:{}", package.id))
                            .variant(ButtonVariant::Tonal)
                            .child(if update {
                                self.t("安装随附版本", "Install bundled version")
                            } else {
                                self.t("安装", "Install")
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_theme_plugins(|r| r.install(install.clone(), true), cx)
                            }))
                            .map(|v| {
                                crate::ui_test::probe(format!("theme-install:{}", package.id), v)
                            }),
                        cx,
                    ),
                ),
            );
        }
        section.into_any_element()
    }

    pub(crate) fn render_theme_palette_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let registry = ThemeRegistry::from_settings(&self.settings);
        let mut section = div().min_w_0().flex().flex_col().gap_3();
        for installed in registry
            .packages
            .iter()
            .filter(|installed| theme::supports_theme_plugin(&installed.package.id))
        {
            section = section
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!(
                            "{}{}",
                            installed.package.name,
                            if installed.enabled {
                                String::new()
                            } else {
                                self.t(" · 已停用", " · Disabled")
                            }
                        )),
                )
                .child(self.theme_palette_choices(
                    &installed.package,
                    &registry,
                    installed.enabled,
                    cx,
                ));
        }
        section.into_any_element()
    }

    fn theme_palette_choices(
        &self,
        package: &ThemePackage,
        registry: &ThemeRegistry,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut groups = div().min_w_0().flex().flex_col().gap_5();
        for (category, key, zh, en) in [
            (
                ThemeCategory::Traditional,
                "traditional",
                "传统色",
                "Traditional colors",
            ),
            (
                ThemeCategory::Contrast,
                "contrast",
                "传统色撞色",
                "Traditional contrast colors",
            ),
            (
                ThemeCategory::Inspiration,
                "inspiration",
                "灵感配色",
                "Inspiration palettes",
            ),
        ] {
            let palettes = package
                .contributes
                .palettes
                .iter()
                .filter(|p| p.category == category)
                .collect::<Vec<_>>();
            if palettes.is_empty() {
                continue;
            }
            groups = groups.child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(crate::ui_test::probe(
                        format!("theme-category:{}:{key}", package.id),
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("{} · {}", self.t(zh, en), palettes.len())),
                    ))
                    .child(div().min_w_0().flex().flex_wrap().gap_3().children(
                        palettes.into_iter().map(|palette| {
                            self.theme_palette_card(&package.id, palette, registry, enabled, cx)
                        }),
                    )),
            );
        }
        groups.into_any_element()
    }

    fn theme_palette_card(
        &self,
        package_id: &str,
        palette: &ThemePalette,
        registry: &ThemeRegistry,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = package_id.to_owned();
        let palette_id = palette.id.clone();
        let selected = registry
            .active
            .as_ref()
            .is_some_and(|r| r.plugin_id == id && r.palette_id == palette_id);
        let tokens = crate::theme::preview_theme_tokens(
            palette,
            self.dark,
            &aether_core::Settings::default(),
        );
        let key = format!("theme-palette:{id}:{palette_id}");
        MaterialButton::new(key.clone())
            .variant(if selected {
                ButtonVariant::Tonal
            } else {
                ButtonVariant::Text
            })
            .toggle(true)
            .selected(selected)
            .disabled(!enabled)
            .tone(ButtonTone::Neutral)
            .shape(ButtonShape::Square)
            .accessibility_label(palette.name.clone())
            .w(px(180.))
            .min_w(px(180.))
            .h_auto()
            .p_3()
            .flex_col()
            .items_stretch()
            .justify_center()
            .gap_2()
            .child(self.render_palette_preview(&format!("{id}:{palette_id}"), tokens))
            .when_some(palette.colors.as_ref(), |card, colors| {
                card.child(
                    div()
                        .flex()
                        .gap_1()
                        .children(colors.swatches.iter().enumerate().map(|(index, value)| {
                            crate::ui_test::probe(
                                format!("theme-swatch:{id}:{palette_id}:{index}"),
                                div().flex_1().h(px(8.)).rounded(px(3.)).bg(gpui_kit::rgb(
                                    crate::theme::parse_hex(value).expect("validated theme swatch"),
                                )),
                            )
                        })),
                )
            })
            .child(
                div()
                    .flex()
                    .gap_1()
                    .items_center()
                    .rounded(px(7.))
                    .px_1()
                    .py_1()
                    .bg(tokens.panel)
                    .text_color(tokens.text)
                    .child(crate::ui_test::probe(
                        format!("theme-palette-title:{id}:{palette_id}"),
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(palette.name.clone()),
                    ))
                    .when(selected, |v| v.child(icon("check").size(px(14.)))),
            )
            .on_click(
                cx.listener(move |this, _, _, cx| this.select_theme_palette(&id, &palette_id, cx)),
            )
            .map(|v| crate::ui_test::probe(key, v))
    }
}
