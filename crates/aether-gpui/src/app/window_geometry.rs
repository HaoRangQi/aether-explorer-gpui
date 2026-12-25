use super::*;

pub(super) fn enabled() -> bool {
    cfg!(target_os = "macos")
        && (!cfg!(feature = "visual-test")
            || !std::env::args_os().any(|arg| arg == "--ui-smoke")
            || matches!(
                std::env::var("AETHER_UI_SCENARIO").as_deref(),
                Ok("window-layout" | "window-layout-reload")
            ))
}

pub(super) fn restore(settings: &Settings, cx: &App) -> Option<Bounds<Pixels>> {
    fit(
        settings.window_bounds()?,
        cx.primary_display()?.visible_bounds(),
    )
}

// GPUI 的 macOS 窗口坐标相对屏幕左上角；不能把已经拔掉的屏幕当作可见区域。
fn fit((x, y, w, h): (f32, f32, f32, f32), visible: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    if ![x, y, w, h].into_iter().all(f32::is_finite) || w < 900. || h < 600. {
        return None;
    }
    let width = px(w).min(visible.size.width).max(px(900.));
    let height = px(h).min(visible.size.height).max(px(600.));
    let left = px(x).min(visible.right() - width).max(visible.left());
    let top = px(y).min(visible.bottom() - height).max(visible.top());
    Some(Bounds::new(point(left, top), size(width, height)))
}

impl Explorer {
    pub(super) fn observe_geometry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !enabled() {
            return;
        }
        self.subscriptions
            .push(cx.observe_window_bounds(window, |this, window, cx| {
                if !window.is_window_active() {
                    return;
                }
                this.geometry_save = None;
                let WindowBounds::Windowed(bounds) = window.window_bounds() else {
                    return;
                };
                let rect = (
                    f32::from(bounds.left()),
                    f32::from(bounds.top()),
                    f32::from(bounds.size.width),
                    f32::from(bounds.size.height),
                );
                if rect.2 < 900. || rect.3 < 600. {
                    return;
                }
                // 只写入拖动稳定后的最后一次位置，沿用现有设置的版本检查和窗口同步。
                this.geometry_save = Some(cx.spawn(async move |entity, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(350))
                        .await;
                    let _ = entity.update(cx, |this, cx| this.save_geometry(rect, cx));
                }));
            }));
    }

    fn save_geometry(&mut self, rect: (f32, f32, f32, f32), cx: &mut Context<Self>) {
        if !self.settings_loaded
            || self.ai_settings.pending.is_some()
            || self.settings.window_bounds() == Some(rect)
        {
            return;
        }
        let (x, y, width, height) = rect;
        let value = serde_json::json!({"x": x, "y": y, "width": width, "height": height});
        self.set_setting("windowBounds", value, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn restore_uses_logical_bounds_and_keeps_the_title_bar_reachable() {
        let area = Bounds::new(point(px(0.), px(32.)), size(px(1280.), px(800.)));
        assert_eq!(
            fit((98., 93., 1100., 700.), area).unwrap().origin,
            point(px(98.), px(93.))
        );
        assert_eq!(fit((3000., -500., 1600., 1000.), area), Some(area));
        assert!(fit((f32::NAN, 1., 1100., 700.), area).is_none());
        assert!(fit((12., 0., 700., 500.), area).is_none());
    }
}
