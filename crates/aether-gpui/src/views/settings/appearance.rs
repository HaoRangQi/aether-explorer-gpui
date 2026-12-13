use super::*;

fn base_seed_selected(settings: &aether_core::Settings, seed: u32) -> bool {
    theme::seed(settings) == seed && theme::surface_seed(settings).is_none()
}

impl Explorer {
    pub(super) fn render_appearance_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mode = self.render_appearance_mode(window, cx);
        let single_color_base = base_seed_selected(&self.settings, self.seed);
        let advanced = self
            .settings_search
            .advanced_colors
            .get_or_insert_with(|| cx.new(|_| false))
            .clone();
        if let Some((super::search_catalog::Reveal::Advanced, key)) = self.settings_search.reveal {
            advanced.update(cx, |open, _| *open = true);
            self.settings_search
                .active_color
                .get_or_insert_with(|| cx.new(|_| None))
                .update(cx, |active, _| *active = Some(key));
            self.settings_search.reveal = None;
        }
        let advanced_open = *advanced.read(cx);
        let color_groups = [
            (
                "text_fields",
                "文字",
                "Text",
                &[
                    ("colorTextPrimary", "主要文字"),
                    ("colorTextSecondary", "辅助文字"),
                    ("colorSelectedFg", "选中文字"),
                    ("colorHoverFg", "悬停文字"),
                ][..],
            ),
            (
                "layers",
                "背景",
                "Backgrounds",
                &[
                    ("colorAppBg", "应用背景"),
                    ("colorPanelBg", "文件区与面板背景"),
                    ("colorSearchBg", "搜索框背景"),
                    ("colorSelectedBg", "选中背景"),
                    ("colorHoverBg", "悬停背景"),
                ][..],
            ),
            (
                "label",
                "图标与标签",
                "Icons & tags",
                &[
                    ("colorIcon", "图标"),
                    ("colorActiveIconBg", "活动图标背景"),
                    ("colorTagSelected", "标签选中"),
                ][..],
            ),
            (
                "border_style",
                "边框与效果",
                "Borders & effects",
                &[
                    ("colorBorder", "边框"),
                    ("colorDivider", "分隔线"),
                    ("colorShadow", "阴影"),
                ][..],
            ),
        ];
        let overridden = color_groups
            .iter()
            .flat_map(|(_, _, _, fields)| *fields)
            .filter(|(key, _)| self.settings.values.get(*key).is_some_and(Value::is_string))
            .count();
        let mut colors = self
            .appearance_section("palette", "主题配色", "Theme colors")
            .child(
                div()
                    .text_size(crate::theme::text_size(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "选择即应用，并自动绑定到当前主题；配色不随主题二次变色。",
                        "Choose a palette to apply and bind it to the current theme. Its colors stay unchanged.",
                    )),
            )
            .child(
                div().min_w_0().flex().flex_wrap().gap_1().children(
                    theme::SEEDS.iter().enumerate().map(|(i, (name, seed))| {
                        let seed = *seed;
                        let selected = single_color_base && self.seed == seed;
                        MaterialButton::new(("seed", i))
                            .variant(if selected {
                                ButtonVariant::Outlined
                            } else {
                                ButtonVariant::Text
                            })
                            .tone(ButtonTone::Neutral)
                            .shape(ButtonShape::Square)
                            .toggle(true)
                            .selected(selected)
                            .w(px(64.))
                            .h(px(74.))
                            .p_1()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_setting("accentColor", format!("#{seed:06X}").into(), cx);
                            }))
                            .aria_label(tr(name))
                            .child(crate::views::expressive::SeedSwatch::new(
                                ("seed-shape", i),
                                seed,
                                selected,
                            ))
                            .child(div().text_size(crate::theme::text_size(12.)).child(tr(name)))
                            .map(|button| crate::ui_test::probe(("seed", i), button))
                    }),
                ),
            )
            .child(Self::settings_connected_rows().child(self.setting_color(
                "accentColor",
                "自定义强调色",
                window,
                cx,
            )))
            .child(self.render_palette_library(window, cx))
            .child(
                MaterialButton::new("settings-advanced-colors-toggle")
                    .variant(ButtonVariant::Text)
                    .w_full()
                    .h_auto()
                    .min_h(px(52.))
                    .px_4()
                    .py_3()
                    .rounded(px(20.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .text_color(color(ColorRole::ON_SURFACE))
                    .justify_start()
                    .gap_3()
                    .icon(icon("tune").size(px(20.)).color(color(ColorRole::ON_SURFACE_VARIANT)))
                    .child(
                        div().min_w_0().flex_1().flex().flex_col().gap_1()
                            .child(div().text_size(crate::theme::text_size(14.)).font_weight(crate::theme::font_weight(FontWeight::MEDIUM)).child(self.t("高级颜色", "Advanced colors")))
                            .child(div().text_size(crate::theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(if overridden == 0 {
                                    self.t("细调 15 个工作台颜色 · 当前跟随主题", "Fine-tune 15 workbench colors · Following theme")
                                } else {
                                    if self.language == Language::Chinese {
                                        format!("细调 15 个工作台颜色 · 已自定义 {overridden} 项")
                                    } else {
                                        format!("Fine-tune 15 workbench colors · {overridden} customized")
                                    }
                                })),
                    )
                    .child(icon(if advanced_open { "expand_less" } else { "expand_more" }).size(px(20.)))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        advanced.update(cx, |open, cx| {
                            *open = !*open;
                            cx.notify();
                        });
                        cx.notify();
                    }))
                    .map(|button| crate::ui_test::probe("settings-advanced-colors-toggle", button)),
            );
        if advanced_open {
            let mut details = div().min_w_0().flex().flex_col().gap_5().child(
                div()
                    .text_size(crate::theme::text_size(12.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "展开颜色可调整不透明度；背景支持透明玻璃。随时可以恢复为主题颜色。",
                        "Expand a color to adjust opacity. Backgrounds also support glass. Restore the theme color at any time.",
                    )),
            );
            for (index, (symbol, title, english_title, fields)) in
                color_groups.into_iter().enumerate()
            {
                let mut group = self.settings_section(symbol, title, english_title);
                if index > 0 {
                    group = group
                        .pt_4()
                        .border_t_1()
                        .border_color(color(ColorRole::OUTLINE_VARIANT).opacity(0.35));
                }
                let mut grid = Self::settings_grid(window);
                for &(key, label) in fields {
                    grid = grid.child(self.setting_color(key, label, window, cx));
                }
                details = details.child(crate::ui_test::probe(
                    format!("settings-color-group-{index}"),
                    group.child(grid),
                ));
            }
            colors = colors.child(gpui_kit_material::motion::disclosure(
                "settings-advanced-colors-enter",
                true,
                div().child(crate::ui_test::probe("settings-advanced-colors", details)),
            ));
        }
        let saved_palettes = self.render_saved_palettes(window, cx);
        colors = colors.child(self.setting_anchor("customColorPalettes", saved_palettes));
        let layout = self.render_file_layout_settings(window, cx);
        let typography = self.render_typography_settings(window, cx);
        let has_materials =
            aether_core::material_plugins::MaterialRegistry::from_settings(&self.settings)
                .has_installed();
        let vertical_tab_width = self.setting_slider("verticalTabsWidth", "标签栏宽度", window, cx);
        let tab_layout = self
            .settings_section("view_sidebar", "标签布局", "Tab layout")
            .child(self.setting_switch(
                "verticalTabs",
                "垂直标签",
                "在左侧按组显示标签；关闭后恢复水平标签，分组保留。",
                cx,
            ))
            .child(self.setting_switch(
                "verticalTabsCollapsed",
                "收起垂直标签栏",
                "窄栏仍显示标签或分组首字；悬停可看全名，不关闭标签。",
                cx,
            ))
            .when(self.settings.bool("verticalTabs"), |layout| {
                layout.child(vertical_tab_width)
            });
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_5()
            .child(self.setting_anchor("mode", crate::ui_test::probe("settings-card-mode", mode)))
            .child(crate::ui_test::probe("settings-card-colors", colors))
            .child(self.render_context_menu_settings(cx))
            .child(self.setting_anchor("verticalTabs", tab_layout))
            .child(self.render_icon_settings(cx))
            .child(layout)
            .child(self.setting_anchor("sidebar-layout", self.render_sidebar_settings(window, cx)))
            .child(self.setting_anchor("fontFamily", typography))
            .when(has_materials, |view| {
                view.child(self.render_material_settings(window, cx))
            })
            .child(self.render_appearance_extras(window, cx))
            .into_any_element()
    }

    pub(super) fn appearance_section(
        &self,
        symbol: &str,
        zh: &'static str,
        en: &'static str,
    ) -> Div {
        Self::settings_surface()
            .p_4()
            .rounded(px(22.))
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .pb_1()
                    .child(icon(symbol).size(px(20.)).color(color(ColorRole::PRIMARY)))
                    .child(
                        div()
                            .text_size(crate::theme::text_size(17.))
                            .font_weight(crate::theme::font_weight(FontWeight::SEMIBOLD))
                            .child(self.t(zh, en)),
                    ),
            )
    }

    fn render_appearance_mode(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        div()
            .w_full()
            .min_w_0()
            .p_3()
            .rounded(px(14.))
            .bg(color(ColorRole::SURFACE_CONTAINER_LOWEST))
            .flex()
            .flex_col()
            .gap_3()
            .child(self.render_theme_preview())
            .child(
                div().flex().flex_wrap().gap_2().children(
                    [("auto", "跟随系统"), ("light", "浅色"), ("dark", "深色"), ("schedule", "自定义时间")]
                        .into_iter()
                        .enumerate()
                        .map(|(i, (value, label))| {
                            let selected = self.settings.string("mode") == value;
                            MaterialButton::new(("appearance-mode", i))
                                .variant(if selected { ButtonVariant::Tonal } else { ButtonVariant::Text })
                                .tone(ButtonTone::Neutral)
                                .shape(ButtonShape::Square)
                                .toggle(true)
                                .selected(selected)
                                .flex_1()
                                .min_w_0()
                                .h(px(40.))
                                .px_3()
                                .icon(icon(match value {
                                    "light" => "light_mode",
                                    "dark" => "dark_mode",
                                    "schedule" => "schedule",
                                    _ => "brightness_auto",
                                }))
                                .child(tr(label))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_setting("mode", value.into(), cx)
                                }))
                                .map(|button| crate::ui_test::probe(("appearance-mode", i), button))
                        }),
                ),
            )
            .when(self.settings.string("mode") == "schedule", |view| {
                view.child(
                    div().flex().flex_col().gap_2()
                        .child(div().flex().flex_wrap().gap_3()
                            .child(self.setting_time_action("themeLightTime", "浅色开始时间", cx))
                            .child(self.setting_time_action("themeDarkTime", "深色开始时间", cx)))
                        .child(div().text_size(theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(self.t("按电脑本地时间切换，支持跨午夜；休眠唤醒后自动校正。", "Uses local time, including overnight schedules. Corrects on wake.")))
                )
            })
            .child(self.render_theme_bindings(cx))
    }

    fn render_palette_library(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.settings.bool("showMorePalettes") {
            return div().into_any_element();
        }
        let has_palettes = aether_core::theme_plugins::ThemeRegistry::from_settings(&self.settings)
            .packages
            .iter()
            .any(|package| package.enabled && theme::supports_theme_plugin(&package.package.id));
        let installed = aether_core::theme_plugins::ThemeRegistry::from_settings(&self.settings);
        let update =
            self.plugin_workbench
                .available_themes
                .iter()
                .find(|package| {
                    theme::supports_theme_plugin(&package.id)
                        && installed.packages.iter().any(|p| {
                            p.package.id == package.id && p.package.version != package.version
                        })
                })
                .cloned();
        let state = self
            .settings_search
            .palette_library
            .get_or_insert_with(|| cx.new(|_| false))
            .clone();
        if self
            .settings_search
            .reveal
            .is_some_and(|(reveal, _)| reveal == super::search_catalog::Reveal::Palettes)
        {
            state.update(cx, |open, _| *open = true);
            self.settings_search.reveal = None;
        }
        let open = *state.read(cx);
        let mut library = div().min_w_0().flex().flex_col().gap_3().child(
            MaterialButton::new("settings-palette-library-toggle")
                .variant(ButtonVariant::Text)
                .w_full()
                .h_auto()
                .min_h(px(60.))
                .px_4()
                .py_3()
                .rounded(px(20.))
                .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                .text_color(color(ColorRole::ON_SURFACE))
                .justify_start()
                .gap_3()
                .icon(
                    icon("collections_bookmark")
                        .size(px(20.))
                        .color(color(ColorRole::ON_SURFACE_VARIANT)),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_size(crate::theme::text_size(14.))
                                .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                                .child(self.t("更多配色", "More palettes")),
                        )
                        .child(
                            div()
                                .text_size(crate::theme::text_size(12.))
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(if has_palettes {
                                    self.t("来自已安装的主题插件", "From installed theme plugins")
                                } else {
                                    self.t(
                                        "开启相关主题插件可展示内容",
                                        "Enable a theme plugin to show palettes",
                                    )
                                }),
                        ),
                )
                .child(icon(if open { "expand_less" } else { "expand_more" }).size(px(20.)))
                .on_click(cx.listener(move |_, _, _, cx| {
                    state.update(cx, |open, cx| {
                        *open = !*open;
                        cx.notify();
                    });
                    cx.notify();
                }))
                .map(|button| crate::ui_test::probe("settings-palette-library-toggle", button))
                .map(|button| self.setting_anchor("theme-library", button)),
        );
        if open && let Some(package) = update {
            library = library.child(
                MaterialButton::new("theme-update-bundled")
                    .variant(ButtonVariant::Outlined)
                    .tone(ButtonTone::Neutral)
                    .justify_start()
                    .icon(icon("update"))
                    .child(self.t(
                        "更新雅色配色，修复旧版颜色映射",
                        "Update Elegance to fix legacy color mappings",
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_theme_plugins(
                            |registry| registry.install(package.clone(), true),
                            cx,
                        );
                    }))
                    .map(|button| crate::ui_test::probe("theme-update-bundled", button)),
            );
        }
        if open && has_palettes {
            library = library.child(gpui_kit_material::motion::disclosure(
                "settings-palette-library-enter",
                true,
                div().px_1().child(self.render_palette_settings(window, cx)),
            ));
        }
        if !has_palettes {
            return crate::ui_test::probe("settings-palette-library-empty", library);
        }
        library.into_any_element()
    }

    fn render_material_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.appearance_section("blur_on", "表面材质", "Surface material")
            .child(self.render_glass_controls(window, cx))
            .map(|view| crate::ui_test::probe("settings-card-material", view))
    }

    fn render_file_layout_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let layout = self
            .appearance_section("grid_view", "文件视图与布局", "File views & layout")
            .child(self.render_file_zoom_settings(window, cx));
        crate::ui_test::probe("settings-card-layout", layout)
    }

    fn render_typography_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let fonts_open = self
            .settings_search
            .fonts_open
            .get_or_insert_with(|| cx.new(|_| false))
            .clone();
        let font_scroll = self.font_scroll.clone();
        let open = *fonts_open.read(cx);
        let toggle_fonts = fonts_open.clone();
        let family = self.settings.string("fontFamily");
        let system_font = matches!(family, "" | "system");
        let current_font = if system_font {
            self.t("系统字体", "System font")
        } else {
            family.to_owned()
        };
        let mut typography = self
            .appearance_section("text_fields", "文字与语言", "Text & language")
            .child(
                Self::settings_control()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .min_w(px(160.))
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(crate::theme::text_size(15.))
                                    .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                                    .child(self.t("界面字体", "Interface font")),
                            )
                            .child(
                                div()
                                    .id("settings-font-current")
                                    .role(accesskit::Role::Label)
                                    .aria_label(current_font.clone())
                                    .text_size(crate::theme::text_size(13.))
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .truncate()
                                    .child(current_font)
                                    .map(|value| {
                                        crate::ui_test::probe("settings-font-current", value)
                                    }),
                            ),
                    )
                    .child(
                        MaterialButton::new("load-fonts")
                            .variant(ButtonVariant::Tonal)
                            .icon(icon("font_download"))
                            .child(if open {
                                self.t("收起字体", "Close font list")
                            } else {
                                self.t("选择字体", "Choose font")
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this.fonts.is_empty() {
                                    match aether_platform::workspace::fonts() {
                                        Ok(fonts) => this.fonts = fonts,
                                        Err(error) => {
                                            this.error = Some(crate::i18n::display_error(error));
                                            cx.notify();
                                            return;
                                        }
                                    }
                                }
                                toggle_fonts.update(cx, |open, cx| {
                                    *open = !*open;
                                    cx.notify();
                                });
                                if *toggle_fonts.read(cx) {
                                    this.form["font-search"].update(cx, |input, cx| {
                                        input.set_value("", window, cx);
                                        input.focus(window, cx);
                                    });
                                }
                                cx.notify();
                            }))
                            .map(|button| crate::ui_test::probe("settings-font-choose", button)),
                    )
                    .child(
                        MaterialButton::new("reset-font")
                            .variant(ButtonVariant::Text)
                            .disabled(system_font)
                            .child(self.t("使用系统字体", "Use system font"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_setting("fontFamily", "system".into(), cx);
                            }))
                            .map(|button| crate::ui_test::probe("settings-font-reset", button)),
                    ),
            );
        if open && !self.fonts.is_empty() {
            let query = self.form["font-search"]
                .read(cx)
                .value()
                .trim()
                .to_lowercase();
            let matching = self
                .fonts
                .iter()
                .enumerate()
                .filter(|(_, font)| font.to_lowercase().contains(&query))
                .collect::<Vec<_>>();
            typography = typography.child(
                Self::settings_control().max_w(px(680.)).child(
                    TextField::new("font-search-field", &self.form["font-search"])
                        .hero(self.t("搜索字体名称", "Search font names"))
                        .density(TextFieldDensity::Compact)
                        .w_full()
                        .map(|v| crate::ui_test::probe("settings-font-search", v)),
                ),
            );
            if matching.is_empty() {
                typography = typography.child(
                    Self::settings_control().child(
                        div()
                            .py_3()
                            .child(self.t("没有匹配的字体", "No matching fonts"))
                            .map(|v| crate::ui_test::probe("settings-font-empty", v)),
                    ),
                );
            }
            #[cfg(all(feature = "visual-test", target_os = "macos"))]
            crate::ui_test::FONT_SCROLLS.with(|all| {
                all.borrow_mut()
                    .insert(window.window_handle().window_id(), font_scroll.clone());
            });
            let options = div()
                .id("font-options")
                .w_full()
                .h(px(240.))
                .overflow_y_scroll()
                .map(|view| gpui_kit_material::components::contain_scroll(view, &font_scroll))
                .pr(px(scrollbars::GUTTER))
                .grid()
                .grid_cols(3)
                .gap_1()
                .children(matching.into_iter().map(|(i, font)| {
                    let value = font.clone();
                    let fonts_open = fonts_open.clone();
                    let selected = self.settings.string("fontFamily") == font;
                    MaterialButton::new(("font", i))
                        .variant(ButtonVariant::Tonal)
                        .tone(ButtonTone::Neutral)
                        .shape(ButtonShape::Square)
                        .toggle(true)
                        .selected(selected)
                        .flex_shrink_0()
                        .w_full()
                        // 行高覆盖 Material 的最小点击区域，避免相邻字体行命中重叠。
                        .h(crate::theme::text_size(48.))
                        .px_2()
                        .font_family(font.clone())
                        .justify_start()
                        .accessibility_label(value.clone())
                        .child(div().flex_1().min_w_0().truncate().child(value.clone()))
                        .when(selected, |button| button.child(icon("check").size(px(18.))))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.set_setting("fontFamily", value.clone().into(), cx);
                            fonts_open.update(cx, |open, cx| {
                                *open = false;
                                cx.notify();
                            });
                            this.focus.focus(window, cx);
                        }))
                        .map(|button| crate::ui_test::probe(("settings-font-option", i), button))
                }));
            typography = typography.child(
                Self::settings_control()
                    .relative()
                    .child(options)
                    .child(scrollbars::on_hover(
                        gpui_kit::base::Scrollbar::vertical(&font_scroll)
                            .id("settings-fonts-scrollbar"),
                        "settings-fonts-scroll-area",
                    )),
            );
        }
        typography = typography
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .grid()
                    .grid_cols(2)
                    .gap_2()
                    .child(self.setting_slider("fontSize", "字体大小", window, cx))
                    .child(self.setting_slider("fontWeight", "字体粗细", window, cx)),
            )
            .child(
                Self::settings_control().child(
                    div()
                        .id("settings-font-preview")
                        .text_size(px(self.settings.number("fontSize") as f32))
                        .font_weight(FontWeight(self.settings.number("fontWeight") as f32))
                        .child(self.t(
                            "文件与文件夹 · 清晰阅读 Aa 0123",
                            "Files and folders · Read comfortably Aa 0123",
                        ))
                        .map(|sample| crate::ui_test::probe("settings-font-preview", sample)),
                ),
            )
            .child(self.section_title("界面语言", "Interface language"))
            .child(
                Self::settings_control()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(
                        [
                            (Language::Chinese, "zh", "简体中文"),
                            (Language::English, "en", "English"),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(i, (_, value, label))| {
                            let selected = !self.settings.bool("followSystemLanguage")
                                && self.settings.string("language") == value;
                            MaterialButton::new(("language", i))
                                .variant(if selected {
                                    ButtonVariant::Tonal
                                } else {
                                    ButtonVariant::Text
                                })
                                .when(selected, |button| {
                                    button
                                        .bg(color(ColorRole::PRIMARY_CONTAINER))
                                        .text_color(color(ColorRole::ON_PRIMARY_CONTAINER))
                                })
                                .child(tr(label))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_setting("followSystemLanguage", false.into(), cx);
                                    this.set_setting("language", value.into(), cx)
                                }))
                        }),
                    )
                    .map(|row| self.setting_anchor("language", row)),
            )
            .child(self.render_language_settings(cx));
        crate::ui_test::probe("settings-card-typography", typography)
    }

    pub(super) fn render_file_interaction_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        self.settings_section("touch_app", "拖放", "Drag and drop")
            .child(self.section_title("跨窗口拖放", "Drag between windows"))
            .child(
                Self::settings_control()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(
                        [
                            ("copy", "复制", "Copy"),
                            ("move", "移动", "Move"),
                            ("ask", "每次询问", "Ask each time"),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(i, (value, zh, en))| {
                            let selected = self.settings.string("crossWindowDropDefault") == value;
                            MaterialButton::new(("cross-window-drop", i))
                                .variant(if selected {
                                    ButtonVariant::Tonal
                                } else {
                                    ButtonVariant::Text
                                })
                                .when(selected, |button| {
                                    button
                                        .bg(color(ColorRole::PRIMARY_CONTAINER))
                                        .text_color(color(ColorRole::ON_PRIMARY_CONTAINER))
                                })
                                .child(self.t(zh, en))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_setting("crossWindowDropDefault", value.into(), cx)
                                }))
                        }),
                    ),
            )
            .map(|card| crate::ui_test::probe("settings-card-interaction", card))
            .map(|card| self.setting_anchor("file-interaction", card))
    }
}

#[cfg(test)]
mod tests {
    use super::base_seed_selected;
    use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};

    #[test]
    fn contrast_theme_does_not_select_a_different_single_color_base_palette() {
        let package = ThemePackage::parse(include_bytes!(
            "../../../../../plugins/themes/chinese-elegance.json"
        ))
        .unwrap();
        let mut registry = ThemeRegistry::default();
        registry.install(package.clone(), true).unwrap();
        registry.set_enabled(&package.id, true).unwrap();
        registry.select(&package.id, "star-sage").unwrap();
        let mut settings = aether_core::Settings::default();
        settings
            .set("themePlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();
        assert!(!base_seed_selected(&settings, 0x789262));
        settings.set("accentColor", "#789262".into()).unwrap();
        assert!(base_seed_selected(&settings, 0x789262));
        assert!(ThemeRegistry::from_settings(&settings).active.is_none());
    }
}
