use aether_core::{
    AppError, AppErrorKind, Result,
    platform::{TrashReceipt, TrashService},
};
use std::path::Path;

#[derive(Clone, Copy, Debug, Default)]
pub struct MacTrash;

impl TrashService for MacTrash {
    fn trash(&self, path: &Path) -> Result<TrashReceipt> {
        std::fs::symlink_metadata(path).map_err(|e| super::io_error(e, path))?;
        trash::delete(path).map_err(|error| {
            let detail = error.to_string();
            let kind = if detail.contains("permitted") || detail.contains("Permission") {
                AppErrorKind::PermissionDenied
            } else {
                AppErrorKind::TrashUnsupported
            };
            AppError::new(kind, detail)
        })?;
        // trash's macOS backend does not return a reliable Finder restore ID.
        Ok(TrashReceipt {
            original: path.to_owned(),
            restore_token: None,
        })
    }
}
