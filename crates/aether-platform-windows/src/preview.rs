use aether_core::{AppError, AppErrorKind, Result};
use std::{
    ffi::c_void,
    path::{Path, PathBuf},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewKind {
    Pdf,
    Media,
    QuickLook,
}
pub const fn supports_embedded() -> bool {
    false
}
pub struct NativePreview {
    pub kind: PreviewKind,
}
impl NativePreview {
    pub fn load(_path: &Path, _kind: PreviewKind) -> Result<Self> {
        Err(AppError::new(
            AppErrorKind::Unsupported,
            "Embedded native preview is unavailable in this GPUI Windows backend",
        ))
    }
    pub fn view_ptr(&self) -> *mut c_void {
        std::ptr::null_mut()
    }
    pub fn play(&self) -> Result<()> {
        Err(AppError::new(
            AppErrorKind::Unsupported,
            "Use the Windows media application",
        ))
    }
    pub fn pause(&self) -> Result<()> {
        self.play()
    }
}
pub struct QuickLookSession;
impl QuickLookSession {
    pub fn show(paths: &[PathBuf]) -> Result<Self> {
        for path in paths {
            super::workspace::open(path)?;
        }
        Ok(Self)
    }
    pub fn is_open(&mut self) -> Result<bool> {
        Ok(false)
    }
    pub fn close(&mut self) -> Result<()> {
        Ok(())
    }
}
