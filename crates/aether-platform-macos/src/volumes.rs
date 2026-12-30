use aether_core::{AppError, AppErrorKind, ObjectIdentity, Result};
use objc2_foundation::{
    NSArray, NSNumber, NSURLResourceKey, NSURLVolumeIsBrowsableKey, NSURLVolumeIsEjectableKey,
    NSURLVolumeIsInternalKey, NSURLVolumeIsLocalKey, NSURLVolumeIsRemovableKey,
    NSURLVolumeIsRootFileSystemKey,
};
mod device;
mod recovery;
pub use recovery::{can_force_eject, force_eject_confirmed};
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
    pub is_external: bool,
    pub can_eject: bool,
    pub mount_source: String,
    pub mount_identity: Option<ObjectIdentity>,
    pub eject_uuid: Option<String>,
}

fn from_stat(stat: &libc::statfs) -> VolumeInfo {
    let bytes = unsafe { CStr::from_ptr(stat.f_mntonname.as_ptr()) }.to_bytes();
    let path = PathBuf::from(OsStr::from_bytes(bytes));
    let is_root = path == Path::new("/");
    let mount_identity = ObjectIdentity::read(&path).ok();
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
        is_external: false,
        can_eject: false,
        mount_source: unsafe { CStr::from_ptr(stat.f_mntfromname.as_ptr()) }
            .to_string_lossy()
            .into_owned(),
        mount_identity,
        eject_uuid: None,
    }
}

pub fn list() -> Result<Vec<VolumeInfo>> {
    // 后台线程会复用，Foundation 产生的临时 URL 与属性缓存须在每次任务结束时释放。
    objc2::rc::autoreleasepool(|_| list_volumes())
}

fn mount_snapshot() -> Result<Vec<libc::statfs>> {
    // getmntinfo 的进程共享缓冲区可能在另一个窗口枚举时失效。这里由调用方持有整份快照。
    let failure = || super::io_error(std::io::Error::last_os_error(), Path::new("/"));
    let count = unsafe { libc::getfsstat(std::ptr::null_mut(), 0, libc::MNT_NOWAIT) };
    if count <= 0 {
        return Err(failure());
    }
    let mut capacity = count as usize + 8;
    for _ in 0..4 {
        let bytes = i32::try_from(capacity * std::mem::size_of::<libc::statfs>())
            .map_err(|_| AppError::new(AppErrorKind::ResourceLimit, "Mount table is too large"))?;
        // Darwin 的 statfs 仅包含整数和定长数组，写入前初始化全部字段。
        let mut stats = vec![unsafe { std::mem::zeroed::<libc::statfs>() }; capacity];
        let read = unsafe { libc::getfsstat(stats.as_mut_ptr(), bytes, libc::MNT_NOWAIT) };
        if read <= 0 {
            return Err(failure());
        }
        if (read as usize) < capacity {
            stats.truncate(read as usize);
            return Ok(stats);
        }
        // 两次调用间可能新挂载了卷；填满时不能把被截断的列表交给弹出校验。
        capacity *= 2;
    }
    Err(AppError::new(
        AppErrorKind::Busy,
        "Mount table is changing; try again",
    ))
}

fn list_volumes() -> Result<Vec<VolumeInfo>> {
    let mut output: Vec<_> = mount_snapshot()?
        .iter()
        .filter_map(|stat| {
            let mut volume = from_stat(stat);
            if !volume.is_root && !volume.path.starts_with("/Volumes") {
                return None;
            }
            let flags = resource_flags(&volume.path);
            let snapshot = stat.f_flags & libc::MNT_SNAPSHOT as u32 != 0;
            let candidate = !snapshot && eject_candidate(&volume, flags);
            let device = (flags.internal == Some(false) || candidate)
                .then(|| device::describe(&volume.path))
                .flatten()
                .unwrap_or_default();
            volume.is_external = is_external(&volume, flags, device.protocol.as_deref(), snapshot);
            if candidate {
                if flags.local == Some(true) {
                    volume.eject_uuid = device.uuid;
                }
                // 映像可能缺少内外总线标记。仅明确可弹出的磁盘映像可用此例外，
                // 不计入物理外盘，确认时另行核对系统挂载表。
                volume.can_eject = flags.internal == Some(false)
                    || (device.ejectable_image && recovery::has_device_identity(&volume));
            }
            Some(volume)
        })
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
    let volume = list()?
        .into_iter()
        .find(|volume| volume.path == path)
        .ok_or_else(|| {
            AppError::new(
                AppErrorKind::InvalidPath,
                "Select a mounted external volume",
            )
        })?;
    eject_confirmed(&volume)
}

