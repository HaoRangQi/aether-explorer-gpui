use crate::app::{Dialog, Explorer};
use aether_core::{CollectionId, ConflictStrategy, Location, operations::FileOperation};
use aether_platform_macos::{
    dialogs,
    terminal::{self, ExtensionAction},
    workspace,
};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum FileAction {
    Open = 1,
    Rename,
    Copy,
    Cut,
    Paste,
    Duplicate,
    NewFile,
    NewFolder,
    Favorite,
    RemoveFavorite,
    Tag,
    Compress,
    Extract,
    Reveal,
    OpenWith,
    Terminal,
    Hidden,
    Trash,
    CopyNames,
    CopyPaths,
    Hash,
    Info,
    OpenInTab,
    OpenInWindow,
    QuickLook,
    AI,
    History,
    Refresh,
    CopyTo,
    MoveTo,
    Share,
    AddToTray,
    SelectAll,
    DeselectAll,
    InvertSelection,
    PermanentDelete,
}
impl Explorer {
    pub(super) fn file_actions(&self) -> Vec<(FileAction, String, &'static str, bool)> {
        use FileAction::*;
        let selected = self.selected();
        let has = !selected.is_empty();
        let local = has
            && selected
                .iter()
                .all(|e| matches!(e.key.0, Location::Local(_)));
        let copyable = local && selected.iter().all(|e| e.capabilities.copy);
        let movable = copyable && selected.iter().all(|e| e.capabilities.move_item);
        let renamable = local && selected.iter().all(|e| e.capabilities.rename);
        let trashable = local && selected.iter().all(|e| e.capabilities.trash);
        let directory = self.local_directory().is_some();
        let single = selected.len() == 1;
        let can_open_context = self.context_open_location().is_some();
        vec![
            (
                SelectAll,
                self.t("全选", "Select all"),
                "select_all",
                !self.tab().pane().projected.keys.is_empty(),
            ),
            (
                DeselectAll,
                self.t("取消选择", "Deselect all"),
                "deselect",
                has,
            ),
            (
                InvertSelection,
                self.t("反选", "Invert selection"),
                "flip_to_back",
                !self.tab().pane().projected.keys.is_empty(),
            ),
            (
                Open,
                self.t("打开", "Open"),
                "open_in_new",
                has && (selected[0].capabilities.open || selected[0].capabilities.read_children),
            ),
            (
                OpenWith,
                self.t("打开方式…", "Open with…"),
                "apps",
                single && local && !selected[0].is_dir,
            ),
            (
                Rename,
                self.t("重命名", "Rename"),
                "edit",
                single && renamable,
            ),
            (
                OpenInTab,
                self.t("在新标签页中打开", "Open in new tab"),
                "tab",
                can_open_context,
            ),
            (
                OpenInWindow,
                self.t("在新窗口中打开", "Open in new window"),
                "open_in_new",
                can_open_context,
            ),
            (Copy, self.t("复制", "Copy"), "content_copy", copyable),
            (Cut, self.t("剪切", "Cut"), "content_cut", movable),
            (
                AddToTray,
                self.t("加入暂存区…", "Add to file tray…"),
                "inventory_2",
                copyable,
            ),
            (
                CopyTo,
                self.t("复制到…", "Copy to…"),
                "drive_file_move",
                copyable,
            ),
            (
                MoveTo,
                self.t("移动到…", "Move to…"),
                "drive_file_move",
                movable,
            ),
            (
                Paste,
                self.t("粘贴到此处", "Paste here"),
                "content_paste",
                directory,
            ),
            (
                Duplicate,
                self.t("制作副本", "Duplicate"),
                "file_copy",
                copyable,
            ),
            (
                NewFile,
                self.t("新建文件", "New file"),
                "note_add",
                directory,
            ),
            (
                NewFolder,
                self.t("新建文件夹", "New folder"),
                "create_new_folder",
                directory,
            ),
            (
                Extract,
                self.t("解压缩到…", "Extract to…"),
                "unarchive",
                single
                    && copyable
                    && selected[0]
                        .path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip")),
            ),
            (
                Compress,
                self.t("压缩为 ZIP", "Compress to ZIP"),
                "folder_zip",
                copyable,
            ),
            (
                Terminal,
                self.t("在终端中打开", "Open in Terminal"),
                "terminal",
                directory || local,
            ),
            (Info, self.t("查看简介", "Get info"), "info", has),
            (
                CopyNames,
                self.t("复制文件名", "Copy names"),
                "text_fields",
                has,
            ),
            (
                Favorite,
                self.t("收藏 / 取消收藏", "Toggle favorite"),
                "star",
                has,
            ),
            (
                RemoveFavorite,
                self.t("从收藏移除", "Remove from Favorites"),
                "star_border",
                has && matches!(
                    self.tab().pane().location,
                    Location::Collection(CollectionId::Favorites)
                ),
            ),
            (Tag, self.t("文件标签…", "File tags…"), "label", has),
            (
                QuickLook,
                self.t("快速查看", "Quick Look"),
                "visibility",
                local
                    && selected.iter().any(|e| e.capabilities.preview)
                    && self.settings.bool("enableSpacePreview"),
            ),
            (
                Reveal,
                self.t("在 Finder 中显示", "Reveal in Finder"),
                "folder_open",
                local,
            ),
            (
                Share,
                self.t("共享…", "Share…"),
                "ios_share",
                local
                    && !self.share_pending
                    && selected.iter().all(|entry| entry.identity.is_some()),
            ),
            (
                CopyPaths,
                self.t("复制文件路径", "Copy file paths"),
                "link",
                has,
            ),
            (
                Hash,
                self.t("计算 SHA-256", "Calculate SHA-256"),
                "fingerprint",
                single && local && !selected[0].is_dir,
            ),
            (
                Hidden,
                self.t("显示隐藏文件", "Show hidden files"),
                "visibility",
                true,
            ),
            (Refresh, self.t("刷新", "Refresh"), "refresh", true),
            (
                Trash,
                self.t("移到废纸篓", "Move to Trash"),
                "delete",
                trashable,
            ),
            (
                PermanentDelete,
                self.t("永久删除…", "Delete permanently…"),
                "delete_forever",
                trashable && selected.iter().all(|entry| entry.identity.is_some()),
            ),
            (AI, self.t("AI 助手", "AI assistant"), "auto_awesome", true),
            (
                History,
                self.t("操作历史", "Operation history"),
                "history",
                true,
            ),
        ]
        .into_iter()
        .filter(|(action, _, _, _)| {
            *action != PermanentDelete || self.settings.bool("enablePermanentDelete")
        })
        .collect()
    }

