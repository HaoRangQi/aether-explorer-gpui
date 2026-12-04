use aether_core::{Result, fs::windows as native, platform::AtomicFs};
use std::{
    ffi::OsStr,
    fs::File,
    path::{Path, PathBuf},
};
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowsAtomicFs;
impl AtomicFs for WindowsAtomicFs {
    type Dir = File;
    fn clone_dir_file(&self, dir: &File) -> Result<File> {
        dir.try_clone()
            .map_err(|e| aether_core::AppError::from_io(&e, Path::new("opened directory")))
    }
    fn open_root(&self, path: &Path) -> Result<File> {
        native::open_directory(path)
    }
    fn directory_path_guard(&self, dir: &File) -> Result<File> {
        native::directory_path_guard(dir)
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
    fn directory_path(&self, dir: &File) -> Result<PathBuf> {
        native::directory_path(dir)
    }
    fn copy_directory_metadata(&self, source: &File, destination: &File) -> Result<()> {
        let meta = source
            .metadata()
            .map_err(|e| aether_core::AppError::from_io(&e, Path::new("source")))?;
        destination
            .set_permissions(meta.permissions())
            .map_err(|e| aether_core::AppError::from_io(&e, Path::new("destination")))
    }
}
