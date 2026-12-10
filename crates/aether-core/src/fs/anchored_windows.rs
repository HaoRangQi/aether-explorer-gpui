//! 与 Unix 相同的操作合同，底层使用 Windows 目录句柄。
use super::windows as native;
use crate::{AppError, AppErrorKind, FileKind, ObjectIdentity, Result};
use std::{
    ffi::{OsStr, OsString},
    fs::File,
    path::{Path, PathBuf},
};

pub(crate) struct AnchoredDir(pub File);
impl AnchoredDir {
    pub fn open(path: &Path) -> Result<Self> {
        native::open_directory(path).map(Self)
    }
    pub fn identity(&self) -> Result<ObjectIdentity> {
        identity(&self.0)
    }
    pub fn identity_at(&self, name: &OsStr) -> Result<ObjectIdentity> {
        native::identity_at(&self.0, name)
    }
    pub fn child(&self, name: &OsStr) -> Result<Self> {
        native::child_directory(&self.0, name).map(Self)
    }
    pub fn entries(&self) -> Result<Vec<OsString>> {
        native::entries(&self.0)
    }
    pub fn unlink(&self, name: &OsStr, directory: bool) -> Result<()> {
        native::unlink(&self.0, name, directory)
    }
    pub fn capture_receipt(
        &self,
        path: &Path,
        expected: &ObjectIdentity,
        recovery: &Path,
    ) -> Result<ObjectIdentity> {
        let source = Source::open(path, Some(expected))?;
        native::rename_no_replace(&source.parent.0, &source.name, &self.0, OsStr::new("item"))?;
        match self.identity_at(OsStr::new("item")) {
            Ok(actual) if after_rename(&actual, expected) => Ok(actual),
            _ => {
                let mut error = changed(path);
                if let Err(restore) = native::rename_no_replace(
                    &self.0,
                    OsStr::new("item"),
                    &source.parent.0,
                    &source.name,
                ) {
                    error.detail.push_str(&format!(
                        "; recovery item retained at {}: {restore}",
                        recovery.display()
                    ));
                    error.location = Some(crate::Location::Local(recovery.into()));
                }
                Err(error)
            }
        }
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
        let parent = path.parent().ok_or_else(|| changed(path))?;
        let name = path.file_name().ok_or_else(|| changed(path))?;
        Self::at(AnchoredDir::open(parent)?, name, path, expected)
    }
    pub fn at(
        parent: AnchoredDir,
        name: &OsStr,
        path: &Path,
        expected: Option<&ObjectIdentity>,
    ) -> Result<Self> {
        let before = parent.identity_at(name)?;
        if expected.is_some_and(|e| e != &before) {
            return Err(changed(path));
        }
        let (file, link, mode) = match before.kind {
            FileKind::File | FileKind::Directory => {
                let file = native::open_child(
                    &parent.0,
                    name,
                    windows_sys::Win32::Storage::FileSystem::FILE_GENERIC_READ,
                )?;
                if identity(&file)? != before {
                    return Err(changed(path));
                }
                // ZIP 可移植权限不代表 Windows ACL；目录只读属性不限制子项写入。
                let mode = if before.kind == FileKind::Directory {
                    0o755
                } else if file
                    .metadata()
                    .map_err(|e| AppError::from_io(&e, path))?
                    .permissions()
                    .readonly()
                {
                    0o444
                } else {
                    0o644
                };
                (Some(file), None, mode)
            }
            FileKind::Symlink => (
                Some(native::open_child(
                    &parent.0,
                    name,
                    windows_sys::Win32::Storage::FileSystem::FILE_READ_ATTRIBUTES,
                )?),
                Some(native::read_link(&parent.0, name)?),
                0o777,
            ),
            _ => {
                return Err(AppError::new(
                    AppErrorKind::Unsupported,
                    "Unsupported filesystem object",
                )
                .at(path));
            }
        };
        if parent.identity_at(name)? != before {
            return Err(changed(path));
        }
        Ok(Self {
            path: path.into(),
            identity: before,
            mode,
            file,
            link,
            parent,
            name: name.into(),
        })
    }
    pub fn directory(&self) -> Result<AnchoredDir> {
        self.file
            .as_ref()
            .ok_or_else(|| changed(&self.path))?
            .try_clone()
            .map(AnchoredDir)
            .map_err(|e| AppError::from_io(&e, &self.path))
    }
    pub fn check(&self) -> Result<()> {
        if self.parent.identity_at(&self.name)? != self.identity
            || self
                .file
                .as_ref()
                .is_some_and(|f| identity(f).map_or(true, |i| i != self.identity))
        {
            return Err(changed(&self.path));
        }
        Ok(())
    }
    pub fn refresh_directory(&mut self) -> Result<()> {
        if self.identity.kind == FileKind::Directory {
            let current = identity(self.file.as_ref().ok_or_else(|| changed(&self.path))?)?;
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
    native::identity(file)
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

#[cfg(test)]
mod tests {
    use super::Source;
    use std::fs;

    #[test]
    fn source_captures_portable_archive_modes_without_changing_permissions() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("input");
        fs::write(&file, b"approved").unwrap();
        assert_eq!(Source::open(&file, None).unwrap().mode, 0o644);

        let original_permissions = fs::metadata(&file).unwrap().permissions();
        let mut permissions = original_permissions.clone();
        permissions.set_readonly(true);
        fs::set_permissions(&file, permissions).unwrap();
        assert_eq!(Source::open(&file, None).unwrap().mode, 0o444);
        assert!(fs::metadata(&file).unwrap().permissions().readonly());

        fs::set_permissions(&file, original_permissions).unwrap();
        assert_eq!(Source::open(root.path(), None).unwrap().mode, 0o755);
    }
}
