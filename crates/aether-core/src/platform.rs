use crate::Result;
use std::{
    ffi::OsStr,
    fs::File,
    path::{Path, PathBuf},
};

pub trait AtomicFs: Send + Sync {
    type Dir: Send + Sync;
    /// Clone the already-opened directory fd. A pathname is not a safe substitute.
    fn clone_dir_file(&self, _directory: &Self::Dir) -> Result<File> {
        Err(crate::AppError::new(
            crate::AppErrorKind::Unsupported,
            "Anchored directory descriptor access is unavailable",
        ))
    }
    /// 向系统服务传递路径期间持有目录句柄；Windows 额外锁定目录位置。
    fn directory_path_guard(&self, directory: &Self::Dir) -> Result<File> {
        self.clone_dir_file(directory)
    }
    /// 只在原目录无法保证系统废纸篓交接安全时，选择同卷的受信暂存根。
    /// 返回 None 沿用原目录；无法安全交接时必须在捕获文件前报错。
    fn trash_stage_parent(&self, _parent: &Self::Dir) -> Result<Option<Self::Dir>> {
        Ok(None)
    }
    fn open_root(&self, path: &Path) -> Result<Self::Dir>;
    fn open_child_no_follow(&self, parent: &Self::Dir, name: &OsStr) -> Result<Self::Dir>;
    fn create_new_file(&self, parent: &Self::Dir, name: &OsStr) -> Result<File>;
    fn create_new_dir(&self, parent: &Self::Dir, name: &OsStr) -> Result<Self::Dir>;
    fn rename_no_replace(
        &self,
        source_parent: &Self::Dir,
        source_name: &OsStr,
        target_parent: &Self::Dir,
        target_name: &OsStr,
    ) -> Result<()>;
    fn create_new_symlink(&self, _parent: &Self::Dir, _name: &OsStr, _target: &Path) -> Result<()> {
        Err(crate::AppError::new(
            crate::AppErrorKind::Unsupported,
            "Symbolic-link creation is unavailable",
        ))
    }
    /// Windows 必须区分文件链接和目录链接，包括目标不存在的链接。
    fn create_new_symlink_with_kind(
        &self,
        parent: &Self::Dir,
        name: &OsStr,
        target: &Path,
        _directory: bool,
    ) -> Result<()> {
        self.create_new_symlink(parent, name, target)
    }
    fn copy_file_metadata(&self, source: &File, destination: &File) -> Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = source
                .metadata()
                .map_err(|e| crate::AppError::from_io(&e, Path::new("source")))?
                .permissions()
                .mode()
                & 0o777;
            destination
                .set_permissions(std::fs::Permissions::from_mode(mode))
                .map_err(|e| crate::AppError::from_io(&e, Path::new("destination")))
        }
        #[cfg(windows)]
        {
            let metadata = source
                .metadata()
                .map_err(|e| crate::AppError::from_io(&e, Path::new("source")))?;
            destination
                .set_permissions(metadata.permissions())
                .map_err(|e| crate::AppError::from_io(&e, Path::new("destination")))
        }
    }
    fn directory_path(&self, _directory: &Self::Dir) -> Result<PathBuf> {
        Err(crate::AppError::new(
            crate::AppErrorKind::Unsupported,
            "Anchored directory paths are unavailable",
        ))
    }
    fn identity_at(&self, parent: &Self::Dir, name: &OsStr) -> Result<crate::ObjectIdentity> {
        crate::fs::anchored::AnchoredDir(self.clone_dir_file(parent)?).identity_at(name)
    }
    fn copy_directory_metadata(&self, _source: &File, _destination: &Self::Dir) -> Result<()> {
        Err(crate::AppError::new(
            crate::AppErrorKind::Unsupported,
            "Anchored directory metadata copying is unavailable",
        ))
    }
}
#[derive(Clone, Debug)]
pub struct TrashReceipt {
    pub original: PathBuf,
    /// 系统返回的实际废纸篓项目的 file URL；只有验证身份后才可用来恢复。
    pub restore_token: Option<String>,
}
pub trait TrashService: Send + Sync {
    fn trash(&self, path: &Path) -> Result<TrashReceipt>;
    /// 平台若需将已捕获对象交给路径接口，可在受信目录内核对同一份身份。
    fn trash_verified(
        &self,
        path: &Path,
        _expected: &crate::ObjectIdentity,
    ) -> Result<TrashReceipt> {
        self.trash(path)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferIntent {
    Copy,
    Cut,
}
#[derive(Clone, Debug)]
pub struct ClipboardSnapshot {
    pub paths: Vec<PathBuf>,
    pub intent: TransferIntent,
    pub change_count: i64,
    pub internal_token: Option<String>,
}
