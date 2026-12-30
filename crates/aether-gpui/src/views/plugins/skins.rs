use super::*;
use aether_core::skin_plugins::{SkinPackage, SkinRegistry, default_package};
use std::sync::Arc;
impl Explorer {
    pub(crate) fn change_skins(
        &mut self,
        change: impl FnOnce(
            &mut SkinRegistry,
        ) -> Result<(), aether_core::skin_plugins::DeclarationError>,
        cx: &mut Context<Self>,
    ) {
        if self.reconcile_settings_draft(cx) {
            return;
        }
        let mut registry = SkinRegistry::from_settings(&self.settings);
        match change(&mut registry) {
            Ok(()) => self.set_setting("skinPlugins", serde_json::json!(registry), cx),
            Err(error) => {
                self.error = Some(format!(
                    "{}: {}",
                    self.t("皮肤未更改", "Skin unchanged"),
                    error.detail
                ));
                cx.notify();
            }
        }
    }
    pub(crate) fn install_skin_bytes(
        &mut self,
        bytes: &[u8],
        expected: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        if self.reconcile_settings_draft(cx) {
            return;
        }
        let mut registry = SkinRegistry::from_settings(&self.settings);
        if let Err(error) = registry.install_for(bytes, expected) {
            let hint = self.t(
                "无法安装皮肤，请检查包 ID、格式和版本",
                "Check the skin ID, format and version",
            );
            self.error = Some(format!("{hint}: {}", error.detail));
            cx.notify();
            return;
        }
        let Ok(package) = SkinPackage::parse(bytes) else {
            return;
        };
        let value = serde_json::json!(registry);
        self.set_setting("skinPlugins", value.clone(), cx);
        if self.settings.values.get("skinPlugins") == Some(&value) {
            self.plugin_editor.category = PluginCategory::Mine;
            self.plugin_editor.checked.clear();
            self.show_notice(
                format!(
                    "{} · {} {}",
                    self.t("已安装", "Installed"),
                    package.name,
                    package.version
                ),
                cx,
            );
        }
    }

