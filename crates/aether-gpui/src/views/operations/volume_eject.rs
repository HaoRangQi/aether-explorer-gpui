use super::*;

impl Explorer {
    pub(crate) fn request_volume_eject(
        &mut self,
        volume: volumes::VolumeInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !volume.can_eject || volume.is_root || self.dialog_busy {
            return;
        }
        self.pending_volume_eject = Some(volume);
        self.force_volume_eject = false;
        self.show_dialog(Dialog::EjectVolume, window, cx);
    }

    pub(crate) fn request_force_volume_eject(
        &mut self,
        volume: volumes::VolumeInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !volume.can_eject || !volume.is_external || volume.is_root || self.dialog_busy {
            return;
        }
        self.pending_volume_eject = Some(volume);
        self.force_volume_eject = true;
        self.show_dialog(Dialog::EjectVolume, window, cx);
    }

    pub(crate) fn render_volume_eject(&self) -> AnyElement {
        let Some(volume) = self.pending_volume_eject.as_ref() else {
            return div().into_any_element();
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(crate::ui_test::probe(
                "eject-volume-name",
                div().id("eject-volume-name").text_size(crate::theme::text_size(18.)).font_weight(crate::theme::font_weight(FontWeight::MEDIUM))
                    .role(accesskit::Role::Label).aria_label(volume.name.clone()).child(volume.name.clone()),
            ))
            .child(div().text_size(crate::theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(volume.path.display().to_string()))
            .child(if self.force_volume_eject { self.t(
                "仅在请求停止后磁盘仍无响应时使用。将请求停止所有文件任务，再强制弹出这块磁盘及其上的所有卷。尚未写入的数据可能丢失；系统确认成功前请勿拔盘。",
                "Use only when stopping has not released the disk. All file tasks will be asked to stop, then all volumes on this disk will be force-ejected. Unwritten data may be lost. Do not unplug it until the system confirms success.",
            ) } else { self.t(
                "请先保存并关闭此磁盘上的文件。弹出后，此磁盘及其上的其他卷可能暂时不可用，重新连接后可再次访问。",
                "Save and close files on this disk first. Ejecting may disconnect this volume and other volumes on the same disk until you reconnect it.",
            ) })
            .into_any_element()
    }

    pub(crate) fn confirm_volume_eject(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(volume) = self.pending_volume_eject.clone() else {
            return;
        };
        self.dialog_busy = true;
        self.dialog_error = None;
        let force = self.force_volume_eject;
        if force {
            // 确认文案明确说明全局停止；不猜测 APFS 合成卷的物理兄弟关系。
            for task in self
                .services
                .tasks
                .snapshot()
                .into_iter()
                .filter(|task| !task.state.is_terminal())
            {
                let _ = self.services.cancel_task(&task.id);
            }
        }
        let handle = window.window_handle();
        self.job(
            move || Ok(if force { volumes::force_eject_confirmed(&volume) } else { volumes::eject_confirmed(&volume) }),
            move |this, result, cx| {
                if this.dialog != Some(Dialog::EjectVolume) { return; }
                this.dialog_busy = false;
                match result {
                    Ok(Ok(())) => {
                        this.dialog = None;
                        this.pending_volume_eject = None;
                        this.show_notice(this.t("磁盘已弹出", "Volume ejected"), cx);
                        this.refresh_storage(cx);
                        let focus = this.focus.clone();
                        let _ = handle.update(cx, |_, window, cx| focus.focus(window, cx));
                    }
                    Ok(Err(error)) => {
                        this.dialog_error = Some(match error.kind {
                            aether_core::AppErrorKind::SourceChanged => this.t(
                                "磁盘挂载信息已变化，请取消并刷新存储列表后重试。",
                                "The mounted volume changed. Cancel, refresh Storage, and try again.",
                            ),
                            aether_core::AppErrorKind::InvalidPath => this.t(
                                "此磁盘不能安全弹出，请取消并刷新存储列表。",
                                "This volume cannot be safely ejected. Cancel and refresh Storage.",
                            ),
                            _ => crate::i18n::app_error(&error),
                        });
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
        cx.notify();
    }
}
