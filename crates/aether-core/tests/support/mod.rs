#![allow(dead_code)]
use aether_core::{
    AppError, Result,
    platform::{AtomicFs, TrashReceipt, TrashService},
};
use std::{
    ffi::{CString, OsStr},
    fs::{File, OpenOptions},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{ffi::OsStrExt, fs::OpenOptionsExt},
    },
    path::{Path, PathBuf},
};
pub struct TestAtomic;
fn name(name: &OsStr) -> CString {
    CString::new(name.as_bytes()).unwrap()
}
fn file(fd: i32) -> Result<File> {
    if fd < 0 {
        Err(AppError::from_io(
            &std::io::Error::last_os_error(),
            Path::new("test"),
        ))
    } else {
        Ok(unsafe { File::from_raw_fd(fd) })
    }
}
impl AtomicFs for TestAtomic {
    type Dir = File;
    fn clone_dir_file(&self, directory: &File) -> Result<File> {
        directory
            .try_clone()
            .map_err(|error| AppError::from_io(&error, Path::new("opened directory")))
    }
    fn open_root(&self, path: &Path) -> Result<File> {
        OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY)
            .open(path)
            .map_err(|e| AppError::from_io(&e, path))
    }
    fn open_child_no_follow(&self, parent: &File, child: &OsStr) -> Result<File> {
        file(unsafe {
            libc::openat(
                parent.as_raw_fd(),
                name(child).as_ptr(),
                libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            )
        })
    }
    fn create_new_file(&self, parent: &File, child: &OsStr) -> Result<File> {
        file(unsafe {
            libc::openat(
                parent.as_raw_fd(),
                name(child).as_ptr(),
                libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                0o600,
            )
        })
    }
    fn create_new_dir(&self, parent: &File, child: &OsStr) -> Result<File> {
        let result = unsafe { libc::mkdirat(parent.as_raw_fd(), name(child).as_ptr(), 0o700) };
        if result != 0 {
            return Err(AppError::from_io(
                &std::io::Error::last_os_error(),
                Path::new("test"),
            ));
        }
        self.open_child_no_follow(parent, child)
    }
    fn rename_no_replace(
        &self,
        source: &File,
        old: &OsStr,
        target: &File,
        new: &OsStr,
    ) -> Result<()> {
        #[cfg(target_os = "macos")]
        let result = unsafe {
            libc::renameatx_np(
                source.as_raw_fd(),
                name(old).as_ptr(),
                target.as_raw_fd(),
                name(new).as_ptr(),
                libc::RENAME_EXCL,
            )
        };
        #[cfg(target_os = "linux")]
        let result = unsafe {
            libc::renameat2(
                source.as_raw_fd(),
                name(old).as_ptr(),
                target.as_raw_fd(),
                name(new).as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        };
        if result == 0 {
            Ok(())
        } else {
            Err(AppError::from_io(
                &std::io::Error::last_os_error(),
                Path::new("test"),
            ))
        }
    }
    fn create_new_symlink(&self, parent: &File, child: &OsStr, target: &Path) -> Result<()> {
        let result = unsafe {
            libc::symlinkat(
                name(target.as_os_str()).as_ptr(),
                parent.as_raw_fd(),
                name(child).as_ptr(),
            )
        };
        if result == 0 {
            Ok(())
        } else {
            Err(AppError::from_io(&std::io::Error::last_os_error(), target))
        }
    }
    fn directory_path(&self, directory: &File) -> Result<PathBuf> {
        #[cfg(target_os = "macos")]
        {
            use std::os::unix::ffi::OsStringExt;
            let mut buffer = vec![0u8; libc::PATH_MAX as usize];
            if unsafe { libc::fcntl(directory.as_raw_fd(), libc::F_GETPATH, buffer.as_mut_ptr()) }
                < 0
            {
                return Err(AppError::from_io(
                    &std::io::Error::last_os_error(),
                    Path::new("anchor"),
                ));
            }
            buffer.truncate(buffer.iter().position(|b| *b == 0).unwrap_or(buffer.len()));
            Ok(std::ffi::OsString::from_vec(buffer).into())
        }
        #[cfg(target_os = "linux")]
        {
            std::fs::read_link(format!("/proc/self/fd/{}", directory.as_raw_fd()))
                .map_err(|e| AppError::from_io(&e, Path::new("anchor")))
        }
    }
    fn copy_directory_metadata(&self, source: &File, destination: &File) -> Result<()> {
        self.copy_file_metadata(source, destination)
    }
}
pub struct TestTrash {
    root: tempfile::TempDir,
}
impl TestTrash {
    pub fn new() -> Self {
        Self {
            root: tempfile::tempdir().unwrap(),
        }
    }
    pub fn path(&self) -> &Path {
        self.root.path()
    }
}
impl TrashService for TestTrash {
    fn trash(&self, path: &Path) -> Result<TrashReceipt> {
        let destination = self.root.path().join(uuid::Uuid::new_v4().to_string());
        std::fs::rename(path, &destination).map_err(|e| AppError::from_io(&e, path))?;
        Ok(TrashReceipt {
            original: path.into(),
            restore_token: Some(url::Url::from_file_path(destination).unwrap().to_string()),
        })
    }
}
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/migration/fixtures/legacy")
        .join(name)
}
