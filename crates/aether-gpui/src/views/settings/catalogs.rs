use super::*;
use serde_json::json;
use std::{collections::HashMap, io::Read, path::Path};

pub(super) use aether_core::settings::colors::COLOR_ROLES;

impl Explorer {
    /// Validate the complete change before any persistence or appearance effect.
    pub(super) fn preference_batch(&mut self, updates: Vec<(&str, Value)>, cx: &mut Context<Self>) {
        let mut next = self.settings.clone();
        for (key, value) in &updates {
            next.values.insert((*key).into(), value.clone());
        }
        if let Err(error) = next.validate() {
            self.error = Some(crate::i18n::display_error(error));
            cx.notify();
            return;
        }
        self.settings = next;
        for (key, value) in updates {
            self.set_setting(key, value, cx);
        }
    }

    pub(super) fn render_home_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(
                MaterialButton::new("choose-default-home")
                    .variant(ButtonVariant::Tonal)
                    .icon(icon("folder_open"))
                    .child(tr("选择首页文件夹"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.native_dialog(
                            aether_platform::dialogs::choose_directory(Some(&this.paths.home)),
                            cx,
                            move |this, result, cx| match result {
                                Ok(Some(path)) => {
                                    match aether_core::Settings::local_path_value(&path) {
                                        Ok(value) => {
                                            this.set_setting("defaultHomePath", value, cx);
                                        }
                                        Err(error) => {
                                            this.error = Some(crate::i18n::display_error(error));
                                            cx.notify();
                                        }
                                    }
                                }
                                Ok(None) => {}
                                Err(error) => {
                                    this.error = Some(crate::i18n::display_error(error));
                                    cx.notify();
                                }
                            },
                        )
                    }))
                    .map(|button| crate::ui_test::probe("choose-default-home", button)),
            )
            .child(
                MaterialButton::new("current-default-home")
                    .variant(ButtonVariant::Text)
                    .disabled(self.local_directory().is_none())
                    .child(self.t("以当前文件夹为首页", "Use current folder"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(path) = this.local_directory() {
                            match aether_core::Settings::local_path_value(&path) {
                                Ok(value) => {
                                    this.set_setting("defaultHomePath", value, cx);
                                }
                                Err(error) => {
                                    this.error = Some(crate::i18n::display_error(error));
                                    cx.notify();
                                }
                            }
                        }
                    }))
                    .map(|button| crate::ui_test::probe("current-default-home", button)),
            )
            .child(
                MaterialButton::new("reset-default-home")
                    .variant(ButtonVariant::Text)
                    .child(self.t("使用用户首页", "Use home dashboard"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_setting("defaultHomePath", "aether://home".into(), cx);
                    }))
                    .map(|button| crate::ui_test::probe("reset-default-home", button)),
            )
            .child(
                MaterialButton::new("favorites-default-home")
                    .variant(ButtonVariant::Text)
                    .child(tr("以收藏为首页"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_setting("defaultHomePath", "aether://favorites".into(), cx)
                    })),
            )
            .into_any_element()
    }

    pub(super) fn render_palette_settings(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "点击配色应用整套颜色；之后仍可单独调整细节。",
                        "Select a palette to apply all its colors, then adjust individual details.",
                    )),
            )
            .child(self.render_theme_palette_settings(cx))
            .into_any_element()
    }

    pub(super) fn render_language_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let languages = aether_core::language_plugins::options(&self.settings);
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.setting_switch(
                "followSystemLanguage",
                "跟随系统语言",
                "优先使用已启用的系统语言；未安装对应语言时使用英文。",
                cx,
            ))
            .child(
                div().flex().flex_wrap().gap_2().children(
                    languages
                        .iter()
                        .filter(|p| p["enabled"] == true && p["messages"].is_object())
                        .map(|entry| {
                            let code = entry["code"].as_str().unwrap_or_default().to_owned();
                            let probe = format!("language-use:{code}");
                            let selected = !self.settings.bool("followSystemLanguage")
                                && self.settings.string("language") == code;
                            MaterialButton::new(probe.clone())
                                .variant(if selected {
                                    ButtonVariant::Tonal
                                } else {
                                    ButtonVariant::Text
                                })
                                .child(entry["nativeLabel"].as_str().unwrap_or(&code).to_owned())
                                .when(selected, |v| v.icon(icon("check")))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.preference_batch(
                                        vec![
                                            ("followSystemLanguage", false.into()),
                                            ("language", code.clone().into()),
                                        ],
                                        cx,
                                    )
                                }))
                                .map(|v| crate::ui_test::probe(probe, v))
                        }),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        MaterialButton::new("manage-language-plugins")
                            .variant(ButtonVariant::Tonal)
                            .child(self.t("管理语言插件", "Manage language plugins"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.settings_section = 8;
                                cx.notify();
                            }))
                            .map(|v| crate::ui_test::probe("manage-language-plugins", v)),
                    )
                    .child(
                        MaterialButton::new("import-language")
                            .variant(ButtonVariant::Text)
                            .child(tr("导入语言包"))
                            .on_click(cx.listener(|this, _, _, cx| this.import_language_pack(cx))),
                    )
                    .child(
                        MaterialButton::new("export-language-template")
                            .variant(ButtonVariant::Text)
                            .child(tr("导出翻译模板"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.native_dialog(
                                    aether_platform::dialogs::save_file(
                                        None,
                                        "Aether-language-template.json",
                                    ),
                                    cx,
                                    |this, result, cx| match result {
                                        Ok(Some(path)) => this.job(
                                            move || write_json(&path, &crate::i18n::template()),
                                            |this, result, cx| match result {
                                                Ok(()) => {
                                                    this.show_notice(tr("翻译模板已导出"), cx)
                                                }
                                                Err(error) => this.error = Some(error),
                                            },
                                            cx,
                                        ),
                                        Ok(None) => {}
                                        Err(error) => {
                                            this.error = Some(crate::i18n::display_error(error));
                                            cx.notify();
                                        }
                                    },
                                )
                            })),
                    ),
            )
            .into_any_element()
    }

    fn import_language_pack(&mut self, cx: &mut Context<Self>) {
        self.native_dialog(
            aether_platform::dialogs::choose_files(false, &["json"]),
            cx,
            move |this, result, cx| match result {
                Ok(files) => {
                    let Some(path) = files.into_iter().next() else {
                        return;
                    };
                    this.job(
                        move || read_language_pack(&path),
                        |this, result, cx| match result {
                            Ok(pack) => {
                                let mut options = this.settings.values["languageOptions"]
                                    .as_array()
                                    .cloned()
                                    .unwrap_or_default();
                                if options.iter().any(|item| item["code"] == pack["code"] && item["source"] == "plugin") {
                                    this.error = Some(this.t("此语言已有插件。请使用其他语言代码；更新已有插件请使用插件安装入口。", "A plugin already provides this language. Use another language code, or update the plugin through plugin installation."));
                                    return;
                                }
                                options.retain(|item| item["code"] != pack["code"]);
                                options.push(pack);
                                this.set_setting("languageOptions", json!(options), cx);
                                this.show_notice(tr("语言包已导入，点击语言名称应用"), cx);
                            }
                            Err(error) => this.error = Some(error),
                        },
                        cx,
                    );
                }
                Err(error) => {
                    this.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
            },
        )
    }
}