    pub(super) fn render_skin_plugins(
        &self,
        rows: &mut PluginRows,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let r = SkinRegistry::from_settings(&self.settings);
        let official = self.plugin_editor.category == PluginCategory::Official;
        let mut section = div().min_w_0().flex().flex_col().gap_2().child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .text_size(px(17.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(self.t("界面皮肤", "Skins")),
                )
                .child(
                    MaterialButton::new("skin-restore-default")
                        .variant(ButtonVariant::Text)
                        .disabled(r.active.is_none())
                        .child(self.t("恢复原版", "Use original"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.change_skins(|r| r.select(&default_package().id), cx)
                        }))
                        .map(|v| crate::ui_test::probe("skin-restore-default", v)),
                ),
        );
        let title = |p: &SkinPackage| {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .min_w_0()
                .child(div().truncate().child(p.name.clone()))
                .child(preview(p, self.dark, &self.settings).max_w_full())
        };
        for item in &r.packages {
            let p = &item.package;
            if r.is_bundled(&p.id) != official {
                continue;
            }
            let Some(row) = rows.installed(
                PluginKey::declarative(PluginKind::Skin, official, &p.id),
                &[&p.name, "皮肤", "skin"],
            ) else {
                continue;
            };
            let active = r.current().id == p.id;
            let id = p.id.clone();
            let apply = format!("skin-use:{id}");
            let update = format!("skin-update:{id}");
            let target = id.clone();
            let mut actions = div().flex().flex_col().gap_1().child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        MaterialButton::new(apply.clone())
                            .variant(ButtonVariant::Tonal)
                            .button_size(ButtonSize::Small)
                            .disabled(active || !item.enabled)
                            .child(if active {
                                self.t("使用中", "In use")
                            } else {
                                self.t("应用", "Apply")
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_skins(|r| r.select(&id), cx)
                            }))
                            .map(|v| crate::ui_test::probe(apply, v)),
                    )
                    .child(
                        MaterialButton::new(update.clone())
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::Small)
                            .child(self.t("更新…", "Update…"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.choose_package_for(Some(target.clone()), cx)
                            }))
                            .map(|v| crate::ui_test::probe(update, v)),
                    ),
            );
            let mut lifecycle = div().flex().items_center().gap_1();
            for (action, on, label) in [
                if item.enabled {
                    ("disable", Some(false), self.t("禁用", "Disable"))
                } else {
                    ("enable", Some(true), self.t("启用", "Enable"))
                },
                ("uninstall", None, self.t("卸载", "Uninstall")),
            ] {
                let id = p.id.clone();
                let probe = format!("skin-{action}:{id}");
                lifecycle = lifecycle.child(
                    MaterialButton::new(probe.clone())
                        .variant(ButtonVariant::Text)
                        .button_size(ButtonSize::Small)
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_skins(|r| r.change(&id, on), cx)
                        }))
                        .map(|v| crate::ui_test::probe(probe, v)),
                );
            }
            actions = actions.child(lifecycle);
            section = section.child(self.plugin_row(
                row,
                "palette",
                title(p),
                format!("{}  ·  {}", p.id, p.version),
                (!item.enabled).then(|| self.t("已禁用", "Disabled")),
                actions,
                cx,
            ));
        }
        if official {
            for p in &self.services.bundled_skins {
                if r.packages.iter().any(|item| item.package.id == p.id) {
                    continue;
                }
                let Some(row) =
                    rows.single_install(PluginKind::Skin, &p.id, &[&p.name, "皮肤", "skin"])
                else {
                    continue;
                };
                let install = format!("skin-reinstall:{}", p.id);
                let package = p.clone();
                let button = MaterialButton::new(install.clone())
                    .variant(ButtonVariant::Tonal)
                    .child(self.t("重新安装", "Reinstall"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_skins(|r| r.restore_bundled(&package), cx)
                    }))
                    .map(|v| crate::ui_test::probe(install, v));
                section = section.child(self.plugin_row(
                    row,
                    "palette",
                    title(p),
                    format!("{}  ·  {}", p.id, p.version),
                    None,
                    button,
                    cx,
                ));
            }
        }
        section.into_any_element()
    }

    pub(crate) fn skin_picker(&self, cx: &mut Context<Self>) -> AnyElement {
        let registry = SkinRegistry::from_settings(&self.settings);
        let options = std::iter::once(default_package()).chain(
            registry
                .packages
                .iter()
                .filter(|p| p.enabled)
                .map(|p| &p.package),
        );
        let cards = div().flex().flex_wrap().gap_3().children(options.map(|p| {
            let id = p.id.clone();
            let probe = format!("skin-apply:{id}");
            let active = registry.current().id == id;
            let label = if active {
                format!("{} · {}", p.name, self.t("使用中", "In use"))
            } else {
                p.name.clone()
            };
            MaterialButton::new(probe.clone())
                .variant(ButtonVariant::Tonal)
                .toggle(true)
                .selected(active)
                .shape(ButtonShape::Square)
                .w(px(176.))
                .h_auto()
                .py_2()
                .flex()
                .flex_col()
                .gap_1()
                .aria_label(label.clone())
                .child(preview(p, self.dark, &self.settings))
                .child(div().max_w(px(150.)).truncate().child(label))
                .on_click(
                    cx.listener(move |this, _, _, cx| this.change_skins(|r| r.select(&id), cx)),
                )
                .map(|v| crate::ui_test::probe(probe, v))
        }));
        self.setting_anchor(
            "skinPlugins",
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(self.t("界面皮肤", "Skins")))
                        .child(
                            MaterialButton::new("skin-live")
                                .variant(ButtonVariant::Text)
                                .icon(icon("visibility"))
                                .child(self.t("实时预览…", "Live preview…"))
                                .disabled(self.settings_edit_in_progress())
                                .on_click(cx.listener(|this, _, _, cx| this.choose_skin_trial(cx)))
                                .map(|v| crate::ui_test::probe("skin-live", v)),
                        )
                        .child(
                            MaterialButton::new("skin-install")
                                .variant(ButtonVariant::Text)
                                .icon(icon("add"))
                                .child(self.t("安装插件…", "Install plugin…"))
                                .on_click(cx.listener(|this, _, _, cx| this.choose_plugin_package(cx))),
                        ),
                )
                .child(cards)
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(crate::theme::tokens().secondary)
                        .child(self.t(
                            "皮肤改变界面结构，主题只改变颜色。选择下方主题后，所有皮肤都会沿用你的配色。",
                            "Skins change the layout; themes change colors. Your selected theme applies across skins.",
                        )),
                )
                .when(registry.current().contributes.skin.light.is_some(), |d| d.child(
                    MaterialButton::new("skin-default-colors")
                        .variant(ButtonVariant::Text).disabled(!registry.follow_theme)
                        .child(self.t("恢复皮肤默认配色", "Use skin default colors"))
                        .on_click(cx.listener(|this, _, _, cx| this.change_skins(|r| { r.follow_theme = false; Ok(()) }, cx)))
                        .map(|d| crate::ui_test::probe("skin-default-colors", d)),
                )),
        )
    }
}
fn preview(package: &SkinPackage, dark: bool, settings: &aether_core::Settings) -> Div {
    let s = &package.contributes.skin;
    let follow_theme = SkinRegistry::from_settings(settings).follow_theme;
    let p = if follow_theme {
        None
    } else {
        if dark { &s.dark } else { &s.light }.as_ref()
    };
    let seed = p
        .and_then(|c| crate::theme::parse_hex(&c.seed))
        .unwrap_or_else(|| crate::theme::seed(settings));
    let defaults = aether_core::Settings::default();
    let tokens =
        crate::theme::preview_tokens(seed, dark, if p.is_some() { &defaults } else { settings });
    let selected = p
        .and_then(|p| crate::theme::parse_rgba(&p.selected))
        .unwrap_or(tokens.selected_bg);
    let navigation = p.and_then(|p| p.navigation.as_ref());
    let side_background = navigation
        .and_then(|p| crate::theme::parse_rgba(&p.background))
        .unwrap_or(tokens.workspace);
    let side_ink = navigation
        .and_then(|p| crate::theme::parse_rgba(&p.muted))
        .unwrap_or(tokens.secondary);
    use aether_core::skin_plugins::Shell;
    let frame = div()
        .w(px(146.))
        .h(px(72.))
        .rounded(px(7.))
        .overflow_hidden()
        .bg(tokens.workspace)
        .flex()
        .gap_1();
    let list = |rows| {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .gap_1()
            .p_1()
            .rounded(px(4.))
            .bg(tokens.panel)
            .children((0..rows).map(|i| {
                div().h(px(4.)).rounded_full().bg(if i == 1 {
                    selected
                } else {
                    tokens.text.opacity(0.28)
                })
            }))
    };
    if let Some(ui) = &s.ui {
        let inspector = p
            .and_then(|palette| palette.inspector.as_ref())
            .and_then(|surface| crate::theme::parse_rgba(&surface.background))
            .unwrap_or(tokens.block);
        return frame.child(crate::views::skin_tree::thumbnail(
            &ui.wide,
            s.geometry.sidebar_width,
            tokens,
            side_background,
            inspector,
            selected,
        ));
    }
    if let Some(plan) = s.layout.composition {
        use aether_core::skin_plugins::Region;
        let body = crate::views::composition::compose(
            plan.regions,
            list(4).into_any_element(),
            |region| {
                let (width, shade) = match region {
                    Region::Tabs(_) => (10., selected),
                    Region::Sidebar(_) => (28., side_background),
                    Region::Preview(_) => (
                        32.,
                        p.and_then(|c| c.inspector.as_ref())
                            .and_then(|p| crate::theme::parse_rgba(&p.background))
                            .unwrap_or(tokens.block),
                    ),
                    Region::Toolbar(_) => (10., side_ink.opacity(0.35)),
                    Region::Status(_) => (5., side_ink.opacity(0.18)),
                };
                let strip = div().bg(shade).flex_shrink_0();
                Some(
                    if region.edge().side() {
                        strip.w(px(width))
                    } else {
                        strip.h(px(width))
                    }
                    .into_any_element(),
                )
            },
        );
        return frame.child(body);
    }
    if matches!(s.layout.shell, Shell::Panorama | Shell::Transfer) {
        let panorama = s.layout.shell == Shell::Panorama;
        let banner = div()
            .h(px(16.))
            .bg(side_background)
            .flex()
            .justify_end()
            .when_some(s.banner.as_ref(), |d, svg| {
                d.child(
                    img(Arc::new(Image::from_bytes(
                        ImageFormat::Svg,
                        svg.as_bytes().to_vec(),
                    )))
                    .h_full()
                    .w(px(if panorama { 96. } else { 146. })),
                )
            });
        let frame = frame.flex_col().child(banner);
        if panorama {
            let row = || {
                div().flex().justify_around().children((0..7).map(|_| {
                    div()
                        .size(px(12.))
                        .rounded(px(3.))
                        .bg(side_ink.opacity(0.55))
                }))
            };
            return frame
                .child(row())
                .child(row())
                .child(div().h(px(14.)).bg(side_background));
        }
        return frame.child(
            div()
                .flex()
                .flex_1()
                .gap_1()
                .child(div().w(px(10.)).bg(side_background))
                .child(list(5))
                .child(
                    div()
                        .w(px(12.))
                        .bg(side_background)
                        .flex()
                        .items_center()
                        .child(div().size(px(12.)).rounded(px(4.)).bg(selected)),
                )
                .child(list(5)),
        );
    }
    let side = div()
        .w(px(42.))
        .h_full()
        .flex()
        .flex_col()
        .gap_1()
        .bg(side_background)
        .when_some(s.banner.as_ref(), |d, svg| {
            d.child(
                img(Arc::new(Image::from_bytes(
                    ImageFormat::Svg,
                    svg.as_bytes().to_vec(),
                )))
                .w_full()
                .h(px(15.)),
            )
        })
        .child(div().rounded_full().h(px(6.)).bg(side_ink))
        .children((0..3).map(|_| {
            div()
                .h(px(3.))
                .rounded_full()
                .w(px(29.))
                .bg(side_ink.opacity(0.65))
        }));
    if s.layout.shell == Shell::Workset {
        return frame.child(side).children(
            s.layout.workset_columns(
                list(8),
                div()
                    .w(px(38.))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(list(3))
                    .child(list(3)),
            ),
        );
    }
    let files = div()
        .flex_1()
        .h_full()
        .bg(tokens.panel)
        .rounded(px(f32::from(s.geometry.panel_radius) * 0.25))
        .p_1()
        .flex()
        .flex_col()
        .gap_1()
        .when(
            s.layout.shell == aether_core::skin_plugins::Shell::Sidebar,
            |d| {
                d.child(
                    div()
                        .h(px(12.))
                        .w_full()
                        .bg(tokens.block)
                        .border_b_1()
                        .border_color(tokens.divider),
                )
            },
        )
        .children((0..4).map(|i| {
            div()
                .h(px(8.))
                .rounded(px(f32::from(s.geometry.row_radius) * 0.25))
                .when(i == 1, |d| d.bg(selected))
                .pl_1()
                .flex()
                .items_center()
                .child(
                    div()
                        .h(px(3.))
                        .w(px(if i % 2 == 0 { 39. } else { 23. }))
                        .rounded_full()
                        .bg(tokens.text.opacity(0.52)),
                )
        }));
    frame.p_1().child(side).child(files)
}
