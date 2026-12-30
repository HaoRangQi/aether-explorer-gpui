use crate::{
    app::{Dialog, Explorer},
    state::projection::format_size,
    views::icon,
};
use aether_core::{
    TaskState,
    operations::{FileOperation, prepare_operation},
};
use aether_platform::{NativeAtomicFs, NativeTrash, volumes};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
mod history;
mod history_delete;
mod presentation;
mod volume_eject;

// 在后台把预检捕获的对象与界面选中的快照逐项核对，同名替换或缺项均停止整批。
fn prepare_selected_trash(
    entries: &[aether_core::FileEntry],
) -> aether_core::Result<aether_core::operations::OperationPlan> {
    let operation = FileOperation::Trash {
        sources: entries.iter().map(|e| e.path.clone()).collect(),
    };
    let plan = prepare_operation(operation, aether_core::ConflictStrategy::Abort)?;
    if plan.items().len() != entries.len()
        || !plan.items().iter().zip(entries).all(|(item, e)| {
            item.source.as_ref() == Some(&e.path)
                && e.identity.is_some()
                && item.source_identity == e.identity
        })
    {
        return Err(aether_core::AppError::new(
            aether_core::AppErrorKind::SourceChanged,
            "Selected source changed before trash preparation",
        ));
    }
    Ok(plan)
}

#[cfg(test)]
#[::core::prelude::v1::test]
fn list_tree_trash_rejects_replaced_source_before_submission() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("folder");
    std::fs::create_dir(&path).unwrap();
    let selected = [aether_core::FileEntry::from_path(&path).unwrap()];
    assert!(prepare_selected_trash(&selected).is_ok());
    std::fs::rename(&path, dir.path().join("previous")).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert_eq!(
        prepare_selected_trash(&selected).unwrap_err().kind,
        aether_core::AppErrorKind::SourceChanged
    );
    assert!(path.is_dir());
}