    /// The original menu opens folders themselves and files' containing folder.
    fn context_open_location(&self) -> Option<Location> {
        let selected = self.selected();
        let Some(entry) = selected.first() else {
            return Some(self.tab().pane().location.clone());
        };
        if entry.is_dir {
            return entry
                .capabilities
                .read_children
                .then(|| entry.key.0.clone());
        }
        match &entry.key.0 {
            Location::Local(path) => path
                .parent()
                .map(|parent| Location::Local(parent.to_owned())),
            Location::Remote { connection, path } => {
                let parent = path
                    .rsplit_once('/')
                    .map(|(parent, _)| if parent.is_empty() { "/" } else { parent })?;
                Some(Location::Remote {
                    connection: connection.clone(),
                    path: parent.to_owned(),
                })
            }
            Location::Collection(_) => None,
        }
    }

    pub fn file_action_enabled(&self, action: FileAction) -> bool {
        self.dialog.is_none()
            && self
                .file_actions()
                .iter()
                .any(|(candidate, _, _, enabled)| *candidate == action && *enabled)
    }

    pub fn run_file_action(
        &mut self,
        action: FileAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.file_action_enabled(action) {
            return;
        }
        self.more_menu = false;
        use FileAction::*;
        match action {
            SelectAll | DeselectAll | InvertSelection => {
                let pane = self.tab_mut().pane_mut();
                match action {
                    SelectAll => pane.selection.all(&pane.projected.keys),
                    DeselectAll => pane.selection.clear(),
                    InvertSelection => pane.selection.invert(&pane.projected.keys),
                    _ => unreachable!(),
                }
                self.focus.focus(window, cx);
                self.load_preview(window, cx);
            }
            AddToTray => self.open_file_trays(true, window, cx),
            Open => self.open_selected(window, cx),
            OpenInTab | OpenInWindow => {
                let Some(location) = self.context_open_location() else {
                    return;
                };
                if action == OpenInTab {
                    self.new_tab(location, window, cx);
                    self.focus.focus(window, cx);
                } else if let Err(error) =
                    crate::app::open_window(self.services.clone(), self.paths.clone(), location, cx)
                {
                    self.error = Some(error.to_string());
                }
            }
            QuickLook => self.quick_look(cx),
            Share => self.share_selected(window, cx),
            AI => self.show_dialog(Dialog::AI, window, cx),
            History => self.open_history(cx),
            Refresh => self.load_active(cx),
            Rename => self.show_dialog(Dialog::Rename, window, cx),
            Copy => self.copy_files(false, cx),
            Cut => self.copy_files(true, cx),
            Paste => self.paste_files(window, cx),
            CopyTo | MoveTo => self.open_transfer_target(action == MoveTo, window, cx),
            Duplicate => {
                if let Some(target_dir) = self
                    .selected()
                    .first()
                    .and_then(|e| e.path.parent())
                    .map(|p| p.to_owned())
                {
                    self.conflict = ConflictStrategy::KeepBoth;
                    self.prepare(
                        FileOperation::Copy {
                            sources: self.selected().into_iter().map(|e| e.path).collect(),
                            target_dir,
                        },
                        window,
                        cx,
                    );
                }
            }
            NewFile => self.show_dialog(Dialog::NewFile, window, cx),
            NewFolder => self.show_dialog(Dialog::NewFolder, window, cx),
            Favorite => self.toggle_selected_favorites(cx),
            RemoveFavorite => {
                let locations = self
                    .selected()
                    .into_iter()
                    .map(|e| e.key.0)
                    .collect::<Vec<_>>();
                let store = self.services.store.clone();
                self.job(
                    move || {
                        for location in locations {
                            store
                                .set_favorite(&location, false)
                                .map_err(|e| e.to_string())?;
                        }
                        Ok(())
                    },
                    |this, result, cx| match result {
                        Ok(()) => {
                            this.refresh_sidebar_tags(cx);
                            this.load_active(cx);
                        }
                        Err(error) => this.error = Some(error),
                    },
                    cx,
                );
            }
            Tag => {
                self.show_dialog(Dialog::Tag, window, cx);
            }
            Compress => self.show_dialog(Dialog::Compress, window, cx),
            Trash => self.show_dialog(Dialog::Trash, window, cx),
            PermanentDelete => self.begin_permanent_delete(window, cx),
            Extract => self.native_dialog_in(
                dialogs::choose_directory(self.local_directory().as_deref()),
                window,
                cx,
                move |this, result, window, cx| match result {
                    Ok(Some(output_dir)) => {
                        if let Some(entry) = this.selected().first() {
                            this.prepare(
                                FileOperation::Extract {
                                    archive: entry.path.clone(),
                                    output_dir,
                                },
                                window,
                                cx,
                            );
                        }
                    }
                    Ok(None) => {}
                    Err(error) => this.error = Some(error.to_string()),
                },
            ),
            Reveal => {
                let paths = self
                    .selected()
                    .into_iter()
                    .map(|e| e.path)
                    .collect::<Vec<_>>();
                self.job(
                    move || workspace::reveal(&paths).map_err(|e| e.to_string()),
                    |this, result, _| {
                        if let Err(error) = result {
                            this.error = Some(error)
                        }
                    },
                    cx,
                );
            }
            OpenWith => {
                if let Err(error) = self.load_open_with_applications() {
                    self.error = Some(error.to_string());
                }
                self.show_dialog(Dialog::OpenWith, window, cx);
            }
            Terminal => self.open_configured_terminal(window, cx),
            Hidden => self.set_setting(
                "showHiddenFiles",
                (!self.settings.bool("showHiddenFiles")).into(),
                cx,
            ),
            CopyNames | CopyPaths => {
                let text = self
                    .selected()
                    .iter()
                    .map(|e| {
                        if matches!(action, CopyNames) {
                            e.display_name.clone()
                        } else {
                            crate::app::location_display(&e.key.0)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                if let Err(error) = self.native_clipboard.borrow_mut().write_text(&text) {
                    self.error = Some(error.to_string())
                } else {
                    self.show_notice(self.t("已复制到剪贴板", "Copied to clipboard"), cx);
                }
            }
            Hash => self.calculate_selected_hash(cx),
            Info => {
                self.show_preview = true;
                self.load_preview(window, cx);
            }
        }
        cx.notify();
    }
    fn toggle_selected_favorites(&mut self, cx: &mut Context<Self>) {
        let locations = self
            .selected()
            .into_iter()
            .map(|entry| entry.key.0)
            .collect::<Vec<_>>();
        let store = self.services.store.clone();
        self.job(
            move || {
                let favorites = store.favorites().map_err(|error| error.to_string())?;
                let enabled = !locations
                    .iter()
                    .all(|location| favorites.contains(location));
                for location in locations {
                    store
                        .set_favorite(&location, enabled)
                        .map_err(|error| error.to_string())?;
                }
                Ok(enabled)
            },
            |this, result, cx| match result {
                Ok(enabled) => {
                    this.refresh_sidebar_tags(cx);
                    this.show_notice(
                        if enabled {
                            this.t("已添加到收藏", "Added to Favorites")
                        } else {
                            this.t("已从收藏移除", "Removed from Favorites")
                        },
                        cx,
                    );
                    if matches!(
                        this.tab().pane().location,
                        Location::Collection(CollectionId::Favorites)
                    ) {
                        this.load_active(cx);
                    }
                }
                Err(error) => this.error = Some(error),
            },
            cx,
        );
    }
    fn open_configured_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.local_directory().or_else(|| {
            self.selected()
                .first()
                .and_then(|e| e.path.parent())
                .map(|p| p.to_owned())
        });
        let Some(current) = current else {
            return;
        };
        let mut lines = Vec::new();
        if self.settings.bool("terminalCommandsEnabled") {
            for key in ["customTerminalCommand", "terminalArgs"] {
                let line = self.settings.string(key);
                if !line.trim().is_empty() {
                    lines.push(line.to_owned());
                }
            }
            if let Some(scripts) = self.settings.values["terminalScripts"].as_array() {
                lines.extend(
                    scripts
                        .iter()
                        .filter(|s| s["enabled"] == true && s["pendingReview"] != true)
                        .filter_map(|s| s["script"].as_str())
                        .filter(|line| !line.trim().is_empty())
                        .map(str::to_owned),
                );
            }
        }
        let action = ExtensionAction {
            id: "terminal-open".into(),
            label: self.t("在终端中打开", "Open in Terminal"),
            enabled: true,
            action_type: "terminal".into(),
            terminal_app: self.settings.string("terminalApp").into(),
            terminal_args: lines.join("\n"),
            command: String::new(),
            url_template: String::new(),
            working_directory: "selection".into(),
            confirm_execution: !lines.is_empty(),
            pending_review: false,
        };
        let selection = self.selected().first().map(|e| e.path.clone());
        match terminal::prepare_extension(&action, selection.as_deref(), &current) {
            Ok(plan) => {
                self.extension.plan = Some(plan);
                if action.confirm_execution {
                    self.show_dialog(Dialog::ExtensionRun, window, cx);
                } else {
                    self.execute_extension(cx);
                }
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }
    pub fn render_open_with(&self, cx: &mut Context<Self>) -> AnyElement {
        let content = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "默认应用更改会应用于同一文件类型。",
                        "Changing the default app applies to this file type.",
                    )),
            )
            .children(
                self.open_with_applications
                    .iter()
                    .enumerate()
                    .map(|(i, application)| {
                        let open = application.path.clone();
                        let default = application.path.clone();
                        let name = application.name.clone();
                        let path = application.path.display().to_string();
                        div()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .flex_shrink_0()
                            .gap_2()
                            .items_center()
                            .child(
                                self.application_icon(&application.path, 32.)
                                    .map(|image| {
                                        crate::ui_test::probe(("open-with-dialog-icon", i), image)
                                            .into_any_element()
                                    })
                                    .unwrap_or_else(|| {
                                        crate::views::icon("apps").size(px(32.)).into_any_element()
                                    }),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .w_full()
                                            .min_w_0()
                                            .truncate()
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(name),
                                    )
                                    .child(crate::ui_test::probe(
                                        ("open-with-path", i),
                                        div()
                                            .w_full()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(px(11.))
                                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(path),
                                    )),
                            )
                            .child(crate::ui_test::probe(
                                ("open-with-open", i),
                                MaterialButton::new(("open-with", i))
                                    .variant(ButtonVariant::Tonal)
                                    .button_size(ButtonSize::Small)
                                    .flex_shrink_0()
                                    .child(self.t("打开", "Open"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.open_with_application(open.clone(), false, cx)
                                    })),
                            ))
                            .child(crate::ui_test::probe(
                                ("open-with-default", i),
                                MaterialButton::new(("default-with", i))
                                    .variant(ButtonVariant::Text)
                                    .button_size(ButtonSize::Small)
                                    .flex_shrink_0()
                                    .disabled(application.is_default)
                                    .child(if application.is_default {
                                        self.t("当前默认", "Current default")
                                    } else {
                                        self.t("设为默认", "Make default")
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.open_with_application(default.clone(), true, cx)
                                    })),
                            ))
                            .map(|row| crate::ui_test::probe(("open-with-row", i), row))
                    }),
            )
            .child(
                MaterialButton::new("other-application")
                    .variant(ButtonVariant::Outlined)
                    .child(self.t("选择其他应用…", "Choose another app…"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.native_dialog(
                            dialogs::choose_application(),
                            cx,
                            move |this, result, cx| match result {
                                Ok(Some(app)) => this.open_with_application(app, false, cx),
                                Ok(None) => {}
                                Err(error) => {
                                    this.error = Some(error.to_string());
                                    cx.notify();
                                }
                            },
                        )
                    })),
            );
        crate::ui_test::probe("open-with-content", content).into_any_element()
    }
    fn open_with_application(
        &mut self,
        application: std::path::PathBuf,
        set_default: bool,
        cx: &mut Context<Self>,
    ) {
        let paths = self
            .dialog_selection
            .iter()
            .filter(|e| matches!(e.key.0, Location::Local(_)))
            .map(|e| e.path.clone())
            .collect::<Vec<_>>();
        if paths.is_empty() {
            return;
        }
        if set_default {
            match workspace::set_default_application(&paths[0], &application) {
                Ok(()) => {
                    self.open_with_applications =
                        workspace::open_with_options(&paths[0]).unwrap_or_default();
                    self.show_notice(self.t("默认应用已更新", "Default application updated"), cx);
                }
                Err(error) => self.error = Some(error.to_string()),
            }
            cx.notify();
        } else {
            self.dialog = None;
            self.launch_with_application(paths, application, cx);
        }
    }
    pub(super) fn open_selected_with_application(
        &mut self,
        application: std::path::PathBuf,
        cx: &mut Context<Self>,
    ) {
        if self.file_action_enabled(FileAction::OpenWith) {
            let paths = self
                .selected()
                .iter()
                .map(|entry| entry.path.clone())
                .collect();
            self.launch_with_application(paths, application, cx);
        }
    }

    fn launch_with_application(
        &mut self,
        paths: Vec<std::path::PathBuf>,
        application: std::path::PathBuf,
        cx: &mut Context<Self>,
    ) {
        self.job(
            move || {
                workspace::open_with(&paths, &application).map_err(|e| e.to_string())?;
                Ok(paths)
            },
            |this, result, cx| match result {
                Ok(paths) => {
                    for path in paths {
                        this.remember_recent(Location::Local(path), cx);
                    }
                }
                Err(error) => this.error = Some(error),
            },
            cx,
        );
    }
}
