//! Layout probes are inert in production. The feature-gated runner sends real
//! pointer/key events through the same GPUI dispatch path as native input.
use gpui_kit::*;

#[cfg(all(feature = "visual-test", target_os = "macos"))]
mod display;

#[cfg(all(feature = "visual-test", target_os = "macos"))]
pub(crate) use display::open_window;
#[cfg(not(all(feature = "visual-test", target_os = "macos")))]
pub(crate) use gpui_kit::open_window;

pub(crate) fn pinned_display() -> bool {
    cfg!(all(feature = "visual-test", target_os = "macos"))
        && std::env::var_os("AETHER_UI_DISPLAY").is_some()
}

#[cfg(feature = "visual-test")]
pub(crate) fn offscreen_materials() -> bool {
    pinned_display()
        && std::env::var("AETHER_UI_SCENARIO").as_deref() == Ok("materials-offscreen")
        && std::env::var("AETHER_UI_WINDOW_MODE").as_deref() == Ok("direct-dispatch")
        && is_running_smoke()
}

pub fn is_running_smoke() -> bool {
    #[cfg(target_os = "macos")]
    {
        let direct = pinned_display()
            && std::env::var("AETHER_UI_WINDOW_MODE").as_deref() == Ok("direct-dispatch");
        if direct && std::env::args_os().any(|arg| arg == "--capture") {
            return true;
        }
        if direct
            && std::env::args_os().any(|arg| arg == "--ui-smoke")
            && std::env::var("AETHER_UI_SCENARIO").is_ok_and(|name| {
                name.starts_with("plugin-")
                    || matches!(
                        name.as_str(),
                        "settings-search"
                            | "permanent-delete"
                            | "list-columns"
                            | "list-columns-reload"
                            | "workspace-soak"
                            | "pinyin-typeahead"
                            | "permission-onboarding"
                            | "permission-onboarding-reload"
                    )
            })
        {
            return true;
        }
        cfg!(feature = "visual-test")
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("plugin-ai-codec")
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("surface-services")
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("toolbar-layout" | "toolbar-layout-reload" | "plugin-rows-reload" | "plugin-bulk" | "plugin-bulk-reload"))
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(),Ok("plugin-rows"|"plugin-archive"|"plugin-archive-reload"|"plugin-platform-lifecycle"|"plugin-platform-reload"|"plugin-metadata"|"plugin-recovery"|"plugin-themes"|"plugin-themes-reload"|"plugin-materials"|"plugin-materials-reload"|"plugin-official"))
            && std::env::args_os().any(|argument| argument == "--ui-smoke")
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("duplicate-tab")
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("liquid-glass-port")
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("folder-size")
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("workspace-soak")
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("workspace-motion")
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("diagnostics" | "diagnostics-reload" | "diagnostics-seen"))
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("window-layout" | "window-layout-reload"))
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("appearance-transparency")
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("wallpaper-panel" | "finder-material"))
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("settings-search")
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("settings-maintenance")
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("native-menu-actions")
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("feedback-polish")
            // 焦点离开通知依赖真实活动窗口；隐藏窗口会抹去两侧焦点路径。
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("pinyin-typeahead")
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("chinese-elegance-v2" | "chinese-elegance-v2-reload"))
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("theme-bindings" | "theme-bindings-reload"))
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("language-update")
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("settings-position" | "settings-advanced-collapse" | "settings-position-palettes"))
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("wallpaper-toggle" | "wallpaper-toggle-reload"))
            && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("appearance-color-editor")
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("ai-settings" | "ai-settings-reload"))
            // This scenario exercises the production AppKit tracking and hit-test path.
            && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("single-tab-native" | "native-menus" | "native-experience" | "dialog-history" | "permanent-delete" | "home" | "grid-media" | "preview" | "list-columns" | "list-columns-reload" | "settings-density" | "global-types" | "directory-responsiveness" | "closed-tabs" | "native-share" | "md3-settings" | "settings-controls" | "settings-customization" | "settings-customization-reload" | "settings-navigation-reorder" | "terminal-scripts" | "terminal-scripts-reload" | "permission-onboarding" | "permission-onboarding-reload"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

#[cfg(feature = "visual-test")]
pub(crate) async fn settle_capture(
    handle: AnyWindowHandle,
    entity: &Entity<crate::app::Explorer>,
    cx: &mut AsyncApp,
) -> anyhow::Result<()> {
    use std::time::Duration;

    let settle = Duration::from_millis(400);
    #[cfg(not(target_os = "macos"))]
    let _ = (handle, entity);
    #[cfg(target_os = "macos")]
    if is_running_smoke() {
        use crate::state::{LoadState, Page};
        // 隐藏窗口没有系统帧回调。绘制会触发可见项的下一批缩略图请求。
        let started = std::time::Instant::now();
        let mut idle_frames = 0;
        loop {
            runner::draw(handle, cx)?;
            let busy = entity.read_with(cx, |this, _| {
                let tab = this.tab();
                this.page == Page::Files
                    && (this.assets.has_pending_thumbnails()
                        || tab.visible_browsers().iter().any(|&browser| {
                            tab.panes[tab.pane_for_browser(browser)].loading == LoadState::Loading
                        }))
            });
            // 缩略图写入缓存后，GPUI 还需异步解码，再绘制到网格。
            idle_frames = if busy { 0 } else { idle_frames + 1 };
            if idle_frames >= 3 && started.elapsed() >= settle {
                // 壁纸解码和 Wasm 服务启动独立于文件缩略图。仅材质验收要求拿到当前帧。
                if offscreen_materials() {
                    runner::settle_materials(handle, entity, cx).await?;
                }
                return Ok(());
            }
            anyhow::ensure!(
                started.elapsed() < Duration::from_secs(6),
                "timed out waiting for visible folders and thumbnails"
            );
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
        }
    }
    cx.background_executor().timer(settle).await;
    #[cfg(target_os = "macos")]
    {
        // 可见窗口的首帧折射异步生成；已确定回退的状态也应该能截图。
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while entity.read_with(cx, |this, _| {
            this.page == crate::state::Page::Files
                && this.glass_decision().reason == Some(crate::views::glass::GlassReason::Loading)
        }) {
            anyhow::ensure!(std::time::Instant::now() < deadline, "glass still loading");
            cx.background_executor()
                .timer(Duration::from_millis(32))
                .await;
        }
    }
    Ok(())
}

pub(crate) fn allow_permission_notice() -> bool {
    !is_running_smoke()
        || matches!(
            std::env::var("AETHER_UI_SCENARIO").as_deref(),
            Ok("permission-onboarding" | "permission-onboarding-reload")
        )
}

#[cfg(any(test, all(feature = "visual-test", target_os = "macos")))]
pub(crate) fn is_inactive_pinyin_direct_dispatch(
    scenario: Option<&str>,
    mode: Option<&str>,
) -> bool {
    scenario == Some("pinyin-typeahead") && mode == Some("direct-dispatch")
}

#[cfg(all(feature = "visual-test", target_os = "macos"))]
pub(crate) fn inactive_pinyin_direct_dispatch_enabled() -> bool {
    is_inactive_pinyin_direct_dispatch(
        std::env::var("AETHER_UI_SCENARIO").ok().as_deref(),
        std::env::var("AETHER_UI_WINDOW_MODE").ok().as_deref(),
    )
}

#[cfg(all(feature = "visual-test", target_os = "macos"))]
pub(crate) static HOLD_PREVIEW_SIZE_SCAN: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[cfg(all(feature = "visual-test", target_os = "macos"))]
pub(crate) fn wait_for_preview_size_scan(cancel: &aether_core::CancelToken) {
    while HOLD_PREVIEW_SIZE_SCAN.load(std::sync::atomic::Ordering::Acquire)
        && !cancel.is_cancelled()
    {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

pub fn probe(id: impl Into<ElementId>, element: impl IntoElement) -> AnyElement {
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    {
        Probe {
            id: id.into(),
            element: element.into_any_element(),
        }
        .into_any_element()
    }
    #[cfg(not(all(feature = "visual-test", target_os = "macos")))]
    {
        let _ = id;
        element.into_any_element()
    }
}

#[cfg(all(feature = "visual-test", target_os = "macos"))]
thread_local! {
    static BOUNDS: std::cell::RefCell<std::collections::HashMap<(WindowId, ElementId), Bounds<Pixels>>> = Default::default();
    pub(crate) static SIDEBAR_MOTION: std::cell::RefCell<Vec<(f32, f32)>> = const { std::cell::RefCell::new(Vec::new()) };
    pub(crate) static FAIL_NEXT_TAB_WINDOW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(crate) static SETTINGS_SCROLLS: std::cell::RefCell<std::collections::HashMap<(WindowId, usize), ScrollHandle>> = Default::default();
    pub(crate) static FONT_SCROLLS: std::cell::RefCell<std::collections::HashMap<WindowId, ScrollHandle>> = Default::default();
    pub(crate) static SETTINGS_MOTION: std::cell::RefCell<std::collections::HashMap<WindowId, (usize, f32, f32, bool)>> = Default::default();
}

// 记录的是窗口局部坐标和滚动状态。关闭后不要让测试探针本身污染长跑的内存样本。
#[cfg(all(feature = "visual-test", target_os = "macos"))]
pub(crate) fn release_window(id: WindowId) {
    BOUNDS.with(|all| all.borrow_mut().retain(|(window, _), _| *window != id));
    SETTINGS_SCROLLS.with(|all| all.borrow_mut().retain(|(window, _), _| *window != id));
    FONT_SCROLLS.with(|all| {
        all.borrow_mut().remove(&id);
    });
    SETTINGS_MOTION.with(|all| {
        all.borrow_mut().remove(&id);
    });
}

#[cfg(all(feature = "visual-test", target_os = "macos"))]
struct Probe {
    id: ElementId,
    element: AnyElement,
}

#[cfg(all(feature = "visual-test", target_os = "macos"))]
impl Element for Probe {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.element.request_layout(window, cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        BOUNDS.with(|all| {
            all.borrow_mut().insert(
                (window.window_handle().window_id(), self.id.clone()),
                bounds,
            );
        });
        self.element.prepaint(window, cx);
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.paint(window, cx);
    }
}

// The current interactive runner drives AppKit-native menus, dialogs and input.
// Keep its full suite on macOS; Windows has an explicit unsupported runner so a
// requested smoke run fails rather than reporting a false pass.
#[cfg(all(feature = "visual-test", target_os = "macos"))]
pub mod runner;
#[cfg(all(feature = "visual-test", windows))]
#[path = "ui_test/runner_windows.rs"]
pub mod runner;

#[cfg(all(feature = "visual-test", target_os = "macos"))]
pub(crate) mod responsiveness;

#[cfg(all(feature = "ui-profiler", target_os = "macos"))]
pub(crate) mod phase_timing;

#[cfg(test)]
mod tests {
    use super::is_inactive_pinyin_direct_dispatch;

    #[test]
    fn inactive_window_dispatch_is_explicit_and_scoped_to_pinyin() {
        assert!(is_inactive_pinyin_direct_dispatch(
            Some("pinyin-typeahead"),
            Some("direct-dispatch")
        ));
        assert!(!is_inactive_pinyin_direct_dispatch(
            Some("pinyin-typeahead"),
            Some("native")
        ));
        assert!(!is_inactive_pinyin_direct_dispatch(
            Some("vertical-tabs"),
            Some("direct-dispatch")
        ));
    }
}
