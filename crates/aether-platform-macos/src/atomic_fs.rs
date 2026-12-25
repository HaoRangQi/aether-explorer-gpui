use aether_core::{
    AppError, AppErrorKind, FileKind, ObjectIdentity, Result, Timestamp, platform::AtomicFs,
};
use std::{
    ffi::{CString, OsStr},
    fs::File,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::ffi::OsStrExt,
    },
    path::Path,
};

/// An opened directory is an inode anchor, rather than a path checked earlier.
#[derive(Debug, Clone, Copy, Default)]
pub struct MacAtomicFs;

fn leaf(name: &OsStr) -> Result<CString> {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes == b"." || bytes == b".." || bytes.contains(&b'/') {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "A single leaf name is required",
        ));
    }
    CString::new(bytes).map_err(|_| AppError::new(AppErrorKind::InvalidPath, "NUL in filename"))
}

fn opened(fd: libc::c_int, path: &Path) -> Result<File> {
    if fd < 0 {
        Err(super::io_error(std::io::Error::last_os_error(), path))
    } else {
        Ok(unsafe { File::from_raw_fd(fd) })
    }
}

impl AtomicFs for MacAtomicFs {
    type Dir = File;

    fn clone_dir_file(&self, directory: &Self::Dir) -> Result<File> {
        directory
            .try_clone()
            .map_err(|error| super::io_error(error, Path::new("opened directory")))
    }

    fn trash_stage_parent(&self, parent: &File) -> Result<Option<File>> {
        super::trash_service::staging_parent(parent)
    }

    fn directory_path(&self, directory: &Self::Dir) -> Result<std::path::PathBuf> {
        let mut buffer = [0u8; libc::PATH_MAX as usize];
        if unsafe { libc::fcntl(directory.as_raw_fd(), libc::F_GETPATH, buffer.as_mut_ptr()) } < 0 {
            return Err(super::io_error(
                std::io::Error::last_os_error(),
                Path::new("opened directory"),
            ));
        }
        let end = buffer.iter().position(|b| *b == 0).unwrap_or(buffer.len());
        Ok(std::path::PathBuf::from(OsStr::from_bytes(&buffer[..end])))
    }

    fn identity_at(&self, parent: &Self::Dir, name: &OsStr) -> Result<ObjectIdentity> {
        let name_c = leaf(name)?;
        let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
        if unsafe {
            libc::fstatat(
                parent.as_raw_fd(),
                name_c.as_ptr(),
                stat.as_mut_ptr(),
                libc::AT_SYMLINK_NOFOLLOW,
            )
        } < 0
        {
            return Err(super::io_error(
                std::io::Error::last_os_error(),
                Path::new(name),
            ));
        }
        let stat = unsafe { stat.assume_init() };
        let kind = match stat.st_mode & libc::S_IFMT {
            libc::S_IFREG => FileKind::File,
            libc::S_IFDIR => FileKind::Directory,
            libc::S_IFLNK => FileKind::Symlink,
            _ => FileKind::Other,
        };
        let timestamp = |seconds: libc::time_t, nanos: libc::c_long| {
            Timestamp(seconds as i128 * 1_000_000_000 + nanos as i128)
        };
        Ok(ObjectIdentity {
            device: stat.st_dev as u64,
            inode: stat.st_ino,
            kind,
            size_bytes: stat.st_size.max(0) as u64,
            modified: timestamp(stat.st_mtime, stat.st_mtime_nsec),
            changed: timestamp(stat.st_ctime, stat.st_ctime_nsec),
            created: Some(timestamp(stat.st_birthtime, stat.st_birthtime_nsec)),
        })
    }

