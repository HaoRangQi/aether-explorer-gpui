//! Filesystem reads stay relative to an opened directory, including recursion.
use crate::{AppError, AppErrorKind, FileKind, ObjectIdentity, Result, Timestamp};
use std::{
    ffi::{CStr, CString, OsStr, OsString},
    fs::File,
    os::{
        fd::{AsRawFd, FromRawFd, IntoRawFd},
        unix::ffi::{OsStrExt, OsStringExt},
    },
    path::{Path, PathBuf},
};

pub(crate) struct AnchoredDir(pub File);
impl AnchoredDir {
    pub fn open(path: &Path) -> Result<Self> {
        let path_c = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "NUL in directory path"))?;
        opened(
            unsafe {
                libc::open(
                    path_c.as_ptr(),
                    libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC,
                )
            },
            path,
        )
        .map(Self)
    }
    pub fn identity(&self) -> Result<ObjectIdentity> {
        identity(&self.0)
    }
    pub fn identity_at(&self, name: &OsStr) -> Result<ObjectIdentity> {
        stat_at(&self.0, name).map(|stat| stat_identity(&stat))
    }
    /// 从系统返回的精确回执捕获单个项目，不打开或列举整个废纸篓。
    pub fn capture_receipt(
        &self,
        path: &Path,
        expected: &ObjectIdentity,
        recovery: &Path,
    ) -> Result<ObjectIdentity> {
        if !path.is_absolute() || ObjectIdentity::read(path)? != *expected {
            return Err(changed(path));
        }
        let source = CString::new(path.as_os_str().as_bytes()).map_err(|_| changed(path))?;
        rename_exclusive(libc::AT_FDCWD, &source, self.0.as_raw_fd(), c"item")
            .map_err(|error| AppError::from_io(&error, path))?;
        match self.identity_at(OsStr::new("item")) {
            Ok(actual) if after_rename(&actual, expected) => Ok(actual),
            _ => {
                let mut error = changed(path);
                if let Err(restore) =
                    rename_exclusive(self.0.as_raw_fd(), c"item", libc::AT_FDCWD, &source)
                {
                    error.detail.push_str(&format!(
                        "; recovery item retained at {}: {restore}",
                        recovery.display()
                    ));
                    error.location = Some(crate::Location::Local(recovery.to_owned()));
                }
                Err(error)
            }
        }
    }
    pub fn child(&self, name: &OsStr) -> Result<Self> {
        let name_c = leaf(name)?;
        opened(
            unsafe {
                libc::openat(
                    self.0.as_raw_fd(),
                    name_c.as_ptr(),
                    libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                )
            },
            Path::new(name),
        )
        .map(Self)
    }
    pub fn entries(&self) -> Result<Vec<OsString>> {
        // An independent open description avoids sharing a directory cursor with callers.
        let fd = opened(
            unsafe {
                libc::openat(
                    self.0.as_raw_fd(),
                    c".".as_ptr(),
                    libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC,
                )
            },
            Path::new("opened directory"),
        )?
        .into_raw_fd();
        let dir = unsafe { libc::fdopendir(fd) };
        if dir.is_null() {
            let error = std::io::Error::last_os_error();
            unsafe {
                libc::close(fd);
            }
            return Err(AppError::from_io(&error, Path::new("opened directory")));
        }
        struct Guard(*mut libc::DIR);
        impl Drop for Guard {
            fn drop(&mut self) {
                unsafe {
                    libc::closedir(self.0);
                }
            }
        }
        let _guard = Guard(dir);
        let mut names = Vec::new();
        loop {
            #[cfg(target_os = "macos")]
            unsafe {
                *libc::__error() = 0;
            }
            #[cfg(target_os = "linux")]
            unsafe {
                *libc::__errno_location() = 0;
            }
            let entry = unsafe { libc::readdir(dir) };
            if entry.is_null() {
                let error = std::io::Error::last_os_error();
                if error.raw_os_error().unwrap_or(0) != 0 {
                    return Err(AppError::from_io(&error, Path::new("opened directory")));
                }
                break;
            }
            let bytes = unsafe { CStr::from_ptr((*entry).d_name.as_ptr()) }.to_bytes();
            if bytes != b"." && bytes != b".." {
                names.push(OsString::from_vec(bytes.to_vec()));
            }
        }
        Ok(names)
    }
    pub fn unlink(&self, name: &OsStr, directory: bool) -> Result<()> {
        let name_c = leaf(name)?;
        if unsafe {
            libc::unlinkat(
                self.0.as_raw_fd(),
                name_c.as_ptr(),
                if directory { libc::AT_REMOVEDIR } else { 0 },
            )
        } < 0
        {
            Err(AppError::from_io(
                &std::io::Error::last_os_error(),
                Path::new(name),
            ))
        } else {
            Ok(())
        }
    }
}

