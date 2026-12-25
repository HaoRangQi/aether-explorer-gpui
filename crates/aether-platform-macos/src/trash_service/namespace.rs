//! 系统废纸篓只接收 URL。不能让其他账户通过可写的祖先目录改变 URL 的含义。
use crate::MacAtomicFs;
use aether_core::{AppError, AppErrorKind, ObjectIdentity, Result, platform::AtomicFs};
use std::{
    ffi::c_void,
    fs::File,
    io,
    os::{fd::AsRawFd, unix::fs::MetadataExt},
    path::{Component, Path},
};

fn unsupported() -> AppError {
    AppError::new(
        AppErrorKind::TrashUnsupported,
        "No trusted Trash staging directory on this volume",
    )
}

pub(crate) fn staging_parent(parent: &File) -> Result<Option<File>> {
    let source = ObjectIdentity::from_file(parent)?;
    let path = MacAtomicFs.directory_path(parent)?;
    if let Ok(verified) = trusted_directory(&path)
        && ObjectIdentity::from_file(&verified)?.same_object(&source)
    {
        return Ok(None);
    }

    // 共享目录下即使暂存目录是 0700，其他账户仍可能重命名整个目录。
    // 同卷时直接通过两端目录句柄捕获到用户主目录下，不能跨卷复制后删除。
    let home = objc2_foundation::NSHomeDirectory();
    same_volume_root(Path::new(&home.to_string()), source.device)
        .map(Some)
        .map_err(|_| unsupported().at(path))
}

fn same_volume_root(path: &Path, device: u64) -> Result<File> {
    let fallback = trusted_directory(path)?;
    if ObjectIdentity::from_file(&fallback)?.device != device {
        return Err(unsupported());
    }
    Ok(fallback)
}

pub(super) fn trusted_directory(path: &Path) -> Result<File> {
    let mut parts = path.components();
    if parts.next() != Some(Component::RootDir) {
        return Err(unsupported());
    }
    let mut dir = MacAtomicFs.open_root(Path::new("/"))?;
    check_directory(&dir)?;
    for part in parts {
        let Component::Normal(name) = part else {
            return Err(unsupported());
        };
        dir = MacAtomicFs.open_child_no_follow(&dir, name)?;
        check_directory(&dir)?;
    }
    Ok(dir)
}

fn check_directory(dir: &File) -> Result<()> {
    let metadata = dir.metadata().map_err(|_| unsupported())?;
    if (metadata.uid() != 0 && metadata.uid() != unsafe { libc::geteuid() })
        || metadata.mode() & 0o022 != 0
    {
        return Err(unsupported());
    }
    let mut volume = std::mem::MaybeUninit::<libc::statfs>::uninit();
    if unsafe { libc::fstatfs(dir.as_raw_fd(), volume.as_mut_ptr()) } != 0 {
        return Err(unsupported());
    }
    let flags = unsafe { volume.assume_init() }.f_flags;
    if flags & libc::MNT_LOCAL as u32 == 0
        || flags & libc::MNT_IGNORE_OWNERSHIP as u32 != 0
        || !acl_is_restrictive(dir)
    {
        return Err(unsupported());
    }
    Ok(())
}

// Darwin 的扩展 ACL 独立于 mode 位。仅接受无 ACL 或纯拒绝条目（如主目录的 deny delete）。
fn acl_is_restrictive(dir: &File) -> bool {
    const ACL_TYPE_EXTENDED: i32 = 0x100;
    const ACL_EXTENDED_DENY: i32 = 2;
    const ACL_FIRST_ENTRY: i32 = 0;
    const ACL_NEXT_ENTRY: i32 = -1;
    unsafe extern "C" {
        fn acl_get_fd_np(fd: i32, kind: i32) -> *mut c_void;
        fn acl_get_entry(acl: *mut c_void, index: i32, entry: *mut *mut c_void) -> i32;
        fn acl_get_tag_type(entry: *mut c_void, tag: *mut i32) -> i32;
        fn acl_free(acl: *mut c_void) -> i32;
    }
    let acl = unsafe { acl_get_fd_np(dir.as_raw_fd(), ACL_TYPE_EXTENDED) };
    if acl.is_null() {
        return io::Error::last_os_error().raw_os_error() == Some(libc::ENOENT);
    }
    let mut index = ACL_FIRST_ENTRY;
    let accepted = loop {
        let mut entry = std::ptr::null_mut();
        if unsafe { acl_get_entry(acl, index, &mut entry) } != 0 {
            // Darwin 在末尾返回 -1/EINVAL，不沿用 POSIX 的 0 表示结束。
            break io::Error::last_os_error().raw_os_error() == Some(libc::EINVAL);
        }
        let mut tag = 0;
        if unsafe { acl_get_tag_type(entry, &mut tag) } != 0 || tag != ACL_EXTENDED_DENY {
            break false;
        }
        index = ACL_NEXT_ENTRY;
    };
    unsafe { acl_free(acl) };
    accepted
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink, process::Command};

    #[test]
    fn trusted_root_requires_the_same_volume_and_no_symlink_components() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let device = fs::metadata(&root).unwrap().dev();
        same_volume_root(&root, device).unwrap();
        assert_eq!(
            same_volume_root(&root, device ^ 1).unwrap_err().kind,
            AppErrorKind::TrashUnsupported
        );
        symlink(&root, root.join("link")).unwrap();
        assert!(trusted_directory(&root.join("link")).is_err());
        assert!(trusted_directory(&root.join("..")).is_err());
    }

    #[test]
    fn an_allow_acl_on_an_ancestor_is_not_hidden_by_mode_bits() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let child = root.join("child");
        fs::create_dir(&child).unwrap();
        let dir = trusted_directory(&root).unwrap();
        assert!(
            Command::new("/bin/chmod")
                .args(["+a", "everyone allow readattr"])
                .arg(&root)
                .status()
                .unwrap()
                .success()
        );
        assert_eq!(dir.metadata().unwrap().mode() & 0o022, 0);
        assert!(!acl_is_restrictive(&dir));
        assert_eq!(
            trusted_directory(&child).unwrap_err().kind,
            AppErrorKind::TrashUnsupported
        );
    }
}
