//! 保留 Unix 的存储格式，Windows 使用无损 UTF-16LE。
use crate::{AppError, AppErrorKind, Result};
use std::{ffi::OsStr, path::PathBuf};

#[cfg(unix)]
pub const PATH_PLATFORM: &str = "macos";
#[cfg(windows)]
pub const PATH_PLATFORM: &str = "windows";

pub fn path_bytes(value: &OsStr) -> Vec<u8> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        value.as_bytes().to_vec()
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        value.encode_wide().flat_map(u16::to_le_bytes).collect()
    }
}

pub fn path_from_bytes(bytes: Vec<u8>) -> Result<PathBuf> {
    let invalid = || {
        AppError::new(
            AppErrorKind::InvalidPath,
            "Invalid path encoding or NUL in path",
        )
    };
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        if bytes.contains(&0) {
            return Err(invalid());
        }
        Ok(std::ffi::OsString::from_vec(bytes).into())
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        if !bytes.len().is_multiple_of(2) {
            return Err(invalid());
        }
        let units: Vec<_> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .collect();
        if units.contains(&0) {
            return Err(invalid());
        }
        Ok(std::ffi::OsString::from_wide(&units).into())
    }
}

pub fn has_nul(value: &OsStr) -> bool {
    value.as_encoded_bytes().contains(&0)
}

#[cfg(unix)]
pub fn allocated_bytes(metadata: &std::fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    metadata.blocks().saturating_mul(512)
}

pub(crate) fn allocated_bytes_at(
    path: &std::path::Path,
    metadata: &std::fs::Metadata,
) -> Result<u64> {
    #[cfg(unix)]
    {
        let _ = path;
        Ok(allocated_bytes(metadata))
    }
    #[cfg(windows)]
    {
        let _ = metadata;
        let file = crate::fs::windows::open_object(path, false)?;
        crate::fs::windows::allocated_bytes(&file)
    }
}

pub(crate) fn symlink_is_directory(file: Option<&std::fs::File>) -> Result<bool> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileTypeExt;
        let file = file.ok_or_else(|| AppError::internal("Source link handle is unavailable"))?;
        file.metadata()
            .map(|metadata| metadata.file_type().is_symlink_dir())
            .map_err(|error| AppError::from_io(&error, std::path::Path::new("source link")))
    }
    #[cfg(unix)]
    {
        let _ = file;
        Ok(false)
    }
}

pub fn private_options() -> std::fs::OpenOptions {
    let options = std::fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut options = options;
        options.mode(0o600);
        options
    }
    #[cfg(not(unix))]
    options
}
