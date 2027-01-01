use aether_core::{AppError, AppErrorKind, ObjectIdentity, Result};
use std::path::{Component, Path, PathBuf, Prefix};
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::{
    SystemServices::FILE_READ_ONLY_VOLUME,
    WindowsProgramming::{DRIVE_CDROM, DRIVE_FIXED, DRIVE_REMOVABLE},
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

/// 仅做语法筛选；绘制时不能探测卷，更不能访问 UNC 共享。
pub fn is_drive_path(path: &Path) -> bool {
    let mut parts = path.components();
    matches!((parts.next(), parts.next()), (Some(Component::Prefix(prefix)), Some(Component::RootDir))
        if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
}

fn ordinary_attributes(attributes: u32) -> bool {
    const EXCLUDED: u32 = FILE_ATTRIBUTE_REPARSE_POINT
        | FILE_ATTRIBUTE_OFFLINE
        | FILE_ATTRIBUTE_RECALL_ON_OPEN
        | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS
        | FILE_ATTRIBUTE_UNPINNED
        | FILE_ATTRIBUTE_PINNED;
    attributes & (FILE_ATTRIBUTE_DIRECTORY | EXCLUDED) == FILE_ATTRIBUTE_DIRECTORY
}

fn inspect_folder(folder: &Path) -> bool {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    // 枚举精确名称而不是打开目录，先读取占位属性，同时识别回收站的 8.3 别名。
    let mut entry = WIN32_FIND_DATAW::default();
    let search = unsafe { FindFirstFileW(crate::wide::wide(folder).as_ptr(), &mut entry) };
    if search == INVALID_HANDLE_VALUE {
        return false;
    }
    unsafe { FindClose(search) };
    let Some(end) = entry.cFileName.iter().position(|c| *c == 0) else {
        return false;
    };
    ordinary_attributes(entry.dwFileAttributes)
        && !recycle_bin(&OsString::from_wide(&entry.cFileName[..end]))
}

fn recycle_bin(name: &std::ffi::OsStr) -> bool {
    ["$Recycle.Bin", "Recycler", "Recycled"]
        .iter()
        .any(|bin| name.eq_ignore_ascii_case(std::ffi::OsStr::new(bin)))
}

fn plain_components(path: &Path, mut inspect: impl FnMut(&Path) -> bool) -> bool {
    let mut current = PathBuf::new();
    for part in path.components() {
        current.push(part);
        match part {
            Component::Prefix(_) | Component::RootDir => continue,
            Component::Normal(name)
                if aether_core::validate_child_name(name).is_ok()
                    && !recycle_bin(name)
                    && inspect(&current) => {}
            _ => return false,
        }
    }
    true
}

/// 仅在后台逐级检查。遇到重解析点、不可确认的卷或目录时，不再探测其后代。
pub fn plain_local_folder(path: &Path) -> bool {
    if !is_drive_path(path) {
        return false;
    }
    let root: PathBuf = path.components().take(2).collect();
    let root = crate::wide::wide(root);
    let mut volume = [0u16; 64];
    // 盘符也可能是映射盘或替代目录；仅接受系统识别为固定卷挂载点的根。
    if unsafe { GetDriveTypeW(root.as_ptr()) } != DRIVE_FIXED
        || unsafe {
            GetVolumeNameForVolumeMountPointW(
                root.as_ptr(),
                volume.as_mut_ptr(),
                volume.len() as u32,
            )
        } == 0
        || !ordinary_attributes(unsafe { GetFileAttributesW(root.as_ptr()) })
    {
        return false;
    }
    plain_components(path, inspect_folder)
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

pub fn eject(path: &Path) -> Result<()> {
    eject_confirmed(&storage(path)?)
}
pub fn eject_confirmed(_expected: &VolumeInfo) -> Result<()> {
    Err(AppError::new(
        AppErrorKind::Unsupported,
        "Use Windows Safely Remove Hardware to eject this volume",
    ))
}
pub fn can_force_eject(_volume: &VolumeInfo) -> bool {
    false
}
pub fn force_eject_confirmed(_expected: &VolumeInfo) -> Result<()> {
    Err(AppError::new(
        AppErrorKind::Unsupported,
        "Use Windows Safely Remove Hardware to eject this volume",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_accepts_an_ordinary_local_directory_but_not_a_file_or_recycle_bin() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("合同").join("归档");
        std::fs::create_dir_all(&folder).unwrap();
        assert!(plain_local_folder(&folder));
        let file = folder.join("notes.txt");
        std::fs::write(&file, "notes").unwrap();
        assert!(!plain_local_folder(&file));
        let bin = tmp.path().join("$Recycle.Bin").join("nested");
        std::fs::create_dir_all(&bin).unwrap();
        assert!(!plain_local_folder(&bin));
    }

    #[test]
    fn tree_rejects_non_drive_paths_without_probing_shares() {
        for path in [
            r"C:",
            r"D:folder",
            r"\folder",
            r"\\nas\home",
            r"\\?\UNC\nas\home",
            r"\\.\C:\folder",
        ] {
            assert!(!is_drive_path(Path::new(path)), "{path}");
            assert!(!plain_local_folder(Path::new(path)), "{path}");
        }
        for path in [r"D:\", r"C:\folder", r"\\?\D:\folder"] {
            assert!(is_drive_path(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn tree_rejects_placeholders_and_stops_before_descending_into_a_link() {
        assert!(ordinary_attributes(
            FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_HIDDEN
        ));
        for flag in [
            FILE_ATTRIBUTE_REPARSE_POINT,
            FILE_ATTRIBUTE_OFFLINE,
            FILE_ATTRIBUTE_RECALL_ON_OPEN,
            FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS,
            FILE_ATTRIBUTE_UNPINNED,
            FILE_ATTRIBUTE_PINNED,
            INVALID_FILE_ATTRIBUTES,
        ] {
            assert!(!ordinary_attributes(FILE_ATTRIBUTE_DIRECTORY | flag));
        }
        let mut visited = Vec::new();
        assert!(!plain_components(Path::new(r"C:\docs\link\nested"), |p| {
            visited.push(p.to_owned());
            !p.ends_with("link")
        }));
        assert_eq!(visited, [Path::new(r"C:\docs"), Path::new(r"C:\docs\link")]);
        for path in [
            r"C:\$RECYCLE.bin\sid",
            r"D:\RECYCLER\item",
            r"D:\Recycled",
            r"C:\..\dir",
            r"C:\*",
            r"C:\folder:stream",
        ] {
            assert!(!plain_components(Path::new(path), |_| panic!(
                "unexpected probe: {path}"
            )));
        }
    }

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
