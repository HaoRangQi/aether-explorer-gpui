#![cfg(windows)]
//! Windows 系统服务。UI、任务、历史和业务规则不在此维护。
pub mod appearance;
mod appearance_policy;
pub mod atomic_fs;
pub mod clipboard;
pub mod diagnostics;
pub mod dialogs;
pub mod keychain;
pub mod menu;
pub mod metadata;
pub mod paths;
pub mod permissions;
pub mod preview;
pub mod share;
mod shell;
pub mod smb;
pub mod status_item;
pub mod task_io;
pub mod terminal;
#[cfg(feature = "test-support")]
pub mod test_timing;
pub mod thumbnails;
pub mod trash_service;
pub mod updater;
pub mod volumes;
pub mod watcher;
mod wide;
pub mod window_drag;
pub mod workspace;
pub use atomic_fs::WindowsAtomicFs as NativeAtomicFs;
pub use keychain::WindowsSecretStore as NativeSecretStore;
pub use paths::AppPaths;
pub use trash_service::WindowsTrash as NativeTrash;
fn native_error(error: windows::core::Error) -> aether_core::AppError {
    let io = std::io::Error::from_raw_os_error(error.code().0 & 0xffff);
    aether_core::AppError::from_io(&io, std::path::Path::new("Windows"))
        .with_code(format!("windows.{:08x}", error.code().0))
}
fn io_error(error: std::io::Error, path: &std::path::Path) -> aether_core::AppError {
    aether_core::AppError::from_io(&error, path)
}
fn last_error() -> aether_core::AppError {
    io_error(
        std::io::Error::last_os_error(),
        std::path::Path::new("Windows"),
    )
}