fn read_language_pack(path: &Path) -> Result<Value, crate::i18n::UiError> {
    let file = std::fs::File::open(path).map_err(crate::i18n::UiError::from)?;
    let mut bytes = Vec::new();
    file.take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(crate::i18n::UiError::from)?;
    if bytes.len() > 2 * 1024 * 1024 {
        return Err("语言包不能超过 2 MiB。".into());
    }
    let value: Value = serde_json::from_slice(&bytes).map_err(crate::i18n::UiError::from)?;
    let code = value["code"].as_str().ok_or("语言包缺少语言代码。")?;
    if code.is_empty()
        || code.len() > 32
        || !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        || matches!(code, "zh" | "en")
    {
        return Err("请使用有效且不同于内置 zh/en 的语言代码。".into());
    }
    let messages: HashMap<String, String> =
        serde_json::from_value(value["messages"].clone()).map_err(crate::i18n::UiError::from)?;
    crate::i18n::validate_pack(&messages)?;
    let pack = json!({"code":code,"label":value["label"],"nativeLabel":value["nativeLabel"],"source":"imported","enabled":true,
        "completeness":messages.len()*100/crate::i18n::message_count().max(1),"messages":messages});
    aether_core::Settings::default()
        .set("languageOptions", json!([pack.clone()]))
        .map_err(crate::i18n::UiError::from)?;
    Ok(pack)
}

fn write_json(path: &Path, value: &Value) -> Result<(), crate::i18n::UiError> {
    use aether_core::{
        ConflictStrategy, OperationContext,
        operations::{FileOperation, execute_operation, prepare_operation},
    };
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: path.parent().ok_or("请选择保存目录。")?.into(),
            name: path.file_name().ok_or("请输入文件名。")?.into(),
            contents: serde_json::to_vec_pretty(value).map_err(crate::i18n::UiError::from)?,
        },
        ConflictStrategy::Replace,
    )
    .map_err(crate::i18n::UiError::from)?
    .confirm();
    let result = execute_operation(
        &plan,
        &aether_platform::NativeAtomicFs,
        &aether_platform::NativeTrash,
        &OperationContext::default(),
    );
    if result.effects.iter().any(|e| e.outcome.succeeded()) {
        Ok(())
    } else {
        Err(result
            .effects
            .iter()
            .find_map(|e| e.error.clone().map(crate::i18n::UiError::from))
            .unwrap_or_else(|| "导出未完成，请重试。".into()))
    }
}
