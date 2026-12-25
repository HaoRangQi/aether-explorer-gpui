use aether_core::{
    AppError, AppErrorKind, FileKind, ObjectIdentity, Result,
    platform::{AtomicFs, TrashReceipt, TrashService},
};
use objc2_foundation::NSFileManager;
use std::path::Path;

mod namespace;
pub(crate) use namespace::staging_parent;

#[derive(Clone, Copy, Debug, Default)]
pub struct MacTrash;

impl TrashService for MacTrash {
    fn trash(&self, path: &Path) -> Result<TrashReceipt> {
        self.trash_verified(path, &ObjectIdentity::read(path)?)
    }

    fn trash_verified(&self, path: &Path, expected: &ObjectIdentity) -> Result<TrashReceipt> {
        // 只允许受信的目录链进入按路径工作的系统接口，末端链接本身才是操作对象。
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Invalid Trash path",
            ));
        };
        let dir = namespace::trusted_directory(parent)?;
        if crate::MacAtomicFs.identity_at(&dir, name)? != *expected {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Trash item changed since capture",
            )
            .at(path));
        }
        let mut destination = None;
        let source =
            super::workspace::file_url_with_directory(path, expected.kind == FileKind::Directory)?;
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
