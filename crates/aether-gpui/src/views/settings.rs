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
mod appearance_presets;
mod catalogs;
mod colors;
mod context_menu;
pub(crate) mod diagnostics;
mod files;

const MULTI_WINDOW_HELP: &str = if cfg!(windows) {
    "默认开启。按 Ctrl+N 新建独立窗口，关闭后新建标签。顶栏 ＋ 单击新建标签，双击新建窗口。"
} else {
    "新安装默认开启。按 ⌘／Ctrl+N 时新建独立窗口；关闭后新建标签。顶栏 ＋ 单击仍新建标签，双击仍新建窗口；Dock 图标右键也可新建窗口。"
};
const SPACE_OPEN_HELP: &str =
    "按空格会用默认应用逐个打开所选文件。只想查看内容时，请使用详情面板。";
#[cfg(target_os = "macos")]
mod finder_services;
mod glass;
mod guide;
mod icons;
mod list_columns;
mod maintenance;
mod motion;
mod navigation;
mod numeric;
mod palettes;
mod presentation;
mod reorder;
mod scripts;
pub(crate) mod search;
pub(super) mod search_catalog;
#[cfg(all(feature = "visual-test", target_os = "macos"))]
pub(crate) use search_catalog::rendered_search_targets;
mod shortcuts;
mod sidebar;
mod sidebar_editor;
mod text_edit;
pub(crate) use text_edit::PreferenceEdit;
mod theme_bindings;
mod theme_preview;
mod theme_time;
mod toolbar;
mod zoom;

