use aether_core::{AppError, AppErrorKind, ObjectIdentity, Result};
use std::path::{Component, Path, PathBuf, Prefix};
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::{
    SystemServices::FILE_READ_ONLY_VOLUME,
    WindowsProgramming::{DRIVE_CDROM, DRIVE_REMOVABLE},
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
    pub is_external: bool,
    pub can_eject: bool,
    pub mount_source: String,
    pub mount_identity: Option<ObjectIdentity>,
    pub eject_uuid: Option<String>,
}

pub fn drive_root_label(path: &Path) -> Option<String> {
    let mut components = path.components();
    let Some(Component::Prefix(prefix)) = components.next() else {
        return None;
    };
    match (prefix.kind(), components.next(), components.next()) {
        (Prefix::Disk(letter) | Prefix::VerbatimDisk(letter), Some(Component::RootDir), None) => {
            Some(format!("{}:", char::from(letter)))
        }
        _ => None,
    }
}

pub fn list() -> Result<Vec<VolumeInfo>> {
    let drives = unsafe { GetLogicalDrives() };
    if drives == 0 {
        return Err(crate::last_error());
    }
    let mut volumes = Vec::new();
    for index in 0..26 {
        if drives & (1 << index) != 0 {
            let path = PathBuf::from(format!("{}:\\", (b'A' + index) as char));
            // 无介质的读卡器、未连接的映射盘不阻止其他卷显示。
            if let Ok(volume) = storage(&path) {
                volumes.push(volume);
            }
        }
    }
    Ok(volumes)
}
pub fn storage(path: &Path) -> Result<VolumeInfo> {
    let mut root = vec![0u16; 32768];
    if unsafe {
        GetVolumePathNameW(
            crate::wide::wide(path).as_ptr(),
            root.as_mut_ptr(),
            root.len() as u32,
        )
    } == 0
    {
        return Err(crate::last_error());
    }
    let mut filesystem = [0u16; 261];
    let mut flags = 0;
    if unsafe {
        GetVolumeInformationW(
            root.as_ptr(),
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut flags,
            filesystem.as_mut_ptr(),
            filesystem.len() as u32,
        )
    } == 0
    {
        return Err(crate::last_error());
    }
    let (mut available, mut total) = (0, 0);
    if unsafe {
        GetDiskFreeSpaceExW(
            root.as_ptr(),
            &mut available,
            &mut total,
            std::ptr::null_mut(),
        )
    } == 0
    {
        return Err(crate::last_error());
    }
    let drive_type = unsafe { GetDriveTypeW(root.as_ptr()) };
    let path = unsafe { crate::wide::path_from_wide(root.as_ptr()) };
    let system = std::env::var_os("SystemDrive").map(PathBuf::from);
    let name = drive_root_label(&path).unwrap_or_else(|| path.display().to_string());
    Ok(VolumeInfo {
        name,
        filesystem: String::from_utf16_lossy(
            &filesystem[..filesystem
                .iter()
                .position(|c| *c == 0)
                .unwrap_or(filesystem.len())],
        ),
        total_bytes: total,
        available_bytes: available,
        read_only: flags & FILE_READ_ONLY_VOLUME != 0,
        is_root: system.is_some_and(|system| {
            system
                .to_string_lossy()
                .eq_ignore_ascii_case(path.to_string_lossy().trim_end_matches('\\'))
        }),
        is_external: drive_type == DRIVE_REMOVABLE || drive_type == DRIVE_CDROM,
        // 安全移除必须验证设备拓扑；在实现设备级移除前禁用该入口。
        can_eject: false,
        mount_source: path.display().to_string(),
        mount_identity: ObjectIdentity::read_follow(&path).ok(),
        eject_uuid: None,
        path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_drive_roots_but_not_drive_relative_paths_or_unc_shares() {
        for (path, expected) in [(r"C:\", "C:"), ("d:/", "D:"), (r"\\?\F:\", "F:")] {
            assert_eq!(drive_root_label(Path::new(path)).as_deref(), Some(expected));
        }
        for path in ["C:", r"C:\folder", r"\\server\share\", r"\"] {
            assert_eq!(drive_root_label(Path::new(path)), None, "{path}");
        }
    }
}
pub fn eject(path: &Path) -> Result<()> {
    eject_confirmed(&storage(path)?)
}
pub fn eject_confirmed(_expected: &VolumeInfo) -> Result<()> {
    Err(AppError::new(
        AppErrorKind::Unsupported,
        "Use Windows Safely Remove Hardware to eject this volume",
    ))
}
pub fn force_eject_confirmed(_expected: &VolumeInfo) -> Result<()> {
    Err(AppError::new(
        AppErrorKind::Unsupported,
        "Use Windows Safely Remove Hardware to eject this volume",
    ))
}
