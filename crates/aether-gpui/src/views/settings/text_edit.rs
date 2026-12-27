use super::*;
use serde_json::json;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreferenceEdit {
    Text {
        key: &'static str,
        label: &'static str,
    },
    Time {
        key: &'static str,
        label: &'static str,
    },
    Palette,
    Script(Option<usize>),
}

impl Explorer {
    pub(crate) fn setting_text_action(
        &self,
        key: &'static str,
        label: &'static str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let text = self.settings.string(key);
        Self::settings_control()
            .flex()
            .items_center()
            .gap_4()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(tr(label)),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(13.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(if text.is_empty() {
                                if key == "wallpaperUrl" {
                                    self.t("未设置来源", "No source set")
                                } else if matches!(key, "terminalArgs" | "customTerminalCommand") {
                                    self.t("未设置，跳过此项", "Not set · skipped")
                                } else {
                                    self.t("使用默认设置", "Using defaults")
                                }
                            } else {
                                text.to_owned()
                            }),
                    ),
            )
            .child(
                MaterialButton::new(format!("settings-edit-{key}"))
                    .variant(ButtonVariant::Text)
                    .icon(icon("edit"))
                    .child(self.t("编辑", "Edit"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_preference_edit(PreferenceEdit::Text { key, label }, window, cx)
                    }))
                    .map(|button| crate::ui_test::probe(format!("settings-edit-{key}"), button)),
            )
            .map(|row| self.setting_anchor(key, row))
            .into_any_element()
    }

    pub(crate) fn preference_title(&self, edit: PreferenceEdit) -> String {
        match edit {
            PreferenceEdit::Text { label, .. } | PreferenceEdit::Time { label, .. } => tr(label),
            PreferenceEdit::Palette => self.t("保存当前配色", "Save current palette"),
            PreferenceEdit::Script(None) => self.t("添加启动脚本", "Add startup script"),
            PreferenceEdit::Script(Some(_)) => self.t("编辑启动脚本", "Edit startup script"),
        }
    }

    pub(crate) fn open_preference_edit(
        &mut self,
        edit: PreferenceEdit,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let PreferenceEdit::Time { key, label } = edit {
            self.open_theme_time(key, label, window, cx);
            return;
        }
        let initial = match edit {
            PreferenceEdit::Text { key, .. } | PreferenceEdit::Time { key, .. } => {
                self.settings.string(key).to_owned()
            }
            PreferenceEdit::Palette => {
                let palettes = self.settings.values["customColorPalettes"].as_array();
                let prefix = self.t("配色", "Palette");
                (1..)
                    .map(|index| format!("{prefix} {index}"))
                    .find(|name| {
                        !palettes.is_some_and(|items| {
                            items.iter().any(|palette| palette["name"] == *name)
                        })
                    })
                    .unwrap()
            }
            PreferenceEdit::Script(index) => index
                .and_then(|index| self.settings.values["terminalScripts"].get(index))
                .and_then(|script| script["script"].as_str())
                .unwrap_or_default()
                .to_owned(),
        };
        self.form["preference-value"].update(cx, |input, cx| input.set_value(initial, window, cx));
        self.show_dialog(Dialog::Preference(edit), window, cx);
    }

    pub(crate) fn render_preference_editor(
        &self,
        edit: PreferenceEdit,
        _: &mut Context<Self>,
    ) -> AnyElement {
        let label = match edit {
            PreferenceEdit::Palette => self.t("配色名称", "Palette name"),
            PreferenceEdit::Script(_) => self.t("脚本命令", "Script command"),
            PreferenceEdit::Text { label, .. } | PreferenceEdit::Time { label, .. } => tr(label),
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                TextField::new("preference-value", &self.form["preference-value"])
                    .label(label)
                    .outlined()
                    .w_full()
                    .map(|field| crate::ui_test::probe("preference-value", field)),
            )
            .when(matches!(edit, PreferenceEdit::Script(_)), |view| {
                view.child(
                    div()
                        .text_size(px(13.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t(
                            "保存并启用后，打开终端会执行此脚本。请先自行完成内容和来源的安全性审查。",
                            "Once saved and enabled, this script runs when opening a terminal. Review its content and source for safety yourself first.",
                        )),
                )
            })
            .into_any_element()
    }

    pub(crate) fn save_preference_edit(
        &mut self,
        edit: PreferenceEdit,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let PreferenceEdit::Time { key, .. } = edit {
            if let Some(picker) = &self.settings_search.theme_time {
                let time = picker.read(cx).time();
                self.save_theme_time(
                    key,
                    format!("{:02}:{:02}", time.hour(), time.minute()),
                    window,
                    cx,
                );
            }
            return;
        }
        let text = self.input("preference-value", cx);
        let update = match edit {
            PreferenceEdit::Text { key, .. } | PreferenceEdit::Time { key, .. } => {
                Ok((key, Value::String(text)))
            }
            PreferenceEdit::Palette => palette_update(&self.settings, text.trim(), self.dark),
            PreferenceEdit::Script(index) => script_update(&self.settings, index, &text),
        };
        let (key, value) = match update {
            Ok(update) => update,
            Err(message) => {
                self.dialog_error = Some(tr(message));
                cx.notify();
                return;
            }
        };
        if let Err(error) = self.settings.clone().set(key, value.clone()) {
            self.dialog_error = Some(crate::i18n::display_error(error));
            cx.notify();
            return;
        }
        self.set_setting(key, value, cx);
        self.close_dialog(window, cx);
    }
}