/// 弹出前复查确认框中展示的挂载对象，避免同路径换盘后操作错误的卷。
pub fn eject_confirmed(expected: &VolumeInfo) -> Result<()> {
    #[cfg(feature = "test-support")]
    if let Some(result) = testing::capture(expected) {
        return result;
    }
    let current = list()?;
    validate_eject(expected, &current)?;
    if !expected.is_external
        && expected.eject_uuid.is_some()
        && resource_flags(&expected.path).internal.is_none()
    {
        recovery::validate_image_mount(expected)?;
    }
    let mut command = Command::new("/usr/sbin/diskutil");
    command.arg("eject").arg(&expected.path);
    super::workspace::run(command)
}

#[derive(Clone, Copy, Default)]
struct VolumeFlags {
    internal: Option<bool>,
    root: Option<bool>,
    ejectable: Option<bool>,
    removable: Option<bool>,
    local: Option<bool>,
    browsable: Option<bool>,
}

/// 只供后台展开资格检查；文件包、云端占位符和外接卷保留原来的打开方式。
pub fn plain_local_folder(path: &Path) -> bool {
    // 后台列表会逐个检查可展开目录，不能等到线程退出才清空自动释放对象。
    objc2::rc::autoreleasepool(|_| local_folder_flags_match(path))
}

fn local_folder_flags_match(path: &Path) -> bool {
    use objc2_foundation::{NSURLIsAliasFileKey, NSURLIsPackageKey, NSURLIsUbiquitousItemKey};
    let Ok(url) = super::workspace::file_url_with_directory(path, true) else {
        return false;
    };
    let keys = unsafe {
        [
            NSURLVolumeIsInternalKey,
            NSURLVolumeIsLocalKey,
            NSURLIsPackageKey,
            NSURLIsUbiquitousItemKey,
            NSURLIsAliasFileKey,
        ]
    };
    let Ok(values) = url.resourceValuesForKeys_error(&NSArray::from_slice(&keys)) else {
        return false;
    };
    let flag = |i: usize| {
        values
            .objectForKey(keys[i])
            .and_then(|v| v.downcast_ref::<NSNumber>().map(NSNumber::boolValue))
    };
    // 普通本地文件夹通常没有 NSURLIsUbiquitousItemKey，而不是显式返回 false。
    flag(0) == Some(true)
        && flag(1) == Some(true)
        && flag(2) == Some(false)
        && flag(3) != Some(true)
        && flag(4) == Some(false)
}

fn resource_flags(path: &Path) -> VolumeFlags {
    let Ok(url) = super::workspace::file_url_with_directory(path, true) else {
        return VolumeFlags::default();
    };
    let keys = unsafe {
        [
            NSURLVolumeIsInternalKey,
            NSURLVolumeIsRootFileSystemKey,
            NSURLVolumeIsEjectableKey,
            NSURLVolumeIsRemovableKey,
            NSURLVolumeIsLocalKey,
            NSURLVolumeIsBrowsableKey,
        ]
    };
    let Ok(values) = url.resourceValuesForKeys_error(&NSArray::from_slice(&keys)) else {
        return VolumeFlags::default();
    };
    let flag = |key: &NSURLResourceKey| {
        values
            .objectForKey(key)
            .and_then(|value| value.downcast_ref::<NSNumber>().map(NSNumber::boolValue))
    };
    VolumeFlags {
        internal: flag(keys[0]),
        root: flag(keys[1]),
        ejectable: flag(keys[2]),
        removable: flag(keys[3]),
        local: flag(keys[4]),
        browsable: flag(keys[5]),
    }
}

fn is_external(
    volume: &VolumeInfo,
    flags: VolumeFlags,
    protocol: Option<&str>,
    snapshot: bool,
) -> bool {
    !volume.is_root
        && !snapshot
        && volume.path.parent() == Some(Path::new("/Volumes"))
        && flags.internal == Some(false)
        && flags.root == Some(false)
        && flags.local == Some(true)
        && flags.browsable == Some(true)
        && protocol.is_some_and(|value| {
            !value.is_empty() && !matches!(value, "Disk Image" | "Virtual Interface")
        })
}