    fn open_root(&self, path: &Path) -> Result<Self::Dir> {
        let raw = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "NUL in directory path"))?;
        // Following this one explicitly selected root is intentional. Later
        // archive traversal is exclusively relative to this directory handle.
        opened(
            unsafe {
                libc::open(
                    raw.as_ptr(),
                    libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC,
                )
            },
            path,
        )
    }

    fn open_child_no_follow(&self, parent: &Self::Dir, name: &OsStr) -> Result<Self::Dir> {
        let name_c = leaf(name)?;
        opened(
            unsafe {
                libc::openat(
                    parent.as_raw_fd(),
                    name_c.as_ptr(),
                    libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                )
            },
            Path::new(name),
        )
    }

    fn create_new_file(&self, parent: &Self::Dir, name: &OsStr) -> Result<File> {
        let name_c = leaf(name)?;
        opened(
            unsafe {
                libc::openat(
                    parent.as_raw_fd(),
                    name_c.as_ptr(),
                    libc::O_WRONLY
                        | libc::O_CREAT
                        | libc::O_EXCL
                        | libc::O_NOFOLLOW
                        | libc::O_CLOEXEC,
                    0o600,
                )
            },
            Path::new(name),
        )
    }

    fn create_new_dir(&self, parent: &Self::Dir, name: &OsStr) -> Result<Self::Dir> {
        let name_c = leaf(name)?;
        if unsafe { libc::mkdirat(parent.as_raw_fd(), name_c.as_ptr(), 0o700) } < 0 {
            return Err(super::io_error(
                std::io::Error::last_os_error(),
                Path::new(name),
            ));
        }
        self.open_child_no_follow(parent, name)
    }

    fn create_new_symlink(&self, parent: &Self::Dir, name: &OsStr, target: &Path) -> Result<()> {
        let name_c = leaf(name)?;
        let target_c = CString::new(target.as_os_str().as_bytes())
            .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "NUL in symlink target"))?;
        if unsafe { libc::symlinkat(target_c.as_ptr(), parent.as_raw_fd(), name_c.as_ptr()) } < 0 {
            Err(super::io_error(
                std::io::Error::last_os_error(),
                Path::new(name),
            ))
        } else {
            Ok(())
        }
    }

    fn copy_file_metadata(&self, source: &File, destination: &File) -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        // fcopyfile works on the already-opened objects. Copy ACLs before any
        // content is exposed; do not copy owner, setuid, setgid, or file data.
        unsafe extern "C" {
            fn fcopyfile(
                from_fd: libc::c_int,
                to_fd: libc::c_int,
                state: *mut std::ffi::c_void,
                flags: u32,
            ) -> libc::c_int;
        }
        if unsafe {
            fcopyfile(
                source.as_raw_fd(),
                destination.as_raw_fd(),
                std::ptr::null_mut(),
                1,
            )
        } < 0
        {
            return Err(super::io_error(
                std::io::Error::last_os_error(),
                Path::new("destination ACL"),
            ));
        }
        let mode = source
            .metadata()
            .map_err(|e| super::io_error(e, Path::new("source")))?
            .permissions()
            .mode()
            & 0o777;
        destination
            .set_permissions(std::fs::Permissions::from_mode(mode))
            .map_err(|e| super::io_error(e, Path::new("destination")))
    }

    fn copy_directory_metadata(&self, source: &File, destination: &Self::Dir) -> Result<()> {
        self.copy_file_metadata(source, destination)
    }

    fn rename_no_replace(
        &self,
        from_dir: &Self::Dir,
        from: &OsStr,
        to_dir: &Self::Dir,
        to: &OsStr,
    ) -> Result<()> {
        let from_c = leaf(from)?;
        let to_c = leaf(to)?;
        #[cfg(target_os = "macos")]
        let rc = unsafe {
            libc::renameatx_np(
                from_dir.as_raw_fd(),
                from_c.as_ptr(),
                to_dir.as_raw_fd(),
                to_c.as_ptr(),
                libc::RENAME_EXCL,
            )
        };
        #[cfg(target_os = "linux")]
        let rc = unsafe {
            libc::renameat2(
                from_dir.as_raw_fd(),
                from_c.as_ptr(),
                to_dir.as_raw_fd(),
                to_c.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        };
        if rc < 0 {
            Err(super::io_error(
                std::io::Error::last_os_error(),
                Path::new(to),
            ))
        } else {
            Ok(())
        }
    }
}
