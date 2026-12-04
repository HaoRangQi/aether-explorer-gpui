use crate::{app::Explorer, views::tabs::ns_view};
use aether_core::AppError;
use aether_platform_macos::share;
use gpui_kit::*;

impl Explorer {
    pub(super) fn share_selected(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.share_pending {
            return;
        }
        let files = self
            .selected()
            .into_iter()
            .map(|entry| entry.identity.map(|identity| (entry.path, identity)))
            .collect::<Option<Vec<_>>>();
        let Some(files) = files else {
            self.error = Some(self.t(
                "文件状态已变化，请重新选择",
                "Files changed. Select them again.",
            ));
            return;
        };
        let anchor = window.mouse_position();
        let services = self.services.clone();
        self.share_pending = true;
        self.native_dialog_in(
            async move {
                services
                    .runtime
                    .spawn_blocking(move || share::Selection::prepare(files))
                    .await
                    .map_err(|error| AppError::internal(error.to_string()))?
            },
            window,
            cx,
            move |this, prepared, window, cx| {
                let selection = match prepared {
                    Ok(selection) => selection,
                    Err(error) => {
                        this.share_pending = false;
                        this.error = Some(crate::i18n::display_error(error));
                        return;
                    }
                };
                let Some(view) = ns_view(window) else {
                    this.share_pending = false;
                    this.error = Some("Native sharing is unavailable".into());
                    return;
                };
                let popup = unsafe {
                    share::popup_for_view(
                        view,
                        selection,
                        (f32::from(anchor.x) as f64, f32::from(anchor.y) as f64),
                    )
                };
                this.native_dialog_in(popup, window, cx, |this, result, _, _| {
                    this.share_pending = false;
                    if let Err(error) = result {
                        this.error = Some(crate::i18n::display_error(error));
                    }
                });
            },
        );
    }
}