impl Explorer {
    pub(crate) fn trash_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let entries = self.selected();
        if entries.is_empty() || entries.iter().any(|entry| !entry.capabilities.trash) {
            return;
        }
        if aether_platform::updater::installation_pending() {
            self.error = Some(self.t(
                "更新即将安装，请稍候",
                "An update is about to install. Please wait.",
            ));
            return;
        }
        self.more_menu = false;
        let handle = window.window_handle();
        self.job(
            move || Ok(prepare_selected_trash(&entries)),
            move |this, result, cx| {
                match result {
                    Ok(Ok(plan)) => {
                        this.submit_recorded_plan_with_trays(plan, None, None, Vec::new(), cx);
                    }
                    Ok(Err(error)) => this.error = Some(match error.kind {
                        aether_core::AppErrorKind::NotFound
                        | aether_core::AppErrorKind::SourceChanged => this.t(
                            "所选项目已发生变化，请刷新后重试。",
                            "The selected items have changed. Refresh and try again.",
                        ),
                        aether_core::AppErrorKind::PermissionDenied => this.t(
                            "没有权限将所选项目移到废纸篓。",
                            "You do not have permission to move the selected items to Trash.",
                        ),
                        _ => this.t(
                            "无法将所选项目移到废纸篓，请检查文件状态。",
                            "Could not move the selected items to Trash. Check their availability.",
                        ),
                    }),
                    Err(error) => this.error = Some(error),
                }
                let focus = this.focus.clone();
                let _ = handle.update(cx, |_, window, cx| focus.focus(window, cx));
            },
            cx,
        );
    }

    pub fn operation_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        MenuPopup::new(
            "more-popup",
            IconButton::new(
                "more-actions",
                icon("more_horiz"),
                self.t("更多文件操作", "More file operations"),
            )
            .button_size(ButtonSize::ExtraSmall)
            .min_w_0()
            .w(Self::toolbar_icon_width())
            .map(|element| crate::ui_test::probe("more-actions", element)),
            self.build_operation_menu(cx),
        )
        .open(self.more_menu)
        .dismiss_on_blur(true)
        .when(
            self.file_action_enabled(crate::views::file_actions::FileAction::OpenWith),
            |popup| {
                popup.submenu(
                    1,
                    self.build_open_with_menu(cx),
                    self.open_with_menu
                        == Some(crate::views::contextmenu::FileMenuOrigin::Operations),
                )
            },
        )
        .on_submenu_change(cx.listener(|this, open: &bool, _, cx| {
            if *open {
                this.open_with_submenu(crate::views::contextmenu::FileMenuOrigin::Operations, cx);
            } else if this.open_with_menu
                == Some(crate::views::contextmenu::FileMenuOrigin::Operations)
            {
                this.open_with_menu = None;
                cx.notify();
            }
        }))
        .on_open_change(cx.listener(|this, open, _, cx| {
            this.more_menu = *open;
            this.open_with_menu = None;
            if *open {
                this.refresh_sidebar_tags(cx);
            }
            cx.notify();
        }))
        .into_any_element()
    }
    pub fn copy_files(&mut self, cut: bool, cx: &mut Context<Self>) {
        let entries = self.selected();
        if entries.is_empty() || entries.iter().any(|e| !e.capabilities.copy) {
            return;
        }
        let paths = entries.iter().map(|e| e.path.clone()).collect::<Vec<_>>();
        let intent = if cut {
            aether_core::platform::TransferIntent::Cut
        } else {
            aether_core::platform::TransferIntent::Copy
        };
        let result = self
            .native_clipboard
            .borrow_mut()
            .write_files(&paths, intent);
        match result {
            Ok(_) => {
                self.clipboard = Some((paths, cut));
                self.show_notice(
                    if cut {
                        "已剪切，选择目标文件夹后粘贴"
                    } else {
                        "已复制，选择目标文件夹后粘贴"
                    }
                    .into(),
                    cx,
                );
            }
            Err(error) => self.error = Some(crate::i18n::display_error(error)),
        }
        cx.notify();
    }
    pub fn paste_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target_dir) = self.local_directory() else {
            return;
        };
        let snapshot = self.native_clipboard.borrow_mut().read_files();
        match snapshot {
            Ok(Some(snapshot)) => {
                if let Err(error) = self.native_clipboard.borrow().validate_snapshot(&snapshot) {
                    self.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                    return;
                }
                let operation = if snapshot.intent == aether_core::platform::TransferIntent::Cut {
                    FileOperation::Move {
                        sources: snapshot.paths.clone(),
                        target_dir,
                    }
                } else {
                    FileOperation::Copy {
                        sources: snapshot.paths.clone(),
                        target_dir,
                    }
                };
                self.prepare_with_clipboard(operation, Some(snapshot), window, cx);
            }
            Ok(None) => {
                self.show_notice("剪贴板中没有文件".into(), cx);
                cx.notify();
            }
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }
    pub fn favorite_selected(&mut self, cx: &mut Context<Self>) {
        let locations = self
            .selected()
            .iter()
            .map(|e| e.key.0.clone())
            .collect::<Vec<_>>();
        let store = self.services.store.clone();
        self.job(
            move || {
                for location in locations {
                    store
                        .set_favorite(&location, true)
                        .map_err(crate::i18n::UiError::from)?;
                }
                Ok(())
            },
            |this, result, cx| match result {
                Ok(()) => {
                    this.show_notice("已添加到收藏".into(), cx);
                    this.refresh_sidebar_tags(cx);
                }
                Err(error) => this.error = Some(error),
            },
            cx,
        );
    }
    pub fn prepare(
        &mut self,
        operation: FileOperation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prepare_with_clipboard(operation, None, window, cx);
    }
    pub(crate) fn prepare_with_clipboard(
        &mut self,
        operation: FileOperation,
        clipboard: Option<aether_core::platform::ClipboardSnapshot>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prepare_transfer_operation(
            operation,
            clipboard,
            aether_core::ConflictStrategy::Abort,
            window,
            cx,
        );
    }

    pub(crate) fn prepare_transfer_operation(
        &mut self,
        operation: FileOperation,
        clipboard: Option<aether_core::platform::ClipboardSnapshot>,
        strategy: aether_core::ConflictStrategy,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if aether_platform::updater::installation_pending() {
            self.error = Some(self.t(
                "更新即将安装，请稍候",
                "An update is about to install. Please wait.",
            ));
            cx.notify();
            return;
        }
        let frozen = if self.dialog == Some(Dialog::Transfer) && self.operation_conflict {
            self.operation_plan.take()
        } else {
            None
        };
        self.clipboard_snapshot = clipboard;
        self.operation_generation = self.operation_generation.wrapping_add(1);
        let generation = self.operation_generation;
        self.pending_operation = Some(operation.clone());
        self.operation_plan = None;
        self.operation_conflict = false;
        self.conflict = strategy;
        let direct = matches!(
            operation,
            FileOperation::Copy { .. } | FileOperation::Move { .. }
        );
        self.dialog = (!direct).then_some(Dialog::Transfer);
        self.dialog_busy = true;
        self.dialog_error = None;
        self.more_menu = false;
        // Skip 只用于取得完整同名清单；在用户选择前不会提交任何冲突计划。
        let preflight = if direct && strategy == aether_core::ConflictStrategy::Abort {
            aether_core::ConflictStrategy::Skip
        } else {
            strategy
        };
        let handle = window.window_handle();
        self.job(
            move || {
                let prepared = prepare_operation(operation, preflight).and_then(|plan| {
                    if let Some(frozen) = frozen {
                        for (before, after) in frozen.items().iter().zip(plan.items()) {
                            if before.source_identity != after.source_identity
                                || before.destination_identity != after.destination_identity
                            {
                                return Err(aether_core::AppError::new(
                                    aether_core::AppErrorKind::SourceChanged,
                                    "File changed while choosing conflict handling",
                                ));
                            }
                        }
                    }
                    Ok(plan)
                });
                Ok(prepared)
            },
            move |this, result, cx| {
                if this.operation_generation != generation {
                    return;
                }
                this.dialog_busy = false;
                match result {
                    Ok(Ok(plan)) => {
                        let mut destinations = std::collections::HashSet::new();
                        let conflicts = direct
                            && strategy == aether_core::ConflictStrategy::Abort
                            && plan.items().iter().any(|item| {
                                if matches!(plan.operation(), FileOperation::Move { .. })
                                    && item.source == item.destination
                                {
                                    return false;
                                }
                                item.destination
                                    .as_ref()
                                    .is_some_and(|path| !destinations.insert(path))
                                    || item.destination_identity.is_some()
                            });
                        this.operation_plan = Some(plan);
                        if conflicts {
                            this.operation_conflict = true;
                            this.dialog = Some(Dialog::Transfer);
                        } else if direct {
                            if this.execute_plan(cx) {
                                this.pending_operation = None;
                                this.dialog = None;
                            } else {
                                this.error = this.dialog_error.take();
                            }
                        }
                    }
                    Ok(Err(error)) => {
                        this.operation_conflict = error.kind == aether_core::AppErrorKind::Conflict;
                        if direct {
                            this.error = Some(crate::i18n::display_error(error));
                        } else {
                            this.dialog_error = Some(crate::i18n::display_error(error));
                        }
                    }
                    Err(error) => {
                        if direct {
                            this.error = Some(error)
                        } else {
                            this.dialog_error = Some(error)
                        }
                    }
                }
                if direct && this.dialog.is_none() {
                    let focus = this.focus.clone();
                    let _ = handle.update(cx, |_, window, cx| focus.focus(window, cx));
                }
            },
            cx,
        );
    }

    pub(crate) fn resolve_transfer_conflict(
        &mut self,
        strategy: aether_core::ConflictStrategy,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy
            || (strategy == aether_core::ConflictStrategy::Replace
                && self.transfer_replaces_source())
        {
            return;
        }
        if let Some(operation) = self.pending_operation.clone() {
            self.prepare_transfer_operation(
                operation,
                self.clipboard_snapshot.clone(),
                strategy,
                window,
                cx,
            );
        }
    }

    pub(crate) fn transfer_replaces_source(&self) -> bool {
        self.operation_plan.as_ref().is_some_and(|plan| {
            plan.items()
                .iter()
                .any(|item| item.source.is_some() && item.source == item.destination)
        })
    }
    pub fn execute_plan(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some(snapshot) = &self.clipboard_snapshot
            && let Err(error) = self.native_clipboard.borrow().validate_snapshot(snapshot)
        {
            self.dialog_error = Some(crate::i18n::display_error(error));
            cx.notify();
            return false;
        }
        let Some(plan) = self.operation_plan.take() else {
            return false;
        };
        let clipboard = self.clipboard_snapshot.take();
        let tray_items = if self.dialog == Some(Dialog::TransferTarget) {
            self.transfer_target
                .draft
                .as_ref()
                .map(|draft| draft.tray_items.clone())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        self.submit_recorded_plan_with_trays(plan, clipboard, None, tray_items, cx)
    }
    pub fn quick_look(&mut self, cx: &mut Context<Self>) {
        if !self.settings.bool("enableSpacePreview") {
            return;
        }
        let paths = self
            .selected()
            .iter()
            .filter(|e| e.capabilities.preview)
            .map(|e| e.path.clone())
            .collect::<Vec<_>>();
        if paths.is_empty() {
            return;
        }
        match aether_platform::preview::QuickLookSession::show(&paths) {
            Ok(session) => self.quick_look_session = Some(session),
            Err(error) => self.error = Some(crate::i18n::display_error(error)),
        }
        cx.notify();
    }
    pub fn refresh_storage(&mut self, cx: &mut Context<Self>) {
        self.storage_generation = self.storage_generation.wrapping_add(1);
        let generation = self.storage_generation;
        self.storage_loading = true;
        self.job(
            || volumes::list().map_err(crate::i18n::UiError::from),
            move |this, result, _| this.receive_storage(generation, result),
            cx,
        );
    }
    pub(crate) fn receive_storage(
        &mut self,
        generation: u64,
        result: Result<Vec<volumes::VolumeInfo>, String>,
    ) {
        // 弹出和再挂载可能快于旧查询。旧快照和错误都不能覆盖最新结果。
        if self.storage_generation != generation {
            return;
        }
        self.storage_loading = false;
        match result {
            Ok(volumes) => self.volumes = volumes,
            Err(error) => self.error = Some(error),
        }
    }
    pub fn render_storage(&self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let external = self.page == crate::state::Page::ExternalVolumes;
        let volumes = self
            .volumes
            .iter()
            .enumerate()
            .filter(|(_, volume)| !external || volume.is_external)
            .collect::<Vec<_>>();
        let title = if external {
            self.t("外置磁盘", "External volumes")
        } else {
            self.t("存储空间", "Storage")
        };
        div()
            .id("storage-page")
            .role(accesskit::Role::Region)
            .aria_label(title.clone())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_8()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(28.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    )
                    .child(
                        MaterialButton::new("refresh-volumes")
                            .variant(ButtonVariant::Tonal)
                            .icon(icon("refresh"))
                            .accessibility_label(self.t("刷新", "Refresh"))
                            .child(self.t("刷新", "Refresh"))
                            .disabled(self.storage_loading)
                            .on_click(cx.listener(|this, _, _, cx| this.refresh_storage(cx)))
                            .map(|element| crate::ui_test::probe("refresh-volumes", element)),
                    ),
            )
            .when(self.storage_loading, |d| {
                d.child(super::expressive::wave_progress(
                    "storage-loading",
                    self.t("正在读取磁盘信息…", "Loading volumes…"),
                    None,
                ))
            })
            .when(
                external && !self.storage_loading && volumes.is_empty(),
                |d| {
                    d.child(crate::ui_test::probe(
                        "external-volumes-empty",
                        div()
                            .w_full()
                            .py_12()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .child(
                                icon("usb")
                                    .size(px(36.))
                                    .color(color(ColorRole::ON_SURFACE_VARIANT)),
                            )
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(
                                        self.t("未连接外置磁盘", "No external drives connected"),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(self.t(
                                        "连接 U 盘或外置硬盘后，点击刷新。",
                                        "Connect a USB drive or external disk, then refresh.",
                                    )),
                            ),
                    ))
                },
            )
            .children(volumes.into_iter().map(|(index, volume)| {
                let eject_volume = volume.clone();
                let path = volume.path.clone();
                let used = volume.total_bytes.saturating_sub(volume.available_bytes);
                crate::ui_test::probe(
                    ("storage-volume", index),
                    div()
                        .id(("storage-volume", index))
                        .role(accesskit::Role::Group)
                        .aria_label(volume.name.clone())
                        .flex_shrink_0()
                        .min_w_0()
                        .p_6()
                        .rounded(px(24.))
                        .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    icon("hard_drive")
                                        .size(px(34.))
                                        .color(color(ColorRole::PRIMARY)),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(div().text_size(px(20.)).child(volume.name.clone()))
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .overflow_hidden()
                                                .text_ellipsis()
                                                .whitespace_nowrap()
                                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                                .child(format!(
                                                    "{} · {}",
                                                    volume.filesystem,
                                                    volume.path.display()
                                                )),
                                        ),
                                )
                                .child(
                                    MaterialButton::new(("open-volume", index))
                                        .variant(ButtonVariant::Tonal)
                                        .button_size(ButtonSize::Small)
                                        .accessibility_label(format!(
                                            "{} {}",
                                            self.t("打开", "Open"),
                                            volume.name
                                        ))
                                        .child(self.t("打开", "Open"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.navigate(
                                                aether_core::Location::Local(path.clone()),
                                                window,
                                                cx,
                                            )
                                        }))
                                        .map(|element| {
                                            crate::ui_test::probe(("open-volume", index), element)
                                        }),
                                )
                                .when(volume.can_eject, |d| {
                                    d.child(
                                        IconButton::new(
                                            ("eject", index),
                                            icon("eject"),
                                            format!(
                                                "{} {}",
                                                self.t("弹出磁盘", "Eject volume"),
                                                volume.name
                                            ),
                                        )
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.request_volume_eject(
                                                eject_volume.clone(),
                                                window,
                                                cx,
                                            );
                                        }))
                                        .map(|element| {
                                            crate::ui_test::probe(("eject", index), element)
                                        }),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .h(px(12.))
                                .rounded_full()
                                .overflow_hidden()
                                .bg(color(ColorRole::SURFACE_CONTAINER_HIGHEST))
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(if volume.total_bytes > 0 {
                                            used as f32 / volume.total_bytes as f32
                                        } else {
                                            0.
                                        }))
                                        .bg(color(ColorRole::PRIMARY)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .text_size(px(13.))
                                .child(format!(
                                    "{} {}",
                                    self.t("已用", "Used"),
                                    format_size(Some(used))
                                ))
                                .child(format!(
                                    "{} {} / {}",
                                    self.t("可用", "Available"),
                                    format_size(Some(volume.available_bytes)),
                                    format_size(Some(volume.total_bytes))
                                )),
                        ),
                )
                .into_any_element()
            }))
            .into_any_element()
    }
}
