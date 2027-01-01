use crate::app::{Dialog, Explorer};
use aether_core::{CollectionId, ConflictStrategy, Location, operations::FileOperation};
use aether_platform::{dialogs, workspace};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
mod terminal;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileActionTarget {
    Selection,
    Browse,
    #[default]
    Directory,
}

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
    DataPreview,
    PasteTextFile,
}
pub(super) type Shortcut = (FileAction, String, &'static str, bool);
pub(super) struct FileShortcuts {
    pub select_all: Shortcut,
    pub deselect_all: Shortcut,
    pub rename: Shortcut,
    pub add_to_tray: Shortcut,
    pub new_folder: Shortcut,
    pub info: Shortcut,
    pub hidden: Shortcut,
    pub refresh: Shortcut,
}

impl Explorer {
    // 工具条只需要这些动作；绘制每一帧时不应为构造整个右键菜单而读取剪贴板。
    pub(super) fn file_shortcuts(&self) -> FileShortcuts {
        use FileAction::*;
        let pane = self.tab().pane();
        let selected = pane.selection_info();
        let has = !selected.indices.is_empty();
        let single = selected.indices.len() == 1;
        let renamable = selected.local && selected.renamable;
        let directory = self.local_directory().is_some();
        FileShortcuts {
            select_all: (
                SelectAll,
                self.t("全选", "Select all"),
                "select_all",
                !pane.projected.keys.is_empty(),
            ),
            deselect_all: (
                DeselectAll,
                self.t("取消选择", "Deselect all"),
                "deselect",
                has,
            ),
            rename: (
                Rename,
                self.t("重命名", "Rename"),
                "edit",
                single && renamable,
            ),
            add_to_tray: (
                AddToTray,
                self.t("加入暂存区…", "Add to file tray…"),
                "inventory_2",
                selected.can_collect(),
            ),
            new_folder: (
                NewFolder,
                self.t("新建文件夹", "New folder"),
                "create_new_folder",
                directory,
            ),
            info: (Info, self.t("查看简介", "Get info"), "info", has),
            hidden: (
                Hidden,
                self.t("显示隐藏文件", "Show hidden files"),
                "visibility",
                true,
            ),
            refresh: (Refresh, self.t("刷新", "Refresh"), "refresh", true),
        }
    }

    pub(super) fn file_actions(&self) -> Vec<(FileAction, String, &'static str, bool)> {
        self.file_actions_for(FileActionTarget::Selection)
    }

    pub(super) fn file_actions_for(
        &self,
        target: FileActionTarget,
    ) -> Vec<(FileAction, String, &'static str, bool)> {
        use FileAction::*;
        let pane = self.tab().pane();
        if target == FileActionTarget::Browse {
            let folder = pane.browsed().is_some_and(|e| e.is_dir);
            return vec![
                (
                    Open,
                    if folder {
                        self.t("进入文件夹", "Enter folder")
                    } else {
                        self.t("打开", "Open")
                    },
                    "open_in_new",
                    pane.browsed().is_some(),
                ),
                (
                    OpenInTab,
                    if folder {
                        self.t("在新标签页中打开", "Open in new tab")
                    } else {
                        self.t(
                            "在新标签页打开所在文件夹",
                            "Open enclosing folder in new tab",
                        )
                    },
                    "tab",
                    self.context_open_location(target).is_some(),
                ),
            ];
        }
        let selected = pane.selection_info();
        let first = selected.indices.first().map(|&index| &pane.entries[index]);
        let has = first.is_some();
        let persistent = has && !matches!(pane.location, Location::Snapshot(_));
        let local = selected.local;
        let copyable = selected.can_copy();
        let movable = copyable && selected.movable;
        let shortcuts = self.file_shortcuts();
        let trashable = local && selected.trashable;
        let directory = self.local_directory().is_some();
        let single = selected.indices.len() == 1;
        let local_file = single && local && first.is_some_and(|entry| !entry.is_dir);
        let plugin_file = local_file
            && first.is_some_and(|entry| {
                aether_plugin_runtime::invocation::FileGrant::check_entry(entry, &pane.location)
                    .is_ok()
            });
        let can_open_context = self.context_open_location(target).is_some();
        vec![
            shortcuts.select_all,
            shortcuts.deselect_all,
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
                first.is_some_and(|e| e.capabilities.open || e.capabilities.read_children),
            ),
            (
                OpenWith,
                self.t("打开方式…", "Open with…"),
                "apps",
                local_file,
            ),
            shortcuts.rename,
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
            shortcuts.add_to_tray,
            (
                CopyTo,
                self.t("复制到…", "Copy to…"),
                "drive_file_move",
                selected.can_collect(),
            ),
            (
                MoveTo,
                self.t("移动到…", "Move to…"),
                "drive_file_move",
                selected.can_collect() && selected.movable,
            ),
            (
                Paste,
                self.t("粘贴到此处", "Paste here"),
                "content_paste",
                directory
                    && self
                        .native_clipboard
                        .borrow_mut()
                        .read_files()
                        .is_ok_and(|files| files.is_some()),
            ),
            (
                PasteTextFile,
                self.t("粘贴为文本文件…", "Paste as Text File…"),
                "description",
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
            shortcuts.new_folder,
            (
                Extract,
                self.t("解压缩到…", "Extract to…"),
                "unarchive",
                single
                    && copyable
                    && first
                        .and_then(|e| e.path.extension())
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
                directory || (target == FileActionTarget::Selection && local),
            ),
            shortcuts.info,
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
                persistent,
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
            (Tag, self.t("文件标签…", "File tags…"), "label", persistent),
            (
                QuickLook,
                if cfg!(windows) {
                    self.t("用默认应用打开", "Open with default app")
                } else {
                    self.t("快速查看", "Quick Look")
                },
                "visibility",
                local && selected.previewable && self.settings.bool("enableSpacePreview"),
            ),
            (
                DataPreview,
                self.t("数据预览", "Data preview"),
                "table_chart",
                plugin_file,
            ),
            (
                Reveal,
                if cfg!(windows) {
                    self.t("在文件资源管理器中显示", "Show in File Explorer")
                } else {
                    self.t("在 Finder 中显示", "Reveal in Finder")
                },
                "folder_open",
                local,
            ),
            (
                Share,
                self.t("共享…", "Share…"),
                "ios_share",
                local && !self.share_pending && selected.identified,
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
                plugin_file,
            ),
            shortcuts.hidden,
            shortcuts.refresh,
            (
                Trash,
                if selected.indices.len() > 1 {
                    let n = selected.indices.len();
                    if cfg!(windows) {
                        self.language.text(
                            &format!("将 {n} 项移到回收站"),
                            &format!("Move {n} items to Recycle Bin"),
                        )
                    } else {
                        self.language.text(
                            &format!("将 {n} 项移到废纸篓"),
                            &format!("Move {n} items to Trash"),
                        )
                    }
                } else if cfg!(windows) {
                    self.t("移到回收站", "Move to Recycle Bin")
                } else {
                    self.t("移到废纸篓", "Move to Trash")
                },
                "delete",
                trashable,
            ),
            (
                PermanentDelete,
                self.t("永久删除…", "Delete permanently…"),
                "delete_forever",
                trashable && selected.identified,
            ),
            (
                AI,
                self.t("智能操作", "Smart Actions"),
                "auto_awesome",
                true,
            ),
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
    fn context_open_location(&self, target: FileActionTarget) -> Option<Location> {
        if target == FileActionTarget::Browse {
            let entry = self.tab().pane().browsed()?;
            return if entry.is_dir {
                Some(entry.key.0.clone())
            } else {
                Some(Location::Local(entry.path.parent()?.to_owned()))
            };
        }
        if target == FileActionTarget::Directory {
            return Some(self.tab().pane().location.clone());
        }
        let pane = self.tab().pane();
        let selected = pane.selection_info();
        let Some(&index) = selected.indices.first() else {
            return Some(self.tab().pane().location.clone());
        };
        let entry = &pane.entries[index];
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
            Location::Snapshot(item) => item.parent().map(Location::Snapshot),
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
        self.run_file_action_for(action, FileActionTarget::Selection, window, cx);
    }

    pub(super) fn run_file_action_for(
        &mut self,
        action: FileAction,
        target: FileActionTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some()
            || !self
                .file_actions_for(target)
                .iter()
                .any(|(candidate, _, _, enabled)| *candidate == action && *enabled)
        {
            return;
        }
        self.more_menu = false;
        use FileAction::*;
        match action {
            SelectAll | DeselectAll | InvertSelection => {
                let pane = self.tab_mut().pane_mut();
                pane.tree.focus = None;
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
            Open if target == FileActionTarget::Browse => {
                if let Some(entry) = self.tab().pane().browsed().cloned() {
                    self.activate_entry(self.tab().active_pane(), entry, window, cx);
                }
            }
            Open => self.open_selected(window, cx),
            OpenInTab | OpenInWindow => {
                let Some(location) = self.context_open_location(target) else {
                    return;
                };
                if action == OpenInTab {
                    self.new_tab(location, window, cx);
                    self.focus.focus(window, cx);
                } else if let Err(error) =
                    crate::app::open_window(self.services.clone(), self.paths.clone(), location, cx)
                {
                    self.error = Some(crate::i18n::display_error(error));
                }
            }
            QuickLook => self.quick_look(cx),
            DataPreview => self.open_data_preview(window, cx),
            Share => self.share_selected(window, cx),
            AI => self.show_dialog(Dialog::AI, window, cx),
            History => self.open_history(cx),
            Refresh => self.load_active(cx),
            Rename => self.show_dialog(Dialog::Rename, window, cx),
            Copy => self.copy_files(false, cx),
            Cut => self.copy_files(true, cx),
            Paste => self.paste_files(window, cx),
            PasteTextFile => self.paste_text_file(window, cx),
            CopyTo | MoveTo => self.open_transfer_target(action == MoveTo, window, cx),
            Duplicate => {
                if let Some(target_dir) = self
                    .selected()
                    .first()
                    .and_then(|e| e.path.parent())
                    .map(|p| p.to_owned())
                {
                    self.prepare_transfer_operation(
                        FileOperation::Copy {
                            sources: self.selected().into_iter().map(|e| e.path).collect(),
                            target_dir,
                        },
                        None,
                        ConflictStrategy::KeepBoth,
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
                                .map_err(crate::i18n::UiError::from)?;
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
            Trash => self.trash_selected(window, cx),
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
                    Err(error) => this.error = Some(crate::i18n::display_error(error)),
                },
            ),
            Reveal => {
                let paths = self
                    .selected()
                    .into_iter()
                    .map(|e| e.path)
                    .collect::<Vec<_>>();
                self.job(
                    move || workspace::reveal(&paths).map_err(crate::i18n::UiError::from),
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
                    self.error = Some(crate::i18n::display_error(error));
                }
                self.show_dialog(Dialog::OpenWith, window, cx);
            }
            Terminal => self.open_configured_terminal(target, cx),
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
                        } else if let Location::Snapshot(item) = &e.key.0 {
                            item.relative_path()
                        } else {
                            crate::app::location_display(&e.key.0)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                if let Err(error) = self.native_clipboard.borrow_mut().write_text(&text) {
                    self.error = Some(crate::i18n::display_error(error))
                } else {
                    self.show_notice(self.t("已复制到剪贴板", "Copied to clipboard"), cx);
                }
            }
            Hash => self.calculate_selected_hash(window, cx),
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
                let favorites = store.favorites().map_err(crate::i18n::UiError::from)?;
                let enabled = !locations
                    .iter()
                    .all(|location| favorites.contains(location));
                for location in locations {
                    store
                        .set_favorite(&location, enabled)
                        .map_err(crate::i18n::UiError::from)?;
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
                                    this.error = Some(crate::i18n::display_error(error));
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
                Err(error) => self.error = Some(crate::i18n::display_error(error)),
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
                workspace::open_with(&paths, &application).map_err(crate::i18n::UiError::from)?;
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
