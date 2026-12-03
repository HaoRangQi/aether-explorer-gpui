use crate::{
    app::{Dialog, Explorer},
    state::projection::format_size,
    views::icon,
};
use aether_core::{
    TaskState,
    operations::{FileOperation, prepare_operation},
};
use aether_platform_macos::{MacAtomicFs, MacTrash, volumes};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
mod history;
mod presentation;
mod volume_eject;
impl Explorer {
    pub fn operation_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        MenuPopup::new(
            "more-popup",
            IconButton::new("more-actions", icon("more_horiz"), "文件操作")
                .button_size(ButtonSize::ExtraSmall)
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
            Err(error) => self.error = Some(error.to_string()),
        }
        cx.notify();
    }
    pub fn paste_files(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(target_dir) = self.local_directory() else {
            return;
        };
        let snapshot = self.native_clipboard.borrow_mut().read_files();
        match snapshot {
            Ok(Some(snapshot)) => {
                if let Err(error) = self.native_clipboard.borrow().validate_snapshot(&snapshot) {
                    self.error = Some(error.to_string());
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
                self.prepare_with_clipboard(operation, Some(snapshot), cx);
            }
            Ok(None) => {
                self.show_notice("剪贴板中没有文件".into(), cx);
                cx.notify();
            }
            Err(error) => {
                self.error = Some(error.to_string());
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
                        .map_err(|e| e.to_string())?;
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
    pub fn prepare(&mut self, operation: FileOperation, _: &mut Window, cx: &mut Context<Self>) {
        self.prepare_with_clipboard(operation, None, cx);
    }
    pub(crate) fn prepare_with_clipboard(
        &mut self,
        operation: FileOperation,
        clipboard: Option<aether_core::platform::ClipboardSnapshot>,
        cx: &mut Context<Self>,
    ) {
        if aether_platform_macos::updater::installation_pending() {
            self.error = Some(self.t(
                "更新即将安装，请稍候",
                "An update is about to install. Please wait.",
            ));
            cx.notify();
            return;
        }
        self.clipboard_snapshot = clipboard;
        self.operation_generation = self.operation_generation.wrapping_add(1);
        let generation = self.operation_generation;
        self.pending_operation = Some(operation.clone());
        self.operation_plan = None;
        self.operation_conflict = false;
        self.dialog = Some(Dialog::Transfer);
        self.dialog_busy = true;
        self.dialog_error = None;
        self.more_menu = false;
        let strategy = self.conflict;
        self.job(
            move || Ok(prepare_operation(operation, strategy)),
            move |this, result, _| {
                if this.dialog != Some(Dialog::Transfer) || this.operation_generation != generation
                {
                    return;
                }
                this.dialog_busy = false;
                match result {
                    Ok(Ok(plan)) => this.operation_plan = Some(plan),
                    Ok(Err(error)) => {
                        this.operation_conflict = error.kind == aether_core::AppErrorKind::Conflict;
                        this.dialog_error = Some(error.to_string());
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn execute_plan(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some(snapshot) = &self.clipboard_snapshot
            && let Err(error) = self.native_clipboard.borrow().validate_snapshot(snapshot)
        {
            self.dialog_error = Some(error.to_string());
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
        match aether_platform_macos::preview::QuickLookSession::show(&paths) {
            Ok(session) => self.quick_look_session = Some(session),
            Err(error) => self.error = Some(error.to_string()),
        }
        cx.notify();
    }
    pub fn refresh_storage(&mut self, cx: &mut Context<Self>) {
        self.storage_loading = true;
        self.job(
            || volumes::list().map_err(|e| e.to_string()),
            |this, result, _| {
                this.storage_loading = false;
                match result {
                    Ok(volumes) => this.volumes = volumes,
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn render_storage(&self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("storage-page")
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
                            .child(self.t("存储空间", "Storage")),
                    )
                    .child(
                        MaterialButton::new("refresh-volumes")
                            .variant(ButtonVariant::Tonal)
                            .icon(icon("refresh"))
                            .child(self.t("刷新", "Refresh"))
                            .on_click(cx.listener(|this, _, _, cx| this.refresh_storage(cx))),
                    ),
            )
            .when(self.storage_loading, |d| {
                d.child(super::expressive::wave_progress(
                    "storage-loading",
                    self.t("正在读取磁盘信息…", "Loading volumes…"),
                    None,
                ))
            })
            .children(self.volumes.iter().enumerate().map(|(index, volume)| {
                let eject_volume = volume.clone();
                let used = volume.total_bytes.saturating_sub(volume.available_bytes);
                div()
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
                                    .child(div().text_size(px(20.)).child(volume.name.clone()))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(format!(
                                                "{} · {}",
                                                volume.filesystem,
                                                volume.path.display()
                                            )),
                                    ),
                            )
                            .when(volume.can_eject, |d| {
                                d.child(
                                    IconButton::new(
                                        ("eject", index),
                                        icon("eject"),
                                        self.t("弹出磁盘", "Eject volume"),
                                    )
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.request_volume_eject(eject_volume.clone(), window, cx);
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
                            .child(format!("已用 {}", format_size(Some(used))))
                            .child(format!(
                                "可用 {} / {}",
                                format_size(Some(volume.available_bytes)),
                                format_size(Some(volume.total_bytes))
                            )),
                    )
                    .into_any_element()
            }))
            .into_any_element()
    }
}
