use crate::{
    app::{Dialog, Explorer},
    i18n::{Language, tr},
    theme,
    views::{icon, scrollbars},
};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use serde_json::Value;
mod appearance;
mod catalogs;
mod colors;
mod context_menu;
pub(crate) mod diagnostics;
mod files;
#[cfg(target_os = "macos")]
mod finder_services;
mod glass;
mod guide;
mod icons;
mod list_columns;
mod maintenance;
mod motion;
mod numeric;
mod palettes;
mod presentation;
mod scripts;
pub(crate) mod search;
mod search_catalog;
#[cfg(all(feature = "visual-test", target_os = "macos"))]
pub(crate) use search_catalog::rendered_search_targets;
mod shortcuts;
mod sidebar;
mod sidebar_editor;
mod text_edit;
pub(crate) use text_edit::PreferenceEdit;
mod theme_preview;
mod toolbar;
mod zoom;

const SECTIONS: [(&str, &str, &str); 10] = [
    ("palette", "外观", "Appearance"),
    ("folder", "文件行为", "Files"),
    ("keyboard", "功能与快捷键", "Features"),
    ("extension", "扩展动作", "Extensions"),
    ("auto_awesome", "AI 提供商", "AI providers"),
    ("shield", "权限与诊断", "Privacy & diagnostics"),
    ("info", "关于与更新", "About"),
    ("menu_book", "操作指南", "Operation guide"),
    ("extension", "插件", "Plugins"),
    ("settings", "访达服务", "Finder services"),
];
impl Explorer {
    pub fn render_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let navigation_scroll = window
            .use_keyed_state("settings-categories-scroll", cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let content_scroll = if self.settings_search.active() {
            self.settings_search.results_scroll.clone()
        } else {
            window
                .use_keyed_state(
                    ("settings-content-scroll", self.settings_section),
                    cx,
                    |_, _| ScrollHandle::new(),
                )
                .read(cx)
                .clone()
        };
        self.settings_search.scroll = content_scroll.clone();
        #[cfg(all(feature = "visual-test", target_os = "macos"))]
        crate::ui_test::SETTINGS_SCROLLS.with(|all| {
            all.borrow_mut().insert(
                (window.window_handle().window_id(), self.settings_section),
                content_scroll.clone(),
            );
        });
        let sections = SECTIONS;
        let mut body = div().w_full().min_w_0().flex().flex_col().gap_4();
        match self.settings_section {
            0 => {
                body = body.child(self.render_appearance_settings(window, cx));
            }
            1 => {
                body = body.child(self.render_file_settings(window, cx));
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
                    ));
                let scripts = self
                    .settings_group("terminal", "终端启动脚本", "Terminal startup scripts")
                    .child(self.setting_switch(
                        "terminalCommandsEnabled",
                        "启用终端自定义命令",
                        "打开终端后自动执行已启用的命令，完成后可继续输入。",
                        cx,
                    ))
                    .child(self.render_script_settings(window, cx));
                body = body
                    .child(crate::ui_test::probe("settings-card-features", features))
                    .child(self.setting_anchor("toolbarLayout", self.render_toolbar_settings(cx)))
                    .child(self.render_shortcut_settings(window, cx))
                    .child(self.setting_anchor(
                        "terminalScripts",
                        crate::ui_test::probe("settings-card-scripts", scripts),
                    ));
            }
            3 => {
                body = body.child(crate::ui_test::probe(
                    "settings-card-extensions",
                    Self::settings_surface().child(self.render_extensions(cx)),
                ));
            }
            4 => {
                body = body
                    .child(crate::ui_test::probe(
                        "settings-card-providers",
                        Self::settings_surface().child(self.render_provider_settings(cx)),
                    ))
                    .child(
                        self.settings_group("history", "AI 文件操作历史", "AI file operation history")
                            .child(Self::settings_connected_rows().child(self.setting_slider(
                                "aiOpsHistoryRetentionDays",
                                "历史保留天数",
                                window,
                                cx,
                            ))),
                    )
                    .child(MaterialButton::new("settings-ai-history").variant(ButtonVariant::Tonal).icon(icon("history")).child(self.t("设置记录与回退", "Settings history and undo")).on_click(cx.listener(|this,_,window,cx| this.open_settings_history(window,cx))))
                    .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t("设置变更和备份保存在此 profile 中，不受文件历史保留天数影响。", "Settings changes and backups stay in this profile, independently of file history retention."))
                    );
            }
            5 => {
                body = body.child(crate::ui_test::probe(
                    "settings-card-diagnostics",
                    Self::settings_surface().child(self.render_diagnostics(cx)),
                ));
            }
            7 => {
                body = body.child(self.render_operation_guide(window, cx));
            }
            8 => {
                body = body.child(Self::settings_surface().child(self.render_plugins(window, cx)));
            }
            9 => {
                body = body
                    .child(Self::settings_surface().child(self.render_finder_service_settings(cx)));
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
                                    .text_size(crate::theme::text_size(34.))
                                    .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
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
                                    .text_size(crate::theme::text_size(15.))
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
                                match aether_platform::updater::check_for_updates() {
                                    Ok(true) => this.show_notice(tr("正在检查软件更新…"), cx),
                                    Ok(false) => this.show_notice(tr("此构建尚未配置更新渠道"), cx),
                                    Err(error) => {
                                        this.error = Some(crate::i18n::display_error(error))
                                    }
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_size(crate::theme::text_size(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child("Rust · GPUI · Material Design 3\nMIT License"),
                    );
            }
        }
        if self.settings_section == 6 {
            body = Self::settings_surface().child(body);
        }
        if let Some(key) = match self.settings_section {
            3 => Some("extensions"),
            4 => Some("aiProviders"),
            5 => Some("diagnostics"),
            6 => Some("about"),
            7 => Some("guide"),
            8 => Some("plugins"),
            9 => Some("finderServices"),
            _ => None,
        } {
            body = div().w_full().child(self.setting_anchor(key, body));
        }
        if self.settings_search.active() {
            body = div()
                .w_full()
                .child(self.render_settings_search_results(cx));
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
            (
                "从日常浏览到批量整理，按主题查看操作方法与当前快捷键。",
                "Browse everyday actions, workflows and your current shortcuts by topic.",
            ),
            (
                "安装功能与布局积木，保存自己的工作台组合。",
                "Install code and layout plugins, and save your workbench composition.",
            ),
            (
                "把“在 Aether 中显示”加入 Finder 的服务菜单。",
                "Add “Show in Aether” to Finder services.",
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
            .pl_2()
            .pr(px(scrollbars::GUTTER))
            .py_2()
            .flex()
            .flex_col()
            .gap_1();
        for index in [0, 1, 2, 3, 8, 4, 5, 9, 6, 7] {
            let (symbol, zh, en) = sections[index];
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
                        .text_size(crate::theme::text_size(12.))
                        .font_weight(crate::theme::font_weight(FontWeight::SEMIBOLD))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t(zh, en)),
                );
            }
            let selected = index == self.settings_section;
            let ink = if selected {
                color(ColorRole::ON_SECONDARY_CONTAINER)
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
                    .min_w_0()
                    .h(px(40.))
                    .flex_shrink_0()
                    .justify_start()
                    .px_3()
                    .gap_3()
                    .rounded(px(26.))
                    .text_size(crate::theme::text_size(14.))
                    .text_color(ink)
                    .child(crate::ui_test::probe(
                        ("settings-nav-mark", index),
                        crate::views::expressive::nav_mark(
                            ("settings-nav-mark-shape", index),
                            symbol,
                            selected,
                            ColorRole::PRIMARY,
                        ),
                    ))
                    .accessibility_label(self.t(zh, en))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(ink)
                            .font_weight(crate::theme::font_weight(if selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            }))
                            .child(self.t(zh, en)),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.settings_section = index;
                        this.clear_settings_search(window, cx);
                    }))
                    .map(|element| crate::ui_test::probe(("settings-section", index), element)),
            );
        }
        // 滚动内容末尾也保留阴影空间，避免最后一项贴住裁切边界。
        navigation = navigation.child(div().h(px(8.)).flex_shrink_0());
        let heading = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(crate::theme::text_size(32.))
                    .font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                    .child(self.t(title_zh, title_en)),
            )
            .child(
                div()
                    .text_size(crate::theme::text_size(14.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(description_zh, description_en)),
            );
        let content = motion::category_content(
            self.settings_section,
            div()
                .w_full()
                .min_w_0()
                .max_w(px(1280.))
                .flex()
                .flex_col()
                .gap_4()
                .when(!self.settings_search.active(), |view| {
                    view.child(crate::ui_test::probe("settings-heading", heading))
                })
                .child(body),
            window,
            cx,
        );
        div()
            .id("settings-page")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .bg(color(ColorRole::SURFACE_CONTAINER))
            .child(
                div()
                    .w(px(210.))
                    .flex_shrink_0()
                    .p_3()
                    .flex()
                    .flex_col()
                    .bg(color(ColorRole::SURFACE_CONTAINER))
                    .child(
                        MaterialButton::new("settings-back-to-files")
                            .variant(ButtonVariant::Tonal)
                            .w_full()
                            .h(px(40.))
                            .justify_start()
                            .icon(icon("arrow_back").size(px(20.)))
                            .child(self.t("返回文件", "Back to files"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                if this.tab().home {
                                    this.show_home(window, cx);
                                    return;
                                }
                                this.page = crate::state::Page::Files;
                                this.focus.focus(window, cx);
                                cx.notify();
                            }))
                            .map(|button| crate::ui_test::probe("settings-back-to-files", button)),
                    )
                    .child(
                        div()
                            .px_3()
                            .pt_4()
                            .pb_2()
                            .text_size(crate::theme::text_size(22.))
                            .font_weight(crate::theme::font_weight(FontWeight::SEMIBOLD))
                            .child(self.t("设置", "Settings")),
                    )
                    .child(self.render_settings_search(window, cx))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .child(crate::ui_test::probe("settings-navigation", navigation))
                            .child(scrollbars::on_hover(
                                gpui_kit::base::Scrollbar::vertical(&navigation_scroll)
                                    .id("settings-categories-scrollbar"),
                                "settings-categories-scroll-area",
                            )),
                    )
                    .child(
                        div()
                            .pt_2()
                            .child(self.render_reset_preferences("reset-preferences-global", cx)),
                    ),
            )
            .child(
                div()
                    .relative()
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
                            .p_4()
                            .pr_5()
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .child(content),
                            ),
                    )
                    .child(scrollbars::on_hover(
                        gpui_kit::base::Scrollbar::vertical(&content_scroll)
                            .id("settings-content-scrollbar"),
                        "settings-content-scroll-area",
                    )),
            )
            .map(|page| crate::ui_test::probe("settings-page", page))
    }
    fn export_settings(&mut self, cx: &mut Context<Self>) {
        self.native_dialog(
            aether_platform::dialogs::save_file(None, "Aether-settings.json"),
            cx,
            move |this, result, cx| match result {
                Ok(Some(path)) => {
                    let store = this.services.store.clone();
                    this.job(
                        move || {
                            let result = aether_core::import::write_export(
                                &store,
                                &path,
                                &aether_platform::NativeAtomicFs,
                                &aether_platform::NativeTrash,
                                &aether_core::OperationContext::default(),
                            )
                            .map_err(crate::i18n::UiError::from)?;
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
                                    .find_map(|e| e.error.clone().map(crate::i18n::UiError::from))
                                    .unwrap_or_else(|| "导出未完成，请重试。".into()))
                            }
                        },
                        |this, result, cx| match result {
                            Ok(()) => this.show_notice(tr("设置已导出，不包含凭据"), cx),
                            Err(e) => this.error = Some(e),
                        },
                        cx,
                    );
                }
                Ok(None) => {}
                Err(error) => {
                    this.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
            },
        )
    }
    fn import_settings(&mut self, cx: &mut Context<Self>) {
        self.native_dialog(
            aether_platform::dialogs::choose_files(true, &["json"]),
            cx,
            move |this, result, cx| match result {
                Ok(paths) => {
                    if paths.is_empty() {
                        return;
                    }
                    let store = this.services.store.clone();
                    this.job(
                        move || {
                            aether_core::import::inspect_import(&store, &paths)
                                .map_err(crate::i18n::UiError::from)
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
                    this.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
            },
        )
    }
}