pub(super) const SECTIONS: [(&str, &str, &str); 10] = [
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

fn section_available(index: usize) -> bool {
    index != 9 || cfg!(target_os = "macos")
}

impl Explorer {
    pub fn render_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.settings_search.quick_access.get_or_insert_with(|| {
            self.services
                .settings_visits
                .frequent((0..SECTIONS.len()).filter(|&index| section_available(index)))
        });
        let navigation_scroll = self.settings_search.navigation_scroll.clone();
        let content_scroll = if self.settings_search.active() {
            self.settings_search.results_scroll.clone()
        } else {
            self.settings_search.content_scroll[self.settings_section].clone()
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
        let expanded = self
            .settings_search
            .expanded_sections
            .get_or_insert_with(|| cx.new(|_| std::collections::BTreeSet::<usize>::new()))
            .clone();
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
                        if cfg!(windows) {
                            "空格打开文件"
                        } else {
                            "快速查看"
                        },
                        if cfg!(windows) {
                            SPACE_OPEN_HELP
                        } else {
                            "空格打开系统预览"
                        },
                        cx,
                    ))
                    .child(self.setting_switch(
                        "enableMultiWindow",
                        "多窗口",
                        MULTI_WINDOW_HELP,
                        cx,
                    ));
                let scripts = MaterialButton::new("open-terminal-settings")
                    .variant(ButtonVariant::Text)
                    .icon(icon("terminal"))
                    .child(self.t("管理终端启动脚本", "Manage terminal startup scripts"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        if let Some(hit) = search_catalog::search(
                            "terminalApp",
                            &this.settings,
                            &this.assets.materials,
                        )
                        .into_iter()
                        .find(|hit| hit.key == "terminalApp")
                        {
                            this.jump_to_setting(hit, window, cx);
                        }
                    }));
                body = body
                    .child(crate::ui_test::probe("settings-card-features", features))
                    .child(self.setting_anchor("toolbarLayout", self.render_toolbar_settings(cx)))
                    .child(self.render_shortcut_settings(window, cx))
                    .child(crate::ui_test::probe("open-terminal-settings", scripts));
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
                    self.render_diagnostics(cx),
                ));
            }
            7 => {
                body = body.child(self.render_operation_guide(window, cx));
            }
            8 => {
                body = body.child(Self::settings_surface().child(self.render_plugins(window, cx)));
            }
            #[cfg(target_os = "macos")]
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
                                "{} {} · {}{}",
                                tr("版本"),
                                env!("CARGO_PKG_VERSION"),
                                std::env::consts::ARCH,
                                option_env!("AETHER_BUILD_NUMBER").map(|n| format!(" · Build {n}")).unwrap_or_default()
                            ))
                            .child(
                                div()
                                    .text_size(crate::theme::text_size(15.))
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(tr("一个自然、轻快的文件工作台。")),
                            ),
                    )
                    .child(self.section_title("更新与反馈", "Updates and feedback"))
                    .child(div().flex().flex_wrap().gap_2().child(
                        MaterialButton::new("check-updates")
                            .variant(ButtonVariant::Tonal)
                            .icon(icon("system_update"))
                            .accessibility_label(tr("检查更新"))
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
                    ).child(
                        MaterialButton::new("report-issue")
                            .variant(ButtonVariant::Outlined)
                            .icon(icon("open_in_new"))
                            .accessibility_label(self.t("在 GitHub 反馈问题", "Report an issue on GitHub"))
                            .child(self.t("反馈问题", "Report an issue"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Err(error) = aether_platform::workspace::open_url("https://github.com/HaoRangQi/aether-explorer-gpui/issues") {
                                    this.error = Some(crate::i18n::display_error(error));
                                    cx.notify();
                                }
                            }))
                            .map(|button| crate::ui_test::probe("report-issue", button)),
                    ))
                    .child(
                        div()
                            .text_size(crate::theme::text_size(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child("Rust · GPUI · Material Design 3\nMITNC-1.1"),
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
                "改变工作台的样子、字体和布局。",
                "Change the look, type and layout of your workspace.",
            ),
            (
                "决定打开哪里、怎么浏览，以及文件如何显示。",
                "Choose where to start, how to browse and how files appear.",
            ),
            (
                "整理工具栏、快捷键和自动执行的脚本。",
                "Organize the toolbar, shortcuts and startup scripts.",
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
            .py_1()
            .flex()
            .flex_col()
            .gap(px(2.));
        for index in [0, 1, 2, 3, 8, 4, 5, 9, 6, 7]
            .into_iter()
            .filter(|index| section_available(*index))
        {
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
                        .pt_2()
                        .text_size(crate::theme::text_size(12.))
                        .font_weight(crate::theme::font_weight(FontWeight::SEMIBOLD))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .child(self.t(zh, en)),
                );
            }
            navigation =
                navigation.children(self.settings_category_navigation(index, &expanded, cx));
        }
        // 滚动内容末尾也保留阴影空间，避免最后一项贴住裁切边界。
        navigation = navigation.child(div().h(px(8.)).flex_shrink_0());
        let heading = crate::ui_test::probe(
            "settings-heading",
            div()
                .min_w_0()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .size(px(44.))
                        .flex_shrink_0()
                        .rounded(px(15.))
                        .bg(color(ColorRole::SECONDARY_CONTAINER))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            icon(sections[active].0)
                                .size(px(23.))
                                .color(color(ColorRole::ON_SECONDARY_CONTAINER)),
                        ),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_1()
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
                        ),
                ),
        );
        let status_label = if self.settings_saving {
            self.t("正在保存…", "Saving…")
        } else if self.settings_dirty {
            self.t("有未保存更改", "Unsaved changes")
        } else {
            self.t("已保存", "Saved")
        };
        let status_color = if self.settings_dirty || self.settings_saving {
            ColorRole::TERTIARY_CONTAINER
        } else {
            ColorRole::SURFACE_CONTAINER_HIGH
        };
        let header = div()
            .id("settings-content-header")
            .w_full()
            .min_w_0()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_3()
            .child(heading)
            .child(
                div()
                    .flex_shrink_0()
                    .px_3()
                    .py_1()
                    .rounded_full()
                    .bg(color(status_color))
                    .text_size(crate::theme::text_size(12.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(status_label),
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
                .when(!self.settings_search.active(), |view| view.child(header))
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
                    .p_2()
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
                            .pt_2()
                            .text_size(crate::theme::text_size(22.))
                            .font_weight(crate::theme::font_weight(FontWeight::SEMIBOLD))
                            .child(self.t("设置", "Settings")),
                    )
                    .child(self.render_settings_search(window, cx))
                    .child(
                        div()
                            .px_3()
                            .pb_2()
                            .text_size(crate::theme::text_size(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(self.t(
                                "搜“壁纸”改设置，搜“恢复误删”看指南。",
                                "Find “wallpaper” in settings or “restore deleted” in the guide.",
                            )),
                    )
                    .children(self.render_settings_quick_access(cx))
                    .child(
                        div()
                            .px_3()
                            .pt_2()
                            .pb_1()
                            .border_t_1()
                            .border_color(color(ColorRole::OUTLINE_VARIANT).opacity(0.35))
                            .text_size(crate::theme::text_size(12.))
                            .font_weight(crate::theme::font_weight(FontWeight::SEMIBOLD))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(self.t("所有设置", "All settings")),
                    )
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

#[cfg(test)]
mod tests {
    use super::{SECTIONS, search_catalog, section_available};

    #[test]
    fn finder_services_navigation_matches_the_platform_renderer() {
        for index in 0..SECTIONS.len() {
            assert_eq!(
                section_available(index),
                index != 9 || cfg!(target_os = "macos")
            );
        }
        let settings = aether_core::Settings::default();
        assert_eq!(
            search_catalog::section_items(9, &settings, &Default::default()).is_empty(),
            !cfg!(target_os = "macos")
        );
        assert_eq!(
            search_catalog::search("finderServices", &settings, &Default::default())
                .iter()
                .any(|hit| hit.group.section == 9),
            cfg!(target_os = "macos")
        );
    }
}
