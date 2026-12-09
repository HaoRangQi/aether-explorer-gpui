//! 共享 UI 唯一的平台入口；系统依赖只在对应目标编译。
#[cfg(all(target_os = "macos", feature = "test-support"))]
pub use aether_platform_macos::test_timing;
#[cfg(target_os = "macos")]
pub use aether_platform_macos::{
    AppPaths, MacAtomicFs as NativeAtomicFs, MacSecretStore as NativeSecretStore,
    MacTrash as NativeTrash, appearance, clipboard, diagnostics, dialogs, finder_services, menu,
    metadata, paths, permissions, share, smb, status_item, task_io, terminal, thumbnails, updater,
    volumes, watcher, window_drag, workspace,
};
#[cfg(target_os = "macos")]
pub mod preview {
    pub use aether_platform_macos::preview::*;
    pub const fn supports_embedded() -> bool {
        true
    }
}
#[cfg(windows)]
pub use aether_platform_windows::*;
#[cfg(not(any(target_os = "macos", windows)))]
compile_error!("Aether currently supports macOS and Windows");