fn palette_update(
    settings: &aether_core::Settings,
    name: &str,
    dark: bool,
) -> Result<(&'static str, Value), &'static str> {
    if name.is_empty() {
        return Err("请输入配色名称");
    }
    let mut palettes = settings.values["customColorPalettes"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let existing_id = palettes
        .iter()
        .find(|palette| palette["name"] == name)
        .and_then(|palette| palette["id"].as_str())
        .map(str::to_owned);
    let id = existing_id.unwrap_or_else(|| {
        format!(
            "palette-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        )
    });
    let colors = super::palettes::palette_colors(settings, dark);
    let mut palette = json!({"id":id,"name":name,
        "accentColor":format!("#{:06X}",theme::seed(settings)),"colors":colors});
    if let Some(surface) = theme::surface_seed(settings) {
        palette["surfaceSeed"] = format!("#{surface:06X}").into();
    }
    if theme::exact_palette_colors(settings) {
        palette["exactPaletteColors"] = true.into();
    }
    palettes.retain(|palette| palette["name"] != name);
    palettes.insert(0, palette);
    if palettes.len() > 24 {
        return Err("最多保存 24 套配色，请先删除一套。");
    }
    Ok(("customColorPalettes", json!(palettes)))
}

fn script_update(
    settings: &aether_core::Settings,
    index: Option<usize>,
    command: &str,
) -> Result<(&'static str, Value), &'static str> {
    if command.trim().is_empty() {
        return Err("请输入脚本命令");
    }
    let mut scripts = settings.values["terminalScripts"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if let Some(index) = index {
        let Some(script) = scripts.get_mut(index) else {
            return Err("脚本已不存在");
        };
        if script["script"] != command
            && let Some(row) = script.as_object_mut()
        {
            row.remove("scriptPath");
        }
        script["script"] = command.into();
        if script["pendingReview"] == true {
            script["enabled"] = true.into();
            script["pendingReview"] = false.into();
        }
    } else {
        scripts.push(json!({"script":command,"enabled":true,"pendingReview":false}));
    }
    if scripts.len() > 128 {
        return Err("最多保存 128 条脚本");
    }
    Ok(("terminalScripts", json!(scripts)))
}

#[cfg(test)]
mod tests {
    use super::{palette_update, script_update};
    use serde_json::json;

    #[test]
    fn palette_replacement_keeps_identity_and_overrides() {
        let mut settings = aether_core::Settings::default();
        settings.set("colorIcon", "#AABBCC".into()).unwrap();
        let (key, value) = palette_update(&settings, "My palette", false).unwrap();
        settings.set(key, value).unwrap();
        let first = settings.values[key][0]["id"].clone();
        let (_, value) = palette_update(&settings, "My palette", false).unwrap();
        assert_eq!(value.as_array().unwrap().len(), 1);
        assert_eq!(value[0]["id"], first);
        assert_eq!(value[0]["colors"]["colorIcon"], "#AABBCC");
        assert!(palette_update(&settings, "", false).is_err());
    }

    #[test]
    fn saving_a_contrast_palette_snapshots_every_effective_color() {
        use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};
        let package = ThemePackage::parse(include_bytes!(
            "../../../../../plugins/themes/chinese-elegance-v2.json"
        ))
        .unwrap();
        let mut registry = ThemeRegistry::default();
        registry.install(package, true).unwrap();
        registry
            .select(crate::theme::ELEGANCE_V2_ID, "star-sage")
            .unwrap();
        let mut settings = aether_core::Settings::default();
        settings
            .set("themePlugins", serde_json::to_value(registry).unwrap())
            .unwrap();
        settings.set("colorIcon", json!("#12345680")).unwrap();
        let (_, value) = palette_update(&settings, "撞色快照", false).unwrap();
        let colors = value[0]["colors"].as_object().unwrap();
        assert_eq!(colors.len(), super::super::catalogs::COLOR_ROLES.len());
        let palette = crate::theme::active_palette(&settings).unwrap();
        assert_eq!(
            colors["colorIcon"],
            crate::theme::color_hex(
                crate::theme::preview_theme_tokens(&palette, false, &settings,).icon
            )
        );
        assert_eq!(settings.string("colorIcon"), "#12345680");
        let preview = crate::theme::preview_theme_tokens(&palette, false, &settings);
        assert_eq!(colors["colorAppBg"], crate::theme::color_hex(preview.app));
        assert_eq!(
            colors["colorPanelBg"],
            crate::theme::color_hex(preview.panel)
        );
    }

    #[test]
    fn saved_contrast_palette_restores_every_scheme_role_after_provider_removal() {
        use aether_core::{
            Settings, Store,
            theme_plugins::{ThemePackage, ThemeRegistry},
        };
        use gpui_kit_material::color::ColorRole;
        let package = ThemePackage::parse(include_bytes!(
            "../../../../../plugins/themes/chinese-elegance-v2.json"
        ))
        .unwrap();
        for candidate in package
            .contributes
            .palettes
            .iter()
            .filter(|p| p.surface_seed.is_some())
        {
            for dark in [false, true] {
                let mut registry = ThemeRegistry::default();
                registry.install(package.clone(), true).unwrap();
                registry.set_enabled(&package.id, true).unwrap();
                registry.select(&package.id, &candidate.id).unwrap();
                let mut settings = Settings::default();
                settings
                    .set("themePlugins", serde_json::to_value(registry).unwrap())
                    .unwrap();
                settings.set("colorIcon", json!("#12345680")).unwrap();
                let original = crate::theme::scheme_for_settings(
                    crate::theme::seed(&settings),
                    dark,
                    &settings,
                );
                let (_, palettes) = palette_update(&settings, "Saved contrast", dark).unwrap();
                let mut restored = Settings::default();
                for (key, value) in super::super::palettes::palette_updates(&palettes[0]) {
                    restored.set(key, value).unwrap();
                }
                let store = Store::open_memory().unwrap();
                store.save_settings(&restored, 0).unwrap();
                let restored = store.load_settings().unwrap();
                let actual = crate::theme::scheme_for_settings(
                    crate::theme::seed(&restored),
                    dark,
                    &restored,
                );
                for role in ColorRole::ALL {
                    assert_eq!(
                        actual.get(*role),
                        original.get(*role),
                        "{} dark={dark} {role:?}",
                        candidate.id
                    );
                }
                assert_eq!(
                    palettes[0]["surfaceSeed"].as_str(),
                    candidate.surface_seed.as_deref()
                );
                assert_eq!(
                    crate::theme::preview_tokens(crate::theme::seed(&restored), dark, &restored),
                    crate::theme::preview_theme_tokens(candidate, dark, &settings)
                );
            }
        }
    }

    #[test]
    fn editing_scripts_preserves_disabled_state_and_reviews_imports() {
        let mut settings = aether_core::Settings::default();
        settings.values.insert(
            "terminalScripts".into(),
            json!([
                {"script":"pwd","scriptPath":"/tmp/selected.sh","enabled":false,"pendingReview":false},
                {"script":"ls","enabled":false,"pendingReview":true}
            ]),
        );
        let (_, value) = script_update(&settings, Some(0), "ls -l").unwrap();
        assert_eq!(value[0]["enabled"], false);
        assert!(value[0].get("scriptPath").is_none());
        let (_, value) = script_update(&settings, Some(1), "pwd").unwrap();
        assert_eq!(value[1]["enabled"], true);
        assert_eq!(value[1]["pendingReview"], false);
        assert!(script_update(&settings, Some(5), "pwd").is_err());
        assert!(script_update(&settings, None, " ").is_err());
    }
}
