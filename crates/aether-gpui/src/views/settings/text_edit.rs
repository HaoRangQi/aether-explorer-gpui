use super::*;
use serde_json::json;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreferenceEdit {
    Text {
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
            .into_any_element()
    }

    pub(crate) fn preference_title(&self, edit: PreferenceEdit) -> String {
        match edit {
            PreferenceEdit::Text { label, .. } => tr(label),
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
        let initial = match edit {
            PreferenceEdit::Text { key, .. } => self.settings.string(key).to_owned(),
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
            PreferenceEdit::Text { label, .. } => tr(label),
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
                            "打开终端时会预览脚本，并由你确认执行。",
                            "Review and confirm the script when opening a terminal.",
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
        let text = self.input("preference-value", cx);
        let update = match edit {
            PreferenceEdit::Text { key, .. } => Ok((key, Value::String(text))),
            PreferenceEdit::Palette => palette_update(&self.settings, text.trim()),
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
    let colors = super::catalogs::COLOR_ROLES
        .iter()
        .filter_map(|key| {
            settings
                .values
                .get(*key)
                .filter(|value| value.is_string())
                .map(|value| ((*key).to_owned(), value.clone()))
        })
        .collect::<serde_json::Map<_, _>>();
    palettes.retain(|palette| palette["name"] != name);
    palettes.insert(
        0,
        json!({"id":id,"name":name,"accentColor":format!("#{:06X}",theme::seed(settings)),"colors":colors}),
    );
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
        let (key, value) = palette_update(&settings, "My palette").unwrap();
        settings.set(key, value).unwrap();
        let first = settings.values[key][0]["id"].clone();
        let (_, value) = palette_update(&settings, "My palette").unwrap();
        assert_eq!(value.as_array().unwrap().len(), 1);
        assert_eq!(value[0]["id"], first);
        assert_eq!(value[0]["colors"]["colorIcon"], "#AABBCC");
        assert!(palette_update(&settings, "").is_err());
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