fn eject_candidate(volume: &VolumeInfo, flags: VolumeFlags) -> bool {
    !volume.is_root
        && volume.path.starts_with("/Volumes")
        && volume.path != Path::new("/Volumes")
        && volume.mount_identity.is_some()
        && (flags.internal == Some(false)
            || (flags.internal.is_none() && flags.local == Some(true)))
        && flags.root == Some(false)
        && (flags.ejectable == Some(true) || flags.removable == Some(true))
}

fn validate_eject(expected: &VolumeInfo, current: &[VolumeInfo]) -> Result<()> {
    if !expected.can_eject
        || expected.is_root
        || !expected.path.starts_with("/Volumes")
        || expected.path == Path::new("/Volumes")
    {
        return Err(
            AppError::new(AppErrorKind::InvalidPath, "This volume cannot be ejected")
                .at(&expected.path),
        );
    }
    let unchanged = current.iter().any(|volume| {
        volume.path == expected.path
            && volume.can_eject
            && !volume.is_root
            && volume.mount_source == expected.mount_source
            && volume.eject_uuid == expected.eject_uuid
            && volume
                .mount_identity
                .as_ref()
                .zip(expected.mount_identity.as_ref())
                .is_some_and(|(actual, expected)| {
                    actual.same_object(expected) && actual.created == expected.created
                })
    });
    if unchanged {
        Ok(())
    } else {
        Err(AppError::new(
            AppErrorKind::SourceChanged,
            "The mounted volume changed. Refresh and select it again.",
        )
        .at(&expected.path))
    }
}

#[cfg(feature = "test-support")]
pub mod testing {
    use super::*;
    use std::sync::Mutex;

    struct Capture {
        current: Vec<VolumeInfo>,
        paths: Vec<PathBuf>,
    }
    static CAPTURED: Mutex<Option<Capture>> = Mutex::new(None);

    pub fn start_capture(current: Vec<VolumeInfo>) {
        *CAPTURED.lock().unwrap() = Some(Capture {
            current,
            paths: Vec::new(),
        });
    }

    pub fn finish_capture() -> Vec<PathBuf> {
        CAPTURED
            .lock()
            .unwrap()
            .take()
            .map(|capture| capture.paths)
            .unwrap_or_default()
    }

    pub(super) fn capture(expected: &VolumeInfo) -> Option<Result<()>> {
        let mut captured = CAPTURED.lock().unwrap();
        let capture = captured.as_mut()?;
        let result = validate_eject(expected, &capture.current);
        if result.is_ok() {
            capture.paths.push(expected.path.clone());
        }
        Some(result)
    }

