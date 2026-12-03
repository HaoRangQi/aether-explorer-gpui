use super::*;
use serde_json::json;
use std::{collections::HashMap, io::Read, path::Path};

const COLOR_ROLES: &[&str] = &[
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
    fn preference_draft(
        &mut self,
        key: &str,
        initial: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some(input) = self.setting_inputs.get(key) {
            return input.clone();
        }
        let input = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_value(initial.to_owned(), window, cx);
            state
        });
        self.setting_inputs.insert(key.to_owned(), input.clone());
        input
    }

    pub(super) fn forget_preference_inputs(&mut self, prefix: &str) {
        self.setting_inputs
            .retain(|key, _| !key.starts_with(prefix));
        self.setting_subscriptions
            .retain(|key, _| !key.starts_with(prefix));
    }

    /// Validate the complete change before any persistence or appearance effect.
    fn preference_batch(&mut self, updates: Vec<(&str, Value)>, cx: &mut Context<Self>) {
        let mut next = self.settings.clone();
        for (key, value) in &updates {
            next.values.insert((*key).into(), value.clone());
        }
        if let Err(error) = next.validate() {
            self.error = Some(error.to_string());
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
                                            this.forget_preference_inputs("defaultHomePath");
                                        }
                                        Err(error) => {
                                            this.error = Some(error.to_string());
                                            cx.notify();
                                        }
                                    }
                                }
                                Ok(None) => {}
                                Err(error) => {
                                    this.error = Some(error.to_string());
                                    cx.notify();
                                }
                            },
                        )
                    })),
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
                                    this.forget_preference_inputs("defaultHomePath");
                                }
                                Err(error) => {
                                    this.error = Some(error.to_string());
                                    cx.notify();
                                }
                            }
                        }
                    })),
            )
            .child(
                MaterialButton::new("reset-default-home")
                    .variant(ButtonVariant::Text)
                    .child(tr("以收藏为首页"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_setting("defaultHomePath", "aether://favorites".into(), cx);
                        this.forget_preference_inputs("defaultHomePath");
                    })),
            )
            .into_any_element()
    }

    pub(super) fn render_palette_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = self.preference_draft("palette-name", "", window, cx);
        let palettes = self.settings.values["customColorPalettes"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let active_seed = self.seed;
        let mut content = div().flex().flex_col().gap_5();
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
                    .child(
                        div().flex().flex_wrap().gap_3().children(
                            theme::LEGACY_PALETTES
                                .iter()
                                .enumerate()
                                .skip(start)
                                .take(8)
                                .map(|(index, (name, colors))| {
                                    let seed = colors[0];
                                    let selected = active_seed == seed;
                                    MaterialButton::new(("legacy-palette", index))
                                        .accessibility_label(tr(name))
                                        .variant(ButtonVariant::Tonal)
                                        .button_size(ButtonSize::Small)
                                        .toggle(true)
                                        .selected(selected)
                                        .w(px(156.))
                                        .min_w(px(156.))
                                        .flex_grow(1.)
                                        .h(px(72.))
                                        .px_3()
                                        .py_2()
                                        .flex_col()
                                        .items_stretch()
                                        .justify_center()
                                        .gap_2()
                                        .rounded(px(12.))
                                        .bg(color(if selected {
                                            ColorRole::PRIMARY_CONTAINER
                                        } else {
                                            ColorRole::SURFACE_CONTAINER
                                        }))
                                        .when(selected, |button| {
                                            button
                                                .border_1()
                                                .border_color(color(ColorRole::PRIMARY))
                                        })
                                        .child(div().flex().gap_1().children(colors.iter().map(
                                            |color| {
                                                div()
                                                    .flex_1()
                                                    .h(px(20.))
                                                    .rounded(px(5.))
                                                    .bg(rgb(*color))
                                            },
                                        )))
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
                                                        .text_color(color(ColorRole::ON_SURFACE))
                                                        .child(tr(name)),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.))
                                                        .text_color(color(
                                                            ColorRole::ON_SURFACE_VARIANT,
                                                        ))
                                                        .child(format!("#{seed:06X}")),
                                                )
                                                .when(selected, |row| {
                                                    row.child(
                                                        icon("check")
                                                            .size(px(16.))
                                                            .color(color(ColorRole::PRIMARY)),
                                                    )
                                                }),
                                        )
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.set_setting(
                                                "accentColor",
                                                format!("#{seed:06X}").into(),
                                                cx,
                                            );
                                            this.forget_preference_inputs("accentColor");
                                        }))
                                }),
                        ),
                    ),
            );
        }
        let save_button = MaterialButton::new("save-palette")
            .variant(ButtonVariant::Tonal)
            .child(tr("保存当前配色"))
            .on_click(cx.listener(|this, _, window, cx| {
                let Some(input) = this.setting_inputs.get("palette-name").cloned() else { return; };
                let name = input.read(cx).value().trim().to_string();
                if name.is_empty() { this.error = Some(tr("请输入配色名称")); cx.notify(); return; }
                let mut palettes = this.settings.values["customColorPalettes"].as_array().cloned().unwrap_or_default();
                let existing_id = palettes.iter().find(|p| p["name"] == name).and_then(|p| p["id"].as_str()).map(str::to_owned);
                let id = existing_id.unwrap_or_else(|| format!("palette-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
                let colors = COLOR_ROLES.iter().filter_map(|key| this.settings.values.get(*key).filter(|v| v.is_string()).map(|v| ((*key).to_string(), v.clone()))).collect::<serde_json::Map<_,_>>();
                palettes.retain(|p| p["name"] != name);
                palettes.insert(0, json!({"id":id,"name":name,"accentColor":this.settings.string("accentColor"),"colors":colors}));
                if palettes.len() > 24 { this.error = Some(tr("最多保存 24 套配色，请先删除一套。")); cx.notify(); return; }
                this.set_setting("customColorPalettes", json!(palettes), cx);
                input.update(cx, |input,cx| input.set_value("", window, cx));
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
                this.forget_preference_inputs("color");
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
                            .child(
                                div().flex_1().min_w(px(176.)).child(
                                    TextField::new("palette-name", &name)
                                        .w_full()
                                        .label(tr("配色名称"))
                                        .outlined()
                                        .shape(TextFieldShape::Rounded)
                                        .density(TextFieldDensity::Compact)
                                        .map(|field| crate::ui_test::probe("palette-name", field)),
                                ),
                            )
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
                                        this.forget_preference_inputs("color");
                                        this.forget_preference_inputs("accentColor");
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

    pub(super) fn render_script_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let scripts = self.settings.values["terminalScripts"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let draft = self.preference_draft("terminal-new-script", "", window, cx);
        let mut content = div().flex().flex_col().gap_3().child(
            div()
                .text_size(px(13.))
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(tr("启用的脚本按顺序执行。导入的脚本需检查内容后启用。")),
        );
        for (index, script) in scripts.iter().enumerate() {
            let input = self.preference_draft(
                &format!("terminal-script-{index}"),
                script["script"].as_str().unwrap_or_default(),
                window,
                cx,
            );
            let pending = script["pendingReview"] == true;
            content = content.child(
                Self::settings_control()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .items_center()
                    .child(
                        MaterialSwitch::new(("script-enabled", index), tr("启用脚本"))
                            .checked(script["enabled"] == true)
                            .disabled(pending)
                            .on_change(cx.listener(move |this, enabled: &bool, _, cx| {
                                let mut scripts = this.settings.values["terminalScripts"]
                                    .as_array()
                                    .cloned()
                                    .unwrap_or_default();
                                if let Some(script) = scripts.get_mut(index) {
                                    script["enabled"] = (*enabled).into();
                                }
                                this.set_setting("terminalScripts", json!(scripts), cx);
                            })),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            TextField::new(("script-command", index), &input)
                                .w_full()
                                .outlined()
                                .shape(TextFieldShape::Rounded)
                                .density(TextFieldDensity::Compact)
                                .label(tr("命令")),
                        ),
                    )
                    .child(
                        MaterialButton::new(("script-save", index))
                            .variant(ButtonVariant::Text)
                            .child(if pending {
                                tr("审阅并启用")
                            } else {
                                tr("保存")
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let Some(input) =
                                    this.setting_inputs.get(&format!("terminal-script-{index}"))
                                else {
                                    return;
                                };
                                let command = input.read(cx).value().to_string();
                                let mut scripts = this.settings.values["terminalScripts"]
                                    .as_array()
                                    .cloned()
                                    .unwrap_or_default();
                                if let Some(script) = scripts.get_mut(index) {
                                    script["script"] = command.into();
                                    if pending {
                                        script["enabled"] = true.into();
                                        script["pendingReview"] = false.into();
                                    }
                                }
                                this.set_setting("terminalScripts", json!(scripts), cx);
                            })),
                    )
                    .child(
                        MaterialButton::new(("script-remove", index))
                            .variant(ButtonVariant::Text)
                            .child(tr("删除"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let mut scripts = this.settings.values["terminalScripts"]
                                    .as_array()
                                    .cloned()
                                    .unwrap_or_default();
                                if index < scripts.len() {
                                    scripts.remove(index);
                                }
                                this.set_setting("terminalScripts", json!(scripts), cx);
                                this.forget_preference_inputs("terminal-script-");
                            })),
                    ),
            );
        }
        content
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div().flex_1().min_w(px(200.)).child(
                            TextField::new("new-script-command", &draft)
                                .w_full()
                                .outlined()
                                .shape(TextFieldShape::Rounded)
                                .label(tr("新脚本命令"))
                                .density(TextFieldDensity::Compact),
                        ),
                    )
                    .child(
                        MaterialButton::new("script-add")
                            .variant(ButtonVariant::Tonal)
                            .child(tr("添加脚本"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                let Some(input) =
                                    this.setting_inputs.get("terminal-new-script").cloned()
                                else {
                                    return;
                                };
                                let command = input.read(cx).value().to_string();
                                if command.trim().is_empty() {
                                    this.error = Some(tr("请输入脚本命令"));
                                    cx.notify();
                                    return;
                                }
                                let mut scripts = this.settings.values["terminalScripts"]
                                    .as_array()
                                    .cloned()
                                    .unwrap_or_default();
                                scripts.push(
                                    json!({"script":command,"enabled":true,"pendingReview":false}),
                                );
                                if scripts.len() > 128 {
                                    this.error = Some(tr("最多保存 128 条脚本"));
                                    cx.notify();
                                    return;
                                }
                                this.set_setting("terminalScripts", json!(scripts), cx);
                                input.update(cx, |input, cx| input.set_value("", window, cx));
                            })),
                    )
                    .child(
                        MaterialButton::new("script-file")
                            .variant(ButtonVariant::Outlined)
                            .icon(icon("folder_open"))
                            .child(tr("选择脚本文件"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.native_dialog_in(
                                    aether_platform_macos::dialogs::choose_files(
                                        false,
                                        &["sh", "bash", "zsh", "command", "py", "js"],
                                    ),
                                    window,
                                    cx,
                                    move |this, result, window, cx| match result {
                                        Ok(files) => {
                                            if let Some(path) = files.first() {
                                                let Some(path_text) = path.to_str() else {
                                                    this.error = Some(tr("此设置需要 UTF-8 路径"));
                                                    cx.notify();
                                                    return;
                                                };
                                                let interpreter =
                                                    match path.extension().and_then(|s| s.to_str())
                                                    {
                                                        Some("py") => "python3",
                                                        Some("js") => "node",
                                                        Some("bash") => "bash",
                                                        _ => "zsh",
                                                    };
                                                let command = format!(
                                                    "{interpreter} '{}'",
                                                    path_text.replace('\'', "'\\''")
                                                );
                                                if let Some(input) = this
                                                    .setting_inputs
                                                    .get("terminal-new-script")
                                                    .cloned()
                                                {
                                                    input.update(cx, |input, cx| {
                                                        input.set_value(command, window, cx)
                                                    });
                                                }
                                            }
                                        }
                                        Err(error) => {
                                            this.error = Some(error.to_string());
                                            cx.notify();
                                        }
                                    },
                                )
                            })),
                    ),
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
                                            this.error = Some(error.to_string());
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
                    this.error = Some(error.to_string());
                    cx.notify();
                }
            },
        )
    }
}

