//! macOS services. AppKit and native preview objects stay on the main thread;
//! filesystem, Keychain, HTTP, and process services can run on worker threads.
pub mod appearance;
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
#[cfg(feature = "test-support")]
pub mod graphics_probe;
pub mod smb;
pub mod status_item;
pub mod terminal;
#[cfg(feature = "test-support")]
pub mod test_timing;
pub mod thumbnails;
pub mod trash_service;
pub mod updater;
pub mod volumes;
pub mod watcher;
pub mod window_drag;
pub mod workspace;

pub use atomic_fs::MacAtomicFs;
pub use keychain::MacSecretStore;
pub use paths::AppPaths;
pub use trash_service::MacTrash;

pub(crate) fn main_thread() -> aether_core::Result<objc2::MainThreadMarker> {
    objc2::MainThreadMarker::new().ok_or_else(|| {
        aether_core::AppError::new(
            aether_core::AppErrorKind::Internal,
            "AppKit service requires the main thread",
        )
    })
}

pub(crate) fn io_error(error: std::io::Error, path: &std::path::Path) -> aether_core::AppError {
    aether_core::AppError::from_io(&error, path)
}