    pub(super) fn capture_force(expected: &VolumeInfo) -> Option<Result<()>> {
        let mut captured = CAPTURED.lock().unwrap();
        let capture = captured.as_mut()?;
        let result = validate_eject(expected, &capture.current).and_then(|_| {
            if capture.current.iter().any(|volume| {
                volume.path == expected.path
                    && volume.eject_uuid == expected.eject_uuid
                    && can_force_eject(volume)
            }) {
                Ok(())
            } else {
                Err(AppError::new(
                    AppErrorKind::SourceChanged,
                    "The mounted volume changed",
                ))
            }
        });
        if result.is_ok() {
            capture.paths.push(expected.path.clone());
        }
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_mount_snapshots_are_owned_and_include_the_root() {
        let samples = std::thread::scope(|scope| {
            let jobs = (0..4)
                .map(|_| scope.spawn(mount_snapshot))
                .collect::<Vec<_>>();
            jobs.into_iter()
                .map(|job| job.join().unwrap().unwrap())
                .collect::<Vec<_>>()
        });
        for (index, sample) in samples.iter().enumerate() {
            assert!(sample.iter().any(|stat| unsafe {
                CStr::from_ptr(stat.f_mntonname.as_ptr()).to_bytes() == b"/"
            }));
            assert!(
                samples[..index]
                    .iter()
                    .all(|other| other.as_ptr() != sample.as_ptr())
            );
        }
    }

    fn volume(name: &str) -> VolumeInfo {
        VolumeInfo {
            name: name.into(),
            path: PathBuf::from("/Volumes").join(name),
            filesystem: "apfs".into(),
            total_bytes: 1024,
            available_bytes: 512,
            read_only: false,
            is_root: false,
            is_external: true,
            can_eject: true,
            mount_source: "/dev/disk-test".into(),
            mount_identity: Some(ObjectIdentity::read(Path::new("/")).unwrap()),
            eject_uuid: Some("test-volume-uuid".into()),
        }
    }

    #[test]
    fn eligibility_uses_volume_metadata_and_never_the_display_name() {
        let flags = VolumeFlags {
            internal: Some(false),
            root: Some(false),
            ejectable: Some(true),
            removable: Some(false),
            ..Default::default()
        };
        let mut item = volume("Recovery");
        assert!(eject_candidate(&item, flags));
        assert!(!eject_candidate(
            &item,
            VolumeFlags {
                internal: Some(true),
                ..flags
            }
        ));
        assert!(!eject_candidate(
            &item,
            VolumeFlags {
                root: Some(true),
                ..flags
            }
        ));
        assert!(!eject_candidate(&item, VolumeFlags::default()));
        let image = VolumeFlags {
            internal: None,
            local: Some(true),
            ..flags
        };
        assert!(eject_candidate(&item, image));
        assert!(!eject_candidate(
            &item,
            VolumeFlags {
                local: Some(false),
                ..image
            }
        ));
        item.is_root = true;
        assert!(!eject_candidate(&item, flags));
        item.is_root = false;
        item.path = "/System/Volumes/Recovery".into();
        assert!(!eject_candidate(&item, flags));
    }

    #[test]
    fn external_classification_requires_physical_external_browsable_volume() {
        let flags = VolumeFlags {
            internal: Some(false),
            root: Some(false),
            local: Some(true),
            browsable: Some(true),
            ..Default::default()
        };
        let mut item = volume("Recovery");
        item.can_eject = false;
        for protocol in ["USB", "Thunderbolt", "PCI-Express", "FireWire"] {
            assert!(
                is_external(&item, flags, Some(protocol), false),
                "{protocol}"
            );
        }
        for changed in [
            VolumeFlags {
                internal: Some(true),
                ..flags
            },
            VolumeFlags {
                internal: None,
                ..flags
            },
            VolumeFlags {
                root: Some(true),
                ..flags
            },
            VolumeFlags {
                local: Some(false),
                ..flags
            },
            VolumeFlags {
                local: None,
                ..flags
            },
            VolumeFlags {
                browsable: Some(false),
                ..flags
            },
            VolumeFlags::default(),
        ] {
            assert!(!is_external(&item, changed, Some("USB"), false));
        }
        for protocol in [
            None,
            Some(""),
            Some("Disk Image"),
            Some("Virtual Interface"),
        ] {
            assert!(!is_external(&item, flags, protocol, false));
        }
        assert!(!is_external(&item, flags, Some("USB"), true));
        item.path = "/Volumes/Backup/snapshot".into();
        assert!(!is_external(&item, flags, Some("USB"), false));
        item.path = "/".into();
        item.is_root = true;
        assert!(!is_external(&item, flags, Some("USB"), false));
    }

    #[test]
    fn normal_eject_rejects_reused_device_with_a_different_or_missing_volume_uuid() {
        let expected = volume("External");
        for uuid in [Some("replacement".into()), None] {
            let mut changed = expected.clone();
            changed.eject_uuid = uuid;
            assert_eq!(
                validate_eject(&expected, &[changed]).unwrap_err().kind,
                AppErrorKind::SourceChanged
            );
        }
        // 原本就没有 UUID 的卷仍可依靠挂载来源和对象身份进行普通弹出。
        let mut without_uuid = expected;
        without_uuid.eject_uuid = None;
        validate_eject(&without_uuid, std::slice::from_ref(&without_uuid)).unwrap();
    }

    #[test]
    fn eject_rechecks_mount_source_identity_and_eligibility() {
        let expected = volume("External");
        assert!(validate_eject(&expected, std::slice::from_ref(&expected)).is_ok());
        let mut changed = expected.clone();
        changed.mount_source = "/dev/disk-other".into();
        assert_eq!(
            validate_eject(&expected, &[changed]).unwrap_err().kind,
            AppErrorKind::SourceChanged
        );
        let mut changed = expected.clone();
        changed.mount_identity.as_mut().unwrap().inode += 1;
        assert_eq!(
            validate_eject(&expected, &[changed]).unwrap_err().kind,
            AppErrorKind::SourceChanged
        );
        let mut changed = expected.clone();
        changed.can_eject = false;
        assert_eq!(
            validate_eject(&expected, &[changed]).unwrap_err().kind,
            AppErrorKind::SourceChanged
        );
        assert_eq!(
            validate_eject(&expected, &[]).unwrap_err().kind,
            AppErrorKind::SourceChanged
        );
        let mut forbidden = expected;
        forbidden.is_root = true;
        assert_eq!(
            validate_eject(&forbidden, &[]).unwrap_err().kind,
            AppErrorKind::InvalidPath
        );
    }
}
