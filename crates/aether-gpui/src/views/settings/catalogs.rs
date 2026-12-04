use super::*;
use serde_json::json;
use std::{collections::HashMap, io::Read, path::Path};

pub(super) const COLOR_ROLES: &[&str] = &[
    "colorIcon",
    "colorSelectedFg",
    "colorSelectedBg",
    "colorHoverFg",
    "colorHoverBg",
    "colorPanelBg",
    "colorTextPrimary",
    "colorTextSecondary",
    "colorBorder",
    "colorDivider",
    "colorShadow",
    "colorActiveIconBg",
    "colorTagSelected",
    "colorSearchBg",
    "colorAppBg",
];

impl Explorer {
    /// Validate the complete change before any persistence or appearance effect.
    fn preference_batch(&mut self, updates: Vec<(&str, Value)>, cx: &mut Context<Self>) {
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
                            aether_platform_macos::dialogs::choose_directory(Some(
                                &this.paths.home,
                            )),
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
        let palettes = self.settings.values["customColorPalettes"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let active_seed = self.seed;
        let mut content = div().flex().flex_col().gap_5().child(
            div()
                .text_size(px(12.))
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t(
                    "预览使用当前显示模式，并保留已自定义的细节颜色。",
                    "Previews use the current display mode and keep your color overrides.",
                )),
        );
        for (start, title, english_title) in [
            (0, "经典配色", "Classic palettes"),
            (8, "中国传统色", "Traditional Chinese colors"),
        ] {
            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(ColorRole::ON_SURFACE))
                            .child(self.t(title, english_title)),
                    )
                    .child(div().flex().flex_wrap().gap_3().children(
                        theme::PALETTES.iter().enumerate().skip(start).take(8).map(
                            |(index, (name, seed))| {
                                let seed = *seed;
                                let selected = active_seed == seed;
                                MaterialButton::new(("legacy-palette", index))
                                    .accessibility_label(tr(name))
                                    .variant(if selected {
                                        ButtonVariant::Tonal
                                    } else {
                                        ButtonVariant::Text
                                    })
                                    .tone(ButtonTone::Neutral)
                                    .shape(ButtonShape::Square)
                                    .button_size(ButtonSize::Medium)
                                    .toggle(true)
                                    .selected(selected)
                                    .w(px(180.))
                                    .min_w(px(180.))
                                    .flex_grow(1.)
                                    .h_auto()
                                    .p_3()
                                    .flex_col()
                                    .items_stretch()
                                    .justify_center()
                                    .gap_2()
                                    .child(self.render_palette_preview(index, seed))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .truncate()
                                                    .text_size(px(13.))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .child(tr(name)),
                                            )
                                            .when(selected, |row| {
                                                row.child(
                                                    icon("check")
                                                        .size(px(16.))
                                                        .color(color(ColorRole::ON_SECONDARY)),
                                                )
                                            }),
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.set_setting(
                                            "accentColor",
                                            format!("#{seed:06X}").into(),
                                            cx,
                                        );
                                    }))
                                    .map(|button| {
                                        crate::ui_test::probe(("legacy-palette", index), button)
                                    })
                            },
                        ),
                    )),
            );
        }
        let save_button = MaterialButton::new("save-palette")
            .variant(ButtonVariant::Tonal)
            .child(tr("保存当前配色"))
            .on_click(cx.listener(|this, _, window, cx| {
                this.open_preference_edit(PreferenceEdit::Palette, window, cx);
            }));
        let reset_button = MaterialButton::new("reset-color-roles")
            .variant(ButtonVariant::Text)
            .child(
                div()
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(tr("重置细节颜色")),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                let updates = COLOR_ROLES.iter().map(|key| (*key, Value::Null)).collect();
                this.preference_batch(updates, cx);
            }));
        content
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .pt_4()
                    .border_t_1()
                    .border_color(color(ColorRole::OUTLINE_VARIANT))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(ColorRole::ON_SURFACE))
                            .child(self.t("自定义配色", "Custom palettes")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .items_center()
                            .child(crate::ui_test::probe("save-palette", save_button))
                            .child(reset_button),
                    )
                    .children(palettes.into_iter().enumerate().map(|(index, palette)| {
                        let remove_id = palette["id"].as_str().unwrap_or_default().to_owned();
                        let name = palette["name"].as_str().unwrap_or_default().to_owned();
                        let seed =
                            theme::parse_hex(palette["accentColor"].as_str().unwrap_or_default())
                                .unwrap_or(theme::DEFAULT_SEED);
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .px_3()
                            .py_1()
                            .rounded(px(14.))
                            .bg(color(ColorRole::SURFACE_CONTAINER))
                            .child(div().size(px(24.)).rounded_full().bg(rgb(seed)))
                            .child(
                                MaterialButton::new(("apply-palette", index))
                                    .variant(ButtonVariant::Text)
                                    .flex_1()
                                    .min_w_0()
                                    .justify_start()
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .text_color(color(ColorRole::ON_SURFACE))
                                            .child(name),
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let mut updates = COLOR_ROLES
                                            .iter()
                                            .map(|key| {
                                                (
                                                    *key,
                                                    palette["colors"]
                                                        .get(*key)
                                                        .cloned()
                                                        .unwrap_or(Value::Null),
                                                )
                                            })
                                            .collect::<Vec<_>>();
                                        updates
                                            .push(("accentColor", palette["accentColor"].clone()));
                                        this.preference_batch(updates, cx);
                                    }))
                                    .map(|button| {
                                        crate::ui_test::probe(("apply-palette", index), button)
                                    }),
                            )
                            .child(
                                MaterialButton::new(("remove-palette", index))
                                    .variant(ButtonVariant::Text)
                                    .child(
                                        div()
                                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(tr("删除")),
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let mut palettes =
                                            this.settings.values["customColorPalettes"]
                                                .as_array()
                                                .cloned()
                                                .unwrap_or_default();
                                        palettes.retain(|p| p["id"] != remove_id);
                                        this.set_setting(
                                            "customColorPalettes",
                                            json!(palettes),
                                            cx,
                                        );
                                    }))
                                    .map(|button| {
                                        crate::ui_test::probe(("remove-palette", index), button)
                                    }),
                            )
                    })),
            )
            .into_any_element()
    }

    pub(super) fn render_language_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let languages = self.settings.values["languageOptions"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.setting_switch(
                "followSystemLanguage",
                "跟随系统语言",
                "系统中文使用简体中文，其余语言使用英文。",
                cx,
            ))
            .children(
                languages
                    .into_iter()
                    .filter(|item| item["source"] == "imported")
                    .enumerate()
                    .map(|(index, language)| {
                        let code = language["code"].as_str().unwrap_or_default().to_owned();
                        let remove_code = code.clone();
                        let enable_code = code.clone();
                        let label = format!(
                            "{} · {}%",
                            language["nativeLabel"].as_str().unwrap_or(&code),
                            language["completeness"].as_u64().unwrap_or(0)
                        );
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(
                                MaterialSwitch::new(("language-enabled", index), tr("启用语言"))
                                    .checked(language["enabled"] == true)
                                    .on_change(cx.listener(move |this, enabled: &bool, _, cx| {
                                        let mut options = this.settings.values["languageOptions"]
                                            .as_array()
                                            .cloned()
                                            .unwrap_or_default();
                                        if let Some(item) = options
                                            .iter_mut()
                                            .find(|item| item["code"] == enable_code)
                                        {
                                            item["enabled"] = (*enabled).into();
                                        }
                                        let active = if !*enabled
                                            && this.settings.string("language") == enable_code
                                        {
                                            "en".to_owned()
                                        } else {
                                            this.settings.string("language").to_owned()
                                        };
                                        this.preference_batch(
                                            vec![
                                                ("languageOptions", json!(options)),
                                                ("language", active.into()),
                                            ],
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                MaterialButton::new(("language-pack", index))
                                    .variant(if self.settings.string("language") == code {
                                        ButtonVariant::Tonal
                                    } else {
                                        ButtonVariant::Text
                                    })
                                    .disabled(
                                        language["enabled"] != true
                                            || language.get("messages").is_none(),
                                    )
                                    .child(label)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.preference_batch(
                                            vec![
                                                ("followSystemLanguage", false.into()),
                                                ("language", code.clone().into()),
                                            ],
                                            cx,
                                        )
                                    })),
                            )
                            .child(
                                MaterialButton::new(("language-remove", index))
                                    .variant(ButtonVariant::Text)
                                    .child(tr("删除"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let mut options = this.settings.values["languageOptions"]
                                            .as_array()
                                            .cloned()
                                            .unwrap_or_default();
                                        options.retain(|item| item["code"] != remove_code);
                                        let active =
                                            if this.settings.string("language") == remove_code {
                                                "en".to_owned()
                                            } else {
                                                this.settings.string("language").to_owned()
                                            };
                                        this.preference_batch(
                                            vec![
                                                ("languageOptions", json!(options)),
                                                ("language", active.into()),
                                            ],
                                            cx,
                                        );
                                    })),
                            )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        MaterialButton::new("import-language")
                            .variant(ButtonVariant::Tonal)
                            .child(tr("导入语言包"))
                            .on_click(cx.listener(|this, _, _, cx| this.import_language_pack(cx))),
                    )
                    .child(
                        MaterialButton::new("export-language-template")
                            .variant(ButtonVariant::Text)
                            .child(tr("导出翻译模板"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.native_dialog(
                                    aether_platform_macos::dialogs::save_file(
                                        None,
                                        "Aether-language-template.json",
                                    ),
                                    cx,
                                    move |this, result, cx| match result {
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
            aether_platform_macos::dialogs::choose_files(false, &["json"]),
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
        &aether_platform_macos::MacAtomicFs,
        &aether_platform_macos::MacTrash,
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
