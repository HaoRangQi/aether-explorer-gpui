#![allow(dead_code)]
use aether_core::{
    AppError, Result,
    platform::{TrashReceipt, TrashService},
};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

#[cfg(unix)]
#[path = "unix.rs"]
mod native;
#[cfg(windows)]
#[path = "windows.rs"]
mod native;
#[allow(unused_imports)]
pub use native::{TestAtomic, symlink};

pub fn non_unicode_name(prefix: &str, discriminator: u8) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let mut bytes = prefix.as_bytes().to_vec();
        bytes.push(discriminator);
        OsString::from_vec(bytes)
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let mut units: Vec<_> = prefix.encode_utf16().collect();
        units.push(0xd800 | u16::from(discriminator));
        OsString::from_wide(&units)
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
