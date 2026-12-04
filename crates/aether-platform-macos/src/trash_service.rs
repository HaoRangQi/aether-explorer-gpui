use aether_core::{
    AppError, AppErrorKind, Result,
    platform::{TrashReceipt, TrashService},
};
use objc2_foundation::NSFileManager;
use std::path::Path;

#[derive(Clone, Copy, Debug, Default)]
pub struct MacTrash;

impl TrashService for MacTrash {
    fn trash(&self, path: &Path) -> Result<TrashReceipt> {
        std::fs::symlink_metadata(path).map_err(|e| super::io_error(e, path))?;
        let mut destination = None;
        let source = super::workspace::file_url(path)?;
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&source, Some(&mut destination))
            .map_err(|error| {
                let kind = match error.code() {
                    257 | 513 => AppErrorKind::PermissionDenied,
                    640 => AppErrorKind::DiskFull,
                    _ => AppErrorKind::TrashUnsupported,
                };
                AppError::new(kind, error.localizedDescription().to_string()).at(path)
            })?;
        Ok(TrashReceipt {
            original: path.to_owned(),
            restore_token: destination
                .and_then(|url| url.absoluteString().map(|url| url.to_string())),
        })
    }
}
