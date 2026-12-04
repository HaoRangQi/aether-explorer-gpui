use aether_core::{AppError, Result, fs::windows as native, platform::AtomicFs};
use std::{
    ffi::OsStr,
    fs::File,
    path::{Path, PathBuf},
};

pub struct TestAtomic;
impl AtomicFs for TestAtomic {
    type Dir = File;
    fn clone_dir_file(&self, directory: &File) -> Result<File> {
        directory
            .try_clone()
            .map_err(|error| AppError::from_io(&error, Path::new("opened directory")))
    }
    fn open_root(&self, path: &Path) -> Result<File> {
        native::open_directory(path)
    }
    fn directory_path_guard(&self, directory: &File) -> Result<File> {
        native::directory_path_guard(directory)
    }
    fn open_child_no_follow(&self, parent: &File, name: &OsStr) -> Result<File> {
        native::child_directory(parent, name)
    }
    fn create_new_file(&self, parent: &File, name: &OsStr) -> Result<File> {
        native::create_file(parent, name)
    }
    fn create_new_dir(&self, parent: &File, name: &OsStr) -> Result<File> {
        native::create_directory(parent, name)
    }
    fn rename_no_replace(
        &self,
        source: &File,
        name: &OsStr,
        target: &File,
        destination: &OsStr,
    ) -> Result<()> {
        native::rename_no_replace(source, name, target, destination)
    }
    fn create_new_symlink(&self, parent: &File, name: &OsStr, target: &Path) -> Result<()> {
        native::create_symlink(parent, name, target)
    }
    fn create_new_symlink_with_kind(
        &self,
        parent: &File,
        name: &OsStr,
        target: &Path,
        directory: bool,
    ) -> Result<()> {
        native::create_symlink_with_kind(parent, name, target, directory)
    }
    fn directory_path(&self, directory: &File) -> Result<PathBuf> {
        native::directory_path(directory)
    }
    fn copy_directory_metadata(&self, source: &File, destination: &File) -> Result<()> {
        self.copy_file_metadata(source, destination)
    }
}

pub fn symlink(target: impl AsRef<Path>, link: impl AsRef<Path>) -> std::io::Result<()> {
    let target = target.as_ref();
    let link = link.as_ref();
    let resolved = link.parent().unwrap().join(target);
    let result = if resolved.is_dir() {
        std::os::windows::fs::symlink_dir(target, link)
    } else {
        std::os::windows::fs::symlink_file(target, link)
    };
    result.map_err(|error| {
        std::io::Error::new(
            error.kind(),
            format!(
                "Cannot create test symlink {link:?}: {error}; Windows tests require Developer Mode or the Create symbolic links privilege"
            ),
        )
    })
}
