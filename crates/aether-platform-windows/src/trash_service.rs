use aether_core::{
    AppError, AppErrorKind, Result,
    platform::{TrashReceipt, TrashService},
};
use std::path::Path;
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowsTrash;
impl TrashService for WindowsTrash {
    fn trash(&self, path: &Path) -> Result<TrashReceipt> {
        // 只调用系统回收站；失败时绝不回退为永久删除。
        trash::delete(path)
            .map_err(|e| AppError::new(AppErrorKind::TrashUnsupported, e.to_string()).at(path))?;
        Ok(TrashReceipt {
            original: path.into(),
            restore_token: None,
        })
    }
}
