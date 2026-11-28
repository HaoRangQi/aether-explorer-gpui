use aether_core::{AppError, AppErrorKind, Result};
use std::{
    ffi::{CStr, CString, OsStr},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug)]
pub struct VolumeInfo {
    pub name: String,
    pub path: PathBuf,
    pub filesystem: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub read_only: bool,
    pub is_root: bool,
}

fn from_stat(stat: &libc::statfs) -> VolumeInfo {
    let bytes = unsafe { CStr::from_ptr(stat.f_mntonname.as_ptr()) }.to_bytes();
    let path = PathBuf::from(OsStr::from_bytes(bytes));
    let is_root = path == Path::new("/");
    VolumeInfo {
        name: if is_root {
            "Macintosh HD".into()
        } else {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        },
        path,
        filesystem: unsafe { CStr::from_ptr(stat.f_fstypename.as_ptr()) }
            .to_string_lossy()
            .into_owned(),
        total_bytes: stat.f_blocks.saturating_mul(stat.f_bsize as u64),
        available_bytes: stat.f_bavail.saturating_mul(stat.f_bsize as u64),
        read_only: stat.f_flags & libc::MNT_RDONLY as u32 != 0,
        is_root,
    }
}

pub fn list() -> Result<Vec<VolumeInfo>> {
    let mut pointer = std::ptr::null_mut();
    let count = unsafe { libc::getmntinfo(&mut pointer, libc::MNT_NOWAIT) };
    if count <= 0 {
        return Err(super::io_error(
            std::io::Error::last_os_error(),
            Path::new("/"),
        ));
    }
    let mut output: Vec<_> = unsafe { std::slice::from_raw_parts(pointer, count as usize) }
        .iter()
        .map(from_stat)
        .filter(|v| v.is_root || v.path.starts_with("/Volumes"))
        .collect();
    // The writable Data mount reports the system volume group's usable space.
    if let Ok(data) = storage(Path::new("/System/Volumes/Data"))
        && let Some(root) = output.iter_mut().find(|v| v.is_root)
    {
        root.total_bytes = data.total_bytes;
        root.available_bytes = data.available_bytes;
        root.read_only = false;
    }
    output.sort_by(|a, b| b.is_root.cmp(&a.is_root).then_with(|| a.name.cmp(&b.name)));
    Ok(output)
}
pub fn storage(path: &Path) -> Result<VolumeInfo> {
    let raw = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "NUL in path"))?;
    let mut stat = std::mem::MaybeUninit::uninit();
    if unsafe { libc::statfs(raw.as_ptr(), stat.as_mut_ptr()) } < 0 {
        return Err(super::io_error(std::io::Error::last_os_error(), path));
    }
    Ok(from_stat(&unsafe { stat.assume_init() }))
}
pub fn eject(path: &Path) -> Result<()> {
    if !path.starts_with("/Volumes")
        || path == Path::new("/Volumes")
        || !list()?.iter().any(|v| v.path == path && !v.is_root)
    {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "Select a mounted external volume",
        ));
    }
    let mut command = Command::new("/usr/sbin/diskutil");
    command.arg("eject").arg(path);
    super::workspace::run(command)
}
