use super::*;

impl Explorer {
    pub(super) fn render_appearance_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mode = self
            .settings_group("contrast", "显示模式", "Appearance mode")
            .child(
                div().flex().flex_wrap().gap_2().children(
                    [("auto", "跟随系统"), ("light", "浅色"), ("dark", "深色")]
                        .into_iter()
                        .enumerate()
                        .map(|(i, (value, label))| {
                            MaterialButton::new(("appearance-mode", i))
                                .variant(if self.settings.string("mode") == value {
                                    ButtonVariant::Tonal
                                } else {
                                    ButtonVariant::Outlined
                                })
                                .icon(icon(match value {
                                    "light" => "light_mode",
                                    "dark" => "dark_mode",
                                    _ => "brightness_auto",
                                }))
                                .child(tr(label))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_setting("mode", value.into(), cx)
                                }))
                        }),
                ),
            )
            .child(self.setting_switch(
                "enableLiquidGlass",
                "Liquid Glass",
                "使用 macOS 26 的原生玻璃材质",
                cx,
            ))
            .when_some(self.assets.native_reason.clone(), |d, reason| {
                d.child(
                    div()
                        .text_size(px(13.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(reason),
                )
            })
            .child(div().max_w(px(320.)).child(self.setting_input(
                "transparency",
                "表面不透明度 0–100",
                window,
                cx,
            )));

        let colors =
            self.settings_group("palette", "主题配色", "Theme colors")
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t(
                            "选择强调色，或应用一套完整配色。",
                            "Choose an accent color or apply a coordinated palette.",
                        )),
                )
                .child(div().flex().flex_wrap().gap_2().children(
                    theme::SEEDS.iter().enumerate().map(|(i, (name, seed))| {
                        let seed = *seed;
                        MaterialButton::new(("seed", i))
                            .variant(ButtonVariant::Text)
                            .w(px(64.))
                            .h(px(76.))
                            .p_1()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .text_color(color(ColorRole::ON_SURFACE))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_setting("accentColor", format!("#{seed:06X}").into(), cx)
                            }))
                            .aria_label(tr(name))
                            .child(crate::views::expressive::SeedSwatch::new(
                                ("seed-shape", i),
                                seed,
                                self.seed == seed,
                            ))
                            .child(div().text_size(px(12.)).child(tr(name)))
                    }),
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_4()
                        .items_center()
                        .child(div().min_w(px(200.)).flex_1().child(self.setting_input(
                            "accentColor",
                            "自定义强调色 #RRGGBB",
                            window,
                            cx,
                        )))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(div().size(px(32.)).rounded_full().bg(rgb(self.seed)))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                                .child(self.t("当前强调色", "Current accent")),
                                        )
                                        .child(
                                            div()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(format!("#{:06X}", self.seed)),
                                        ),
                                ),
                        ),
                )
                .child(self.render_palette_settings(window, cx));

        let mut typography = self
            .settings_group("text_fields", "文字与密度", "Typography & density")
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(div().min_w(px(200.)).flex_1().child(self.setting_input(
                        "fontFamily",
                        "字体名称（system 为系统字体）",
                        window,
                        cx,
                    )))
                    .child(
                        MaterialButton::new("load-fonts")
                            .variant(ButtonVariant::Outlined)
                            .icon(icon("font_download"))
                            .child(tr("查看已安装字体"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                match aether_platform_macos::workspace::fonts() {
                                    Ok(fonts) => this.fonts = fonts,
                                    Err(error) => this.error = Some(error.to_string()),
                                }
                                cx.notify();
                            })),
                    ),
            );
        if !self.fonts.is_empty() {
            typography = typography.child(
                div()
                    .id("font-options")
                    .h(px(160.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .children(self.fonts.iter().take(200).enumerate().map(|(i, font)| {
                        let value = font.clone();
                        MaterialButton::new(("font", i))
                            .variant(ButtonVariant::Text)
                            .button_size(ButtonSize::Small)
                            .child(value.clone())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_setting("fontFamily", value.clone().into(), cx)
                            }))
                    })),
            );
        }
        typography = typography.child(
            div().flex().flex_wrap().gap_2().children(
                [
                    ("relaxed", "宽松"),
                    ("normal", "标准"),
                    ("compact", "紧凑"),
                    ("ultra", "极致"),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (value, label))| {
                    MaterialButton::new(("density", i))
                        .variant(if self.settings.string("listDensity") == value {
                            ButtonVariant::Tonal
                        } else {
                            ButtonVariant::Outlined
                        })
                        .child(tr(label))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_setting("listDensity", value.into(), cx)
                        }))
                }),
            ),
        );
        let mut dimensions = div().flex().flex_wrap().gap_4();
        for (key, label) in [
            ("gridWidth", "网格宽度 100–400"),
            ("gridHeight", "网格高度 100–400"),
            ("gridGap", "网格间距 4–64"),
            ("columnWidth", "分栏宽度 200–600"),
            ("columnHeight", "分栏条目高度 40–120"),
        ] {
            dimensions = dimensions.child(
                div()
                    .min_w(px(200.))
                    .flex_1()
                    .child(self.setting_input(key, label, window, cx)),
            );
        }
        typography = typography.child(dimensions);

        let mut details = div().flex().flex_wrap().gap_4();
        for (key, label) in [
            ("colorIcon", "图标"),
            ("colorSelectedFg", "选中文字"),
            ("colorSelectedBg", "选中背景"),
            ("colorHoverFg", "悬停文字"),
            ("colorHoverBg", "悬停背景"),
            ("colorPanelBg", "面板背景"),
            ("colorTextPrimary", "主要文字"),
            ("colorTextSecondary", "辅助文字"),
            ("colorBorder", "边框"),
            ("colorDivider", "分隔线"),
            ("colorShadow", "阴影"),
            ("colorActiveIconBg", "活动图标背景"),
            ("colorTagSelected", "标签选中"),
            ("colorSearchBg", "搜索框背景"),
            ("colorAppBg", "应用背景"),
        ] {
            details = details.child(
                div()
                    .min_w(px(200.))
                    .flex_1()
                    .child(self.setting_input(key, label, window, cx)),
            );
        }
        let language = self
            .settings_group("language", "语言", "Language")
            .child(
                div().flex().flex_wrap().gap_2().children(
                    [
                        (Language::Chinese, "zh", "简体中文"),
                        (Language::English, "en", "English"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (language, value, label))| {
                        MaterialButton::new(("language", i))
                            .variant(if self.language == language {
                                ButtonVariant::Tonal
                            } else {
                                ButtonVariant::Outlined
                            })
                            .child(tr(label))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_setting("followSystemLanguage", false.into(), cx);
                                this.set_setting("language", value.into(), cx)
                            }))
                    }),
                ),
            )
            .child(self.render_language_settings(cx));

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(mode)
            .child(colors)
            .child(typography)
            .child(
                self.settings_group("tune", "自定义工作台颜色", "Workbench colors")
                    .child(details),
            )
            .child(language)
            .child(self.render_appearance_extras(window, cx))
            .into_any_element()
    }
}
