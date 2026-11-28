use crate::{
    app::{Dialog, Explorer},
    i18n::{Language, tr},
    theme,
    views::{
        icon,
        scrollbars::{self, SCROLL_AREA},
    },
};
use gpui_kit::{
    base::input::{InputEvent, InputState},
    prelude::*,
    *,
};
use gpui_kit_material::prelude::*;
use serde_json::Value;
mod appearance;
mod catalogs;
mod diagnostics;
mod maintenance;
impl Explorer {
    pub fn render_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let navigation_scroll = window
            .use_keyed_state("settings-categories-scroll", cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let content_scroll = window
            .use_keyed_state(
                ("settings-content-scroll", self.settings_section),
                cx,
                |_, _| ScrollHandle::new(),
            )
            .read(cx)
            .clone();
        let sections = [
            ("palette", "外观", "Appearance"),
            ("folder", "文件行为", "Files"),
            ("keyboard", "功能与快捷键", "Features"),
            ("extension", "扩展动作", "Extensions"),
            ("auto_awesome", "AI 提供商", "AI providers"),
            ("shield", "权限与诊断", "Privacy & diagnostics"),
            ("info", "关于与更新", "About"),
        ];
        let mut body = div().flex().flex_col().gap_5();
        match self.settings_section {
            0 => {
                body = body.child(self.render_appearance_settings(window, cx));
            }
            1 => {
                let mut browsing =
                    self.settings_group("folder", "浏览习惯", "Browsing preferences");
                for (key, label, description) in [
                    (
                        "alternatingFileRows",
                        "交替高亮文件",
                        "用轻微底色区分相邻文件行",
                    ),
                    (
                        "showHiddenFiles",
                        "显示隐藏文件",
                        "包括以 . 开头的文件和文件夹",
                    ),
                    (
                        "showPreviewPanel",
                        "显示预览面板",
                        "选中文件时查看元数据与内容",
                    ),
                    (
                        "enableSpacePreview",
                        "空格快速查看",
                        "使用 macOS Quick Look 预览文件",
                    ),
                    (
                        "showFolderSizeInList",
                        "估算文件夹大小",
                        "仅在需要时估算可见文件夹",
                    ),
                    (
                        "enableMultiWindow",
                        "多窗口模式",
                        "新建操作在独立窗口中打开",
                    ),
                ] {
                    browsing = browsing.child(self.setting_switch(key, label, description, cx));
                }
                let locations = self
                    .settings_group("home", "首页与终端", "Home & terminal")
                    .child(self.setting_input("defaultHomePath", "默认首页", window, cx))
                    .child(self.render_home_settings(cx))
                    .child(self.render_terminal_picker(cx))
                    .child(self.setting_input("terminalArgs", "终端参数", window, cx))
                    .child(self.setting_input(
                        "customTerminalCommand",
                        "自定义终端命令",
                        window,
                        cx,
                    ));
                let backup = self
                    .settings_group("backup", "设置备份", "Settings backup")
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(
                                MaterialButton::new("export-settings")
                                    .variant(ButtonVariant::Tonal)
                                    .icon(icon("download"))
                                    .child(tr("导出设置"))
                                    .disabled(self.settings_saving || self.settings_dirty)
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.export_settings(cx)),
                                    ),
                            )
                            .child(
                                MaterialButton::new("import-settings")
                                    .variant(ButtonVariant::Outlined)
                                    .icon(icon("upload"))
                                    .child(tr("导入设置"))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.import_settings(cx)),
                                    ),
                            ),
                    );
                body = body
                    .child(browsing)
                    .child(locations)
                    .child(backup.child(div().flex().child(self.render_reset_preferences(cx))));
            }
            2 => {
                let features = self
                    .settings_group("keyboard", "工作台功能", "Workspace features")
                    .child(self.setting_switch(
                        "enableSpacePreview",
                        "快速查看",
                        "空格打开系统预览",
                        cx,
                    ))
                    .child(self.setting_switch(
                        "enableMultiWindow",
                        "多窗口",
                        "同时管理不同文件夹",
                        cx,
                    ))
                    .child(
                        MaterialButton::new("shortcut-help")
                            .variant(ButtonVariant::Tonal)
                            .icon(icon("keyboard"))
                            .child(tr("查看全部快捷键"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.show_dialog(Dialog::Help, window, cx)
                            })),
                    );
                let scripts = self
                    .settings_group("terminal", "终端启动脚本", "Terminal startup scripts")
                    .child(self.setting_switch(
                        "terminalCommandsEnabled",
                        "启用终端自定义命令",
                        "打开终端时，先预览并确认将执行的命令。",
                        cx,
                    ))
                    .child(self.render_script_settings(window, cx));
                body = body.child(features).child(scripts);
            }
            3 => {
                body = body.child(Self::settings_surface().child(self.render_extensions(cx)));
            }
            4 => {
                body = body
                    .child(Self::settings_surface().child(self.render_provider_settings(cx)))
                    .child(
                        self.settings_group("history", "AI 操作历史", "AI operation history")
                            .child(self.setting_input(
                                "aiOpsHistoryRetentionDays",
                                "历史保留天数 1–90",
                                window,
                                cx,
                            )),
                    );
            }
            5 => {
                body = body.child(Self::settings_surface().child(self.render_diagnostics(cx)));
            }
            _ => {
                body = body
                    .child(
                        div()
                            .py_6()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(icon("orbit").size(px(64.)).color(color(ColorRole::PRIMARY)))
                            .child(
                                div()
                                    .text_size(px(34.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Aether Explorer"),
                            )
                            .child(format!(
                                "{} {} · {}",
                                tr("版本"),
                                env!("CARGO_PKG_VERSION"),
                                std::env::consts::ARCH
                            ))
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(tr("一个自然、轻快的文件工作台。")),
                            ),
                    )
                    .child(self.section_title("软件更新", "Software updates"))
                    .child(
                        MaterialButton::new("check-updates")
                            .variant(ButtonVariant::Tonal)
                            .icon(icon("system_update"))
                            .child(tr("检查更新"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                match aether_platform_macos::updater::check_for_updates() {
                                    Ok(true) => this.notice = Some(tr("正在检查软件更新…")),
                                    Ok(false) => this.notice = Some(tr("此构建尚未配置更新渠道")),
                                    Err(error) => this.error = Some(error.to_string()),
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child("Rust · GPUI · Material Design 3\nMIT License"),
                    );
            }
        }
        if self.settings_section > 5 {
            body = Self::settings_surface().child(body);
        }
        let descriptions = [
            (
                "为工作台选择配色、材质与舒适的阅读密度。",
                "Make the workspace yours with color, materials and comfortable typography.",
            ),
            (
                "管理浏览习惯、默认位置与终端。",
                "Choose how you browse, where you start and which terminal to use.",
            ),
            (
                "调整常用交互与终端启动脚本。",
                "Customize everyday interactions and terminal startup scripts.",
            ),
            (
                "为文件菜单添加并管理自定义动作。",
                "Manage custom actions in the file menu.",
            ),
            (
                "管理整理文件时使用的 AI 服务。",
                "Manage the AI services you use to organize files.",
            ),
            (
                "查看文件访问权限与应用诊断。",
                "Review file access and app diagnostics.",
            ),
            (
                "查看版本与软件更新。",
                "Version information and software updates.",
            ),
        ];
        let active = self.settings_section.min(sections.len() - 1);
        let (_, title_zh, title_en) = sections[active];
        let (description_zh, description_en) = descriptions[active];
        let mut navigation = div()
            .id("settings-categories")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&navigation_scroll)
            .pr_3()
            .flex()
            .flex_col()
            .gap_1();
        for (index, (symbol, zh, en)) in sections.into_iter().enumerate() {
            let group = match index {
                0 => Some(("个性化", "Personalization")),
                2 => Some(("工作台", "Workspace")),
                5 => Some(("系统", "System")),
                _ => None,
            };
            if let Some((zh, en)) = group {
                navigation = navigation.child(
                    div()
                        .px_3()
                        .pt_4()
                        .pb_2()
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t(zh, en)),
                );
            }
            let selected = index == self.settings_section;
            let ink = if selected {
                theme::tokens().selected_fg
            } else {
                color(ColorRole::ON_SURFACE_VARIANT)
            };
            navigation = navigation.child(
                MaterialButton::new(("settings-section", index))
                    .variant(if selected {
                        ButtonVariant::Tonal
                    } else {
                        ButtonVariant::Text
                    })
                    .w_full()
                    .h(px(48.))
                    .flex_shrink_0()
                    .justify_start()
                    .px_3()
                    .gap_3()
                    .rounded(px(12.))
                    .text_color(ink)
                    .icon(icon(symbol).color(ink))
                    .accessibility_label(self.t(zh, en))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(ink)
                            .font_weight(if selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .child(self.t(zh, en)),
                    )
                    .when(selected, |button| {
                        button.child(icon("chevron_right").size(px(16.)).color(ink))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings_section = index;
                        cx.notify();
                    }))
                    .map(|element| crate::ui_test::probe(("settings-section", index), element)),
            );
        }
        let heading = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(px(28.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.t(title_zh, title_en)),
            )
            .child(
                div()
                    .text_size(px(14.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(description_zh, description_en)),
            )
            .child(
                div()
                    .pt_1()
                    .text_size(px(12.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "更改即时生效 · 输入项按 Enter 保存",
                        "Changes apply immediately · Press Enter to save text fields",
                    )),
            );
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
            .child(
                div()
                    .w(px(232.))
                    .flex_shrink_0()
                    .p_4()
                    .flex()
                    .flex_col()
                    .bg(color(ColorRole::SURFACE_CONTAINER))
                    .border_r_1()
                    .border_color(color(ColorRole::OUTLINE_VARIANT))
                    .child(
                        div()
                            .px_3()
                            .pt_4()
                            .pb_5()
                            .text_size(px(22.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.t("设置", "Settings")),
                    )
                    .child(
                        div()
                            .relative()
                            .group(SCROLL_AREA)
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .child(navigation)
                            .child(scrollbars::on_hover(
                                gpui_kit::base::Scrollbar::vertical(&navigation_scroll)
                                    .id("settings-categories-scrollbar"),
                            )),
                    ),
            )
            .child(
                div()
                    .relative()
                    .group(SCROLL_AREA)
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .child(
                        div()
                            .id("settings-scroll")
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&content_scroll)
                            .p_6()
                            .child(
                                div().w_full().flex().flex_col().items_center().child(
                                    div()
                                        .w_full()
                                        .max_w(px(920.))
                                        .flex()
                                        .flex_col()
                                        .gap_6()
                                        .child(heading)
                                        .child(body),
                                ),
                            ),
                    )
                    .child(scrollbars::on_hover(
                        gpui_kit::base::Scrollbar::vertical(&content_scroll)
                            .id("settings-content-scrollbar"),
                    )),
            )
            .into_any_element()
    }
    fn settings_surface() -> Div {
        div()
            .w_full()
            .flex_shrink_0()
            .p_6()
            .rounded(px(16.))
            .bg(color(ColorRole::SURFACE_CONTAINER_LOWEST))
            .border_1()
            .border_color(color(ColorRole::OUTLINE_VARIANT))
            .flex()
            .flex_col()
            .gap_4()
    }
    pub(super) fn settings_group(&self, symbol: &str, zh: &'static str, en: &'static str) -> Div {
        Self::settings_surface().child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(icon(symbol).size(px(20.)).color(color(ColorRole::PRIMARY)))
                .child(
                    div()
                        .text_size(px(17.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(self.t(zh, en)),
                ),
        )
    }
    pub(crate) fn section_title(&self, zh: &'static str, en: &'static str) -> AnyElement {
        div()
            .pt_3()
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(self.t(zh, en))
            .into_any_element()
    }
    pub(crate) fn setting_switch(
        &self,
        key: &'static str,
        label: &'static str,
        description: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap_4()
            .py_3()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().font_weight(FontWeight::MEDIUM).child(tr(label)))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(tr(description)),
                    ),
            )
            .child(
                MaterialSwitch::new(key, tr(label))
                    .checked(self.settings.bool(key))
                    .on_change(cx.listener(move |this, on: &bool, _, cx| {
                        this.set_setting(key, (*on).into(), cx)
                    }))
                    .map(|element| crate::ui_test::probe(key, element)),
            )
            .into_any_element()
    }
    pub(crate) fn setting_input(
        &mut self,
        key: &'static str,
        label: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.setting_inputs.contains_key(key) {
            let value = self
                .settings
                .values
                .get(key)
                .map(|v| {
                    v.as_str().map(str::to_owned).unwrap_or_else(|| {
                        if v.is_null() {
                            String::new()
                        } else {
                            v.to_string()
                        }
                    })
                })
                .unwrap_or_default();
            let input = cx.new(|cx| {
                let mut state = InputState::new(window, cx);
                state.set_value(value, window, cx);
                state
            });
            let subscription = cx.subscribe_in(&input, window, move |this, input, event, _, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let text = input.read(cx).value().to_string();
                    let numeric = this.settings.values.get(key).is_some_and(Value::is_number);
                    let value = if numeric {
                        match text.parse::<f64>() {
                            Ok(n) => Value::from(n),
                            Err(_) => {
                                this.error = Some(tr("请输入有效数字"));
                                cx.notify();
                                return;
                            }
                        }
                    } else if key.starts_with("color") && text.is_empty() {
                        Value::Null
                    } else {
                        Value::String(text)
                    };
                    this.set_setting(key, value, cx);
                }
            });
            self.setting_subscriptions.insert(key.into(), subscription);
            self.setting_inputs.insert(key.into(), input);
        }
        TextField::new(key, &self.setting_inputs[key])
            .label(tr(label))
            .density(TextFieldDensity::Compact)
            .outlined()
            .w_full()
            .into_any_element()
    }
    fn export_settings(&mut self, cx: &mut Context<Self>) {
        match aether_platform_macos::dialogs::save_file(None, "Aether-settings.json") {
            Ok(Some(path)) => {
                let store = self.services.store.clone();
                self.job(
                    move || {
                        let result = aether_core::import::write_export(
                            &store,
                            &path,
                            &aether_platform_macos::MacAtomicFs,
                            &aether_platform_macos::MacTrash,
                            &aether_core::OperationContext::default(),
                        )
                        .map_err(|e| e.to_string())?;
                        if result
                            .effects
                            .iter()
                            .any(|effect| effect.outcome.succeeded())
                        {
                            Ok(())
                        } else {
                            Err(result
                                .effects
                                .iter()
                                .find_map(|e| e.error.as_ref().map(ToString::to_string))
                                .unwrap_or_else(|| "Export did not complete".into()))
                        }
                    },
                    |this, result, _| match result {
                        Ok(()) => this.notice = Some(tr("设置已导出，不包含凭据")),
                        Err(e) => this.error = Some(e),
                    },
                    cx,
                );
            }
            Ok(None) => {}
            Err(error) => {
                self.error = Some(error.to_string());
                cx.notify();
            }
        }
    }
    fn import_settings(&mut self, cx: &mut Context<Self>) {
        match aether_platform_macos::dialogs::choose_files(true, &["json"]) {
            Ok(paths) => {
                if paths.is_empty() {
                    return;
                }
                let store = self.services.store.clone();
                self.job(
                    move || {
                        aether_core::import::inspect_import(&store, &paths)
                            .map_err(|e| e.to_string())
                    },
                    |this, result, _| match result {
                        Ok(plan) => {
                            this.import_plan = Some(plan);
                            this.dialog = Some(Dialog::BackupImport);
                            this.dialog_error = None;
                            this.dialog_busy = false;
                        }
                        Err(error) => this.error = Some(error),
                    },
                    cx,
                );
            }
            Err(error) => {
                self.error = Some(error.to_string());
                cx.notify();
            }
        }
    }
}
