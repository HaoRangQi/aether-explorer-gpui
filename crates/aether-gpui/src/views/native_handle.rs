//! 原生句柄只在这里从 GPUI 转换；系统解释由平台 crate 负责。
use gpui_kit::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
pub(crate) fn view(window: &Window) -> Option<*mut std::ffi::c_void> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        #[cfg(target_os = "macos")]
        RawWindowHandle::AppKit(handle) => Some(handle.ns_view.as_ptr()),
        #[cfg(windows)]
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as *mut std::ffi::c_void),
        _ => None,
    }
}