fn rename_exclusive(from: i32, source: &CStr, to: i32, destination: &CStr) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    let result = unsafe {
        libc::renameatx_np(
            from,
            source.as_ptr(),
            to,
            destination.as_ptr(),
            libc::RENAME_EXCL,
        )
    };
    #[cfg(target_os = "linux")]
    let result = unsafe {
        libc::renameat2(
            from,
            source.as_ptr(),
            to,
            destination.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if result == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

pub(crate) struct Source {
    pub path: PathBuf,
    pub identity: ObjectIdentity,
    pub mode: u32,
    pub file: Option<File>,
    pub link: Option<PathBuf>,
    parent: AnchoredDir,
    name: OsString,
}
impl Source {
    pub fn open(path: &Path, expected: Option<&ObjectIdentity>) -> Result<Self> {
        let parent = path
            .parent()
            .ok_or_else(|| AppError::new(AppErrorKind::InvalidPath, "Source needs a parent"))?;
        let name = path
            .file_name()
            .ok_or_else(|| AppError::new(AppErrorKind::InvalidPath, "Source needs a name"))?;
        Self::at(AnchoredDir::open(parent)?, name, path, expected)
    }
    pub fn at(
        parent: AnchoredDir,
        name: &OsStr,
        path: &Path,
        expected: Option<&ObjectIdentity>,
    ) -> Result<Self> {
        let stat = stat_at(&parent.0, name)?;
        let identity = stat_identity(&stat);
        if expected.is_some_and(|expected| expected != &identity) {
            return Err(changed(path));
        }
        let name_c = leaf(name)?;
        let (file, link) = match identity.kind {
            FileKind::File | FileKind::Directory => {
                let flags = libc::O_RDONLY
                    | libc::O_NOFOLLOW
                    | libc::O_CLOEXEC
                    | libc::O_NONBLOCK
                    | if identity.kind == FileKind::Directory {
                        libc::O_DIRECTORY
                    } else {
                        0
                    };
                let file = opened(
                    unsafe { libc::openat(parent.0.as_raw_fd(), name_c.as_ptr(), flags) },
                    path,
                )?;
                if self::identity(&file)? != identity {
                    return Err(changed(path));
                }
                (Some(file), None)
            }
            FileKind::Symlink => {
                let mut bytes = vec![0u8; libc::PATH_MAX as usize + 1];
                let length = unsafe {
                    libc::readlinkat(
                        parent.0.as_raw_fd(),
                        name_c.as_ptr(),
                        bytes.as_mut_ptr().cast(),
                        bytes.len(),
                    )
                };
                if length < 0 {
                    return Err(AppError::from_io(&std::io::Error::last_os_error(), path));
                }
                if length as usize == bytes.len() {
                    return Err(AppError::new(
                        AppErrorKind::ResourceLimit,
                        "Symbolic link target is too long",
                    )
                    .at(path));
                }
                bytes.truncate(length as usize);
                if parent.identity_at(name)? != identity {
                    return Err(changed(path));
                }
                (None, Some(PathBuf::from(OsString::from_vec(bytes))))
            }
            _ => {
                return Err(AppError::new(
                    AppErrorKind::Unsupported,
                    "Devices, sockets and FIFOs are not supported",
                )
                .at(path));
            }
        };
        Ok(Self {
            path: path.into(),
            identity,
            mode: stat.st_mode as u32 & 0o777,
            file,
            link,
            parent,
            name: name.into(),
        })
    }
    pub fn directory(&self) -> Result<AnchoredDir> {
        let file = self.file.as_ref().ok_or_else(|| changed(&self.path))?;
        Ok(AnchoredDir(
            file.try_clone()
                .map_err(|error| AppError::from_io(&error, &self.path))?,
        ))
    }
    pub fn check(&self) -> Result<()> {
        if self.parent.identity_at(&self.name)? != self.identity {
            return Err(changed(&self.path));
        }
        if let Some(file) = &self.file
            && identity(file)? != self.identity
        {
            return Err(changed(&self.path));
        }
        Ok(())
    }
    /// A known staging-directory creation may change a selected ancestor directory.
    pub fn refresh_directory(&mut self) -> Result<()> {
        if self.identity.kind == FileKind::Directory {
            let current = identity(self.file.as_ref().expect("opened source directory"))?;
            if !current.same_object(&self.identity)
                || !self
                    .parent
                    .identity_at(&self.name)?
                    .same_object(&self.identity)
            {
                return Err(changed(&self.path));
            }
            self.identity = current;
        }
        Ok(())
    }
}

pub(crate) fn identity(file: &File) -> Result<ObjectIdentity> {
    file.metadata()
        .map(|meta| ObjectIdentity::from_metadata(&meta))
        .map_err(|error| AppError::from_io(&error, Path::new("opened object")))
}
pub(crate) fn changed(path: &Path) -> AppError {
    AppError::new(
        AppErrorKind::SourceChanged,
        "Filesystem object changed since confirmation",
    )
    .at(path)
}
pub(crate) fn after_rename(actual: &ObjectIdentity, expected: &ObjectIdentity) -> bool {
    actual.same_object(expected)
        && actual.modified == expected.modified
        && actual.size_bytes == expected.size_bytes
        && actual.created == expected.created
}
fn stat_at(parent: &File, name: &OsStr) -> Result<libc::stat> {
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
        Err(AppError::from_io(
            &std::io::Error::last_os_error(),
            Path::new(name),
        ))
    } else {
        Ok(unsafe { stat.assume_init() })
    }
}
fn stat_identity(stat: &libc::stat) -> ObjectIdentity {
    let timestamp = |seconds: libc::time_t, nanos: libc::c_long| {
        Timestamp(seconds as i128 * 1_000_000_000 + nanos as i128)
    };
    ObjectIdentity {
        device: stat.st_dev as u64,
        inode: stat.st_ino,
        kind: match stat.st_mode & libc::S_IFMT {
            libc::S_IFREG => FileKind::File,
            libc::S_IFDIR => FileKind::Directory,
            libc::S_IFLNK => FileKind::Symlink,
            _ => FileKind::Other,
        },
        size_bytes: stat.st_size.max(0) as u64,
        modified: timestamp(stat.st_mtime, stat.st_mtime_nsec),
        changed: timestamp(stat.st_ctime, stat.st_ctime_nsec),
        #[cfg(target_os = "macos")]
        created: Some(timestamp(stat.st_birthtime, stat.st_birthtime_nsec)),
        #[cfg(not(target_os = "macos"))]
        created: None,
    }
}
fn leaf(name: &OsStr) -> Result<CString> {
    crate::validate_child_name(name)?;
    CString::new(name.as_bytes())
        .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "NUL in filename"))
}
fn opened(fd: libc::c_int, path: &Path) -> Result<File> {
    if fd < 0 {
        Err(AppError::from_io(&std::io::Error::last_os_error(), path))
    } else {
        Ok(unsafe { File::from_raw_fd(fd) })
    }
}
