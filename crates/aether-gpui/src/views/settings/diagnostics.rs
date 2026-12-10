use super::*;
use aether_platform::permissions::{
    self, DirectoryAccessStatus, FileAccessCheck, FullDiskAccessStatus, PrivacySettingsTarget,
};
use std::path::PathBuf;

#[derive(Default)]
pub(crate) struct FileAccessState {
    pub(crate) checking: bool,
    pub(crate) last_check: Option<FileAccessCheck>,
    generation: u64,
    awaiting_return: bool,
    target: Option<PathBuf>,
}

impl Explorer {
    pub(crate) fn check_file_access(&mut self, path: Option<PathBuf>, cx: &mut Context<Self>) {
        let path = path.or_else(|| self.local_directory());
        self.file_access.target = path.clone();
        self.file_access.generation = self.file_access.generation.wrapping_add(1);
        let generation = self.file_access.generation;
        self.file_access.checking = true;
        let home = self.paths.home.clone();
        self.job(
            move || Ok(permissions::check_file_access(&home, path.as_deref())),
            move |this, result, cx| {
                if this.file_access.generation != generation {
                    return;
                }
                this.file_access.checking = false;
                match result {
                    Ok(check) => {
                        let retry = check.directory.as_ref().is_some_and(|directory| {
                            directory.status == DirectoryAccessStatus::Readable
                                && this.local_directory().as_ref() == Some(&directory.path)
                                && this.tab().pane().access_denied
                        });
                        this.file_access.last_check = Some(check);
                        if retry {
                            this.load_active(cx);
                        }
                    }
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
        cx.notify();
    }

    pub(crate) fn resume_file_access_check(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.file_access.awaiting_return) {
            self.check_file_access(self.file_access.target.clone(), cx);
        }
    }

    pub(crate) fn open_file_access_settings(
        &mut self,
        path: Option<PathBuf>,
        full_disk: bool,
        cx: &mut Context<Self>,
    ) {
        self.file_access.target = path.or_else(|| self.local_directory());
        self.file_access.awaiting_return = true;
        let target = if full_disk {
            PrivacySettingsTarget::FullDiskAccess
        } else {
            PrivacySettingsTarget::FilesAndFolders
        };
        self.job(
            move || permissions::open_privacy_settings(target).map_err(crate::i18n::UiError::from),
            |this, result, _| {
                if let Err(error) = result {
                    this.file_access.awaiting_return = false;
                    this.error = Some(error);
                }
            },
            cx,
        );
    }

    pub(crate) fn choose_file_access_directory(
        &mut self,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let initial = path.or_else(|| self.local_directory());
        self.native_dialog_in(
            aether_platform::dialogs::choose_directory(initial.as_deref()),
            window,
            cx,
            |this, result, window, cx| {
                match result {
                    Ok(Some(path)) => {
                        this.navigate(aether_core::Location::Local(path.clone()), window, cx);
                        this.check_file_access(Some(path), cx);
                    }
                    Ok(None) => {}
                    Err(error) => this.error = Some(crate::i18n::display_error(error)),
                }
                if this.page == crate::state::Page::Files && this.dialog.is_none() {
                    this.focus.focus(window, cx);
                }
            },
        );
    }

    pub(crate) fn render_file_access_help(
        &self,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let choose = path.clone();
        let settings = path.clone();
        let retry = path.clone();
        crate::ui_test::probe(
            "file-access-help",
            div()
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_3()
                .p_8()
                .child(icon("folder_off").size(px(40.)).color(color(ColorRole::ON_SURFACE_VARIANT)))
                .child(div().text_size(crate::theme::text_size(22.)).font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                    .child(self.t("需要访问这个文件夹", "Folder access is needed")))
                .child(div().max_w(px(460.)).truncate().text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(path.display().to_string()))
                .child(div().max_w(px(460.)).text_center().text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(if cfg!(windows) {
                        self.t("确认当前 Windows 帐户有权访问此文件夹。", "Check that the current Windows account can access this folder.")
                    } else {
                        self.t("先通过系统选择框选中此文件夹。若仍无法访问，可检查“文件与文件夹”权限。", "Choose this folder in the system picker first. If access is still blocked, review Files and Folders permissions.")
                    }))
                .child(div().flex().flex_wrap().justify_center().gap_2()
                    .child(MaterialButton::new("access-choose-directory")
                        .variant(ButtonVariant::Tonal).icon(icon("folder_open"))
                        .child(self.t("选择文件夹…", "Choose folder…"))
                        .map(|button| crate::ui_test::probe("access-choose-directory", button.on_click(cx.listener(move |this, _, window, cx| this.choose_file_access_directory(Some(choose.clone()), window, cx))))))
                    .when(!cfg!(windows), |buttons| buttons.child(MaterialButton::new("access-files-settings")
                        .variant(ButtonVariant::Outlined).icon(icon("settings"))
                        .child(self.t("文件与文件夹权限", "Files and Folders"))
                        .map(|button| crate::ui_test::probe("access-files-settings", button.on_click(cx.listener(move |this, _, window, cx| {
                            this.focus.focus(window, cx);
                            this.open_file_access_settings(Some(settings.clone()), false, cx);
                        }))))))
                .child(MaterialButton::new("access-retry").variant(ButtonVariant::Text).icon(icon("refresh"))
                    .child(self.t("重新检查", "Check again"))
                    .disabled(self.file_access.checking)
                    .map(|button| crate::ui_test::probe("access-retry", button.on_click(cx.listener(move |this, _, window, cx| {
                        // 重试会禁用或卸载帮助按钮，先交回持续存在的文件面板，保持键盘导航可用。
                        this.focus.focus(window, cx);
                        this.check_file_access(Some(retry.clone()), cx);
                        }))))))
                .when(!cfg!(windows), |panel| panel.child(MaterialButton::new("access-more-help").variant(ButtonVariant::Text)
                    .child(self.t("仍然受阻？查看完整磁盘访问", "Still blocked? Review Full Disk Access"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.page = crate::state::Page::Settings;
                        this.settings_section = 5;
                        this.workspace_focus.focus(window, cx);
                        this.check_file_access(Some(path.clone()), cx);
                    })))),
        ).into_any_element()
    }

    pub(super) fn render_diagnostics(&self, cx: &mut Context<Self>) -> AnyElement {
        let check = self.file_access.last_check.as_ref();
        let directory_status = check
            .and_then(|check| check.directory.as_ref())
            .map(|directory| {
                self.t(
                    match directory.status {
                        DirectoryAccessStatus::Readable => "可以浏览",
                        DirectoryAccessStatus::Denied => "访问受限",
                        DirectoryAccessStatus::Unavailable => "暂时无法打开",
                    },
                    match directory.status {
                        DirectoryAccessStatus::Readable => "Ready to browse",
                        DirectoryAccessStatus::Denied => "Access restricted",
                        DirectoryAccessStatus::Unavailable => "Currently unavailable",
                    },
                )
            })
            .unwrap_or_else(|| self.t("尚未检查", "Not checked"));
        let full_disk_status = check
            .map(|check| {
                self.t(
                    match check.full_disk.status {
                        FullDiskAccessStatus::Granted => "可访问受保护数据",
                        FullDiskAccessStatus::Denied => "尚不可访问受保护数据",
                        FullDiskAccessStatus::Unknown => "尚未确认",
                    },
                    match check.full_disk.status {
                        FullDiskAccessStatus::Granted => "Protected data is accessible",
                        FullDiskAccessStatus::Denied => "Protected data is not accessible",
                        FullDiskAccessStatus::Unknown => "Not confirmed",
                    },
                )
            })
            .unwrap_or_else(|| self.t("尚未检查", "Not checked"));
        let directory = check
            .and_then(|check| check.directory.as_ref())
            .map(|directory| directory.path.clone())
            .or_else(|| self.local_directory());
        let folder_access = self.settings_group("folder_open", "文件夹访问", "Folder access")
            .child(div().text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("只选择需要浏览的文件夹，系统选择框可以随时取消。", "Choose only the folder you need. You can cancel the system picker at any time.")))
            .when_some(directory.clone(), |group, path| group.child(div().text_size(px(13.)).truncate().child(path.display().to_string())))
            .child(crate::ui_test::probe("permission-directory-status", div().font_weight(FontWeight::MEDIUM).child(directory_status)))
            .child(div().flex().flex_wrap().gap_2()
                .child(MaterialButton::new("permission-choose-folder").variant(ButtonVariant::Tonal).icon(icon("folder_open"))
                    .child(self.t("选择文件夹…", "Choose folder…"))
                    .map(|button| crate::ui_test::probe("permission-choose-folder", button.on_click(cx.listener(|this, _, window, cx| this.choose_file_access_directory(None, window, cx))))))
                .child(MaterialButton::new("permission-files-settings").variant(ButtonVariant::Text).child(self.t("文件与文件夹设置", "Files and Folders settings"))
                    .map(|button| crate::ui_test::probe("permission-files-settings", button.on_click(cx.listener(|this, _, _, cx| this.open_file_access_settings(None, false, cx)))))));
        let full_disk = self.settings_group("shield", "完整磁盘访问（可选）", "Full Disk Access (optional)")
            .child(div().text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("仅在需要浏览邮件、备份等受保护数据且仍受阻时开启。普通文件夹可正常浏览时无需开启。", "Enable this only when protected data such as Mail or backups remains blocked. It is unnecessary for folders you can already browse.")))
            .child(crate::ui_test::probe("permission-full-disk-status", div().font_weight(FontWeight::MEDIUM).child(full_disk_status)))
            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("这里显示当前进程的读取能力；系统设置中的开关由 macOS 管理。返回 Aether 后会自动复查。", "This shows what the current process can read. macOS manages the permission switch; Aether checks again when you return.")))
            .child(MaterialButton::new("open-privacy").variant(ButtonVariant::Outlined).child(self.t("打开完整磁盘访问设置", "Open Full Disk Access settings"))
                .map(|button| crate::ui_test::probe("open-privacy", button.on_click(cx.listener(|this, _, _, cx| this.open_file_access_settings(None, true, cx))))));
        let diagnostics = self
            .settings_group("diagnostic", "诊断", "Diagnostics")
            .child(self.setting_switch("enableDevTools", "显示性能诊断", "在状态栏显示当前目录、任务和窗口诊断数据。", cx))
            .child(MaterialButton::new("open-logs").variant(ButtonVariant::Text).icon(icon("folder_open")).child(tr("打开日志目录"))
                .on_click(cx.listener(|this, _, _, cx| {
                    let path = this.paths.logs.clone();
                    this.job(move || aether_platform::workspace::open(&path).map_err(crate::i18n::UiError::from), |this, result, _| if let Err(error) = result { this.error = Some(error) }, cx);
                })))
            .child(MaterialButton::new("copy-diagnostics").variant(ButtonVariant::Text).icon(icon("content_copy")).child(tr("复制诊断信息"))
                .on_click(cx.listener(|this, _, _, cx| {
                    let text = format!("Aether Explorer GPUI {}\nOS: {}\nArch: {}\nGPUI Kit: 0.11.0\nMaterial: 0.3.0\nDatabase schema: 4\nSettings schema: 1\nTasks: {}\nWindows: {}\nMode: {}\nLocale: {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH, this.services.tasks.snapshot().len(), cx.windows().len(), this.settings.string("mode"), this.settings.string("language"));
                    if let Err(error) = this.native_clipboard.borrow_mut().write_text(&text) { this.error = Some(crate::i18n::display_error(error)) } else { this.show_notice(tr("诊断信息已复制"), cx) }
                    cx.notify();
                })))
            .child(MaterialButton::new("clear-thumbnails").variant(ButtonVariant::Outlined).icon(icon("cleaning_services")).child(tr("清理缩略图缓存"))
                .on_click(cx.listener(|this, _, _, cx| {
                    let thumbnails = this.services.thumbnails.clone();
                    this.job(move || thumbnails.clear_cache().map_err(crate::i18n::UiError::from), |this, result, cx| match result {
                        Ok(_) => { this.show_notice(tr("缩略图缓存已清理"), cx); this.clear_visual_cache(cx); }
                        Err(error) => this.error = Some(error),
                    }, cx);
                })));
        let initial = self
            .settings_group("restart_alt", "初始设置", "Initial settings")
            .child(div().text_size(crate::theme::text_size(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t(
                "还原外观、壁纸、菜单、字体、快捷键、终端、声明式插件和 AI 配置。文件、收藏、标签和工作台方案保留。",
                "Restore appearance, wallpaper, menus, fonts, shortcuts, terminal, declarative plugins and AI configuration. Files, favorites, tags and workbench profiles are preserved.",
            )))
            .child(self.render_reset_preferences("reset-preferences-global", false, cx));
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(folder_access)
            .when(cfg!(target_os = "macos"), |panel| panel.child(full_disk))
            .child(
                MaterialButton::new("check-permission")
                    .variant(ButtonVariant::Tonal)
                    .icon(icon("refresh"))
                    .disabled(self.file_access.checking)
                    .child(if self.file_access.checking {
                        self.t("正在检查…", "Checking…")
                    } else {
                        self.t("重新检查访问", "Check access again")
                    })
                    .map(|button| {
                        crate::ui_test::probe(
                            "check-permission",
                            button.on_click(
                                cx.listener(|this, _, _, cx| this.check_file_access(None, cx)),
                            ),
                        )
                    }),
            )
            .child(diagnostics)
            .child(self.setting_anchor("resetPreferences", initial))
            .into_any_element()
    }
}