fn read_language_pack(path: &Path) -> Result<Value, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > 2 * 1024 * 1024 {
        return Err("Language pack exceeds 2 MiB".into());
    }
    let value: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let code = value["code"].as_str().ok_or("Missing language code")?;
    if code.is_empty()
        || code.len() > 32
        || !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        || matches!(code, "zh" | "en")
    {
        return Err("Use a language code other than the built-in zh/en".into());
    }
    let messages: HashMap<String, String> =
        serde_json::from_value(value["messages"].clone()).map_err(|e| e.to_string())?;
    crate::i18n::validate_pack(&messages)?;
    let pack = json!({"code":code,"label":value["label"],"nativeLabel":value["nativeLabel"],"source":"imported","enabled":true,
        "completeness":messages.len()*100/crate::i18n::message_count().max(1),"messages":messages});
    aether_core::Settings::default()
        .set("languageOptions", json!([pack.clone()]))
        .map_err(|e| e.to_string())?;
    Ok(pack)
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    use aether_core::{
        ConflictStrategy, OperationContext,
        operations::{FileOperation, execute_operation, prepare_operation},
    };
    let plan = prepare_operation(
        FileOperation::CreateFile {
            parent: path.parent().ok_or("Missing parent directory")?.into(),
            name: path.file_name().ok_or("Missing file name")?.into(),
            contents: serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?,
        },
        ConflictStrategy::Replace,
    )
    .map_err(|e| e.to_string())?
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
            .find_map(|e| e.error.as_ref().map(ToString::to_string))
            .unwrap_or_else(|| "Export did not complete".into()))
    }
}
