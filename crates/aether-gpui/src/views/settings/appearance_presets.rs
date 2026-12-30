use super::*;
use aether_core::{
    icon_plugins::IconRegistry,
    settings::appearance_presets::{AppearancePreset, LIMIT, saved},
    skin_plugins::{SkinRegistry, default_package},
};

impl Explorer {
    fn save_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.reconcile_settings_draft(cx) {
            return;
        }
        let mut rows = saved(&self.settings);
        let input = self.form["appearance-name"].clone();
        let name = input.read(cx).value().trim().to_owned();
        if rows.len() >= LIMIT {
            self.show_notice(
                self.t(
                    "最多保存 16 个方案，请先删除一个。",
                    "Remove a preset first. The limit is 16.",
                ),
                cx,
            );
            return;
        }
        if rows.iter().any(|p| p.name == name) {
            self.show_notice(
                self.t("名称已使用，请换一个。", "That name is already in use."),
                cx,
            );
            return;
        }
        let Ok(row) =
            AppearancePreset::capture(&name, &self.settings, &self.plugin_workbench.registry)
        else {
            self.show_notice(
                self.t(
                    "请输入 1 至 60 个字符的方案名称。",
                    "Enter a preset name of 1–60 characters.",
                ),
                cx,
            );
            return;
        };
        rows.insert(0, row);
        self.set_setting("appearancePresets", serde_json::json!(rows), cx);
        input.update(cx, |field, cx| field.set_value("", window, cx));
    }

    fn apply_appearance(&mut self, row: &AppearancePreset, cx: &mut Context<Self>) {
        if self.reconcile_settings_draft(cx) {
            return;
        }
        let result = row
            .resolve(&self.settings, &self.plugin_workbench.registry)
            .and_then(|mut next| {
                let dark = self.scheduled_dark_for(&next);
                next.activate_theme_binding(dark)?;
                Ok((next, dark))
            });
        match result {
            Ok((next, dark)) => {
                self.settings = next;
                self.theme_binding_slot = Some(dark);
                self.apply_theme(cx);
                self.load_wallpaper(cx);
                self.persist_settings(cx);
                self.show_notice(
                    format!("{} · {}", self.t("已应用", "Applied"), row.name),
                    cx,
                );
            }
            Err(error) => {
                self.error = Some(if error.code == "appearance.unavailable" {
                    format!(
                        "{}：{}",
                        self.t(
                            "方案未应用，请先安装或启用插件",
                            "Preset unchanged. Install or enable the plugin first"
                        ),
                        error.detail
                    )
                } else {
                    crate::i18n::display_error(error)
                });
                cx.notify();
            }
        }
    }

    pub(super) fn render_appearance_presets(&self, cx: &mut Context<Self>) -> AnyElement {
        let skins = SkinRegistry::from_settings(&self.settings);
        let icons = IconRegistry::from_settings(&self.settings);
        let rows = saved(&self.settings);
        let content = self
            .appearance_section("palette", "外观方案", "Appearance presets")
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(theme::tokens().secondary)
                    .child(self.t(
                        "保存当前皮肤、图标、明暗配色和窗口材质。",
                        "Save the current skin, icons, light and dark colors, and window material.",
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div().flex_1().min_w_0().child(
                            TextField::new("appearance-name-field", &self.form["appearance-name"])
                                .variant(TextFieldVariant::Outlined)
                                .density(TextFieldDensity::Compact)
                                .placeholder(self.t("方案名称", "Preset name"))
                                .w_full()
                                .map(|v| crate::ui_test::probe("appearance-name", v)),
                        ),
                    )
                    .child(
                        MaterialButton::new("appearance-save")
                            .variant(ButtonVariant::Tonal)
                            .flex_shrink_0()
                            .icon(icon("save"))
                            .child(self.t("保存当前外观", "Save appearance"))
                            .disabled(self.settings_edit_in_progress())
                            .on_click(
                                cx.listener(|this, _, window, cx| this.save_appearance(window, cx)),
                            )
                            .map(|v| crate::ui_test::probe("appearance-save", v)),
                    ),
            )
            .children(rows.into_iter().enumerate().map(|(i, row)| {
                let skin = std::iter::once(default_package())
                    .chain(skins.packages.iter().map(|entry| &entry.package))
                    .find(|p| p.id == row.skin);
                let name = skin.map_or(&row.skin, |p| &p.name);
                let icons = row.icons.as_ref().map_or_else(
                    || self.t("默认图标", "Default icons"),
                    |id| {
                        icons
                            .packages
                            .iter()
                            .find(|p| &p.package.id == id)
                            .map_or(id, |p| &p.package.name)
                            .clone()
                    },
                );
                let material = row.material.as_ref().map_or_else(
                    || self.t("无玻璃", "No glass"),
                    |id| {
                        self.assets
                            .materials
                            .packages
                            .iter()
                            .find(|p| &p.package.id == id)
                            .map_or(id, |p| &p.package.name)
                            .clone()
                    },
                );
                let palette = if row.follow_theme
                    || skin.is_some_and(|p| p.contributes.skin.light.is_none())
                {
                    row.palette_names()
                } else {
                    self.t("皮肤配色", "Skin colors")
                };
                let remove = row.clone();
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(row.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(theme::tokens().secondary)
                                    .child(format!("{name} · {icons} · {palette} · {material}")),
                            ),
                    )
                    .child(
                        MaterialButton::new(("appearance-apply", i))
                            .variant(ButtonVariant::Tonal)
                            .button_size(ButtonSize::Small)
                            .child(self.t("应用", "Apply"))
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.apply_appearance(&row, cx)),
                            )
                            .map(|v| crate::ui_test::probe(("appearance-apply", i), v)),
                    )
                    .child(
                        IconButton::new(
                            ("appearance-remove", i),
                            icon("delete"),
                            self.t("删除方案", "Delete preset"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let mut rows = saved(&this.settings);
                            rows.retain(|p| p != &remove);
                            this.set_setting("appearancePresets", serde_json::json!(rows), cx);
                        }))
                        .map(|v| crate::ui_test::probe(("appearance-remove", i), v)),
                    )
            }));
        self.setting_anchor("appearancePresets", content)
    }
}
