use super::Location;
use serde::{Deserialize, Serialize};
use std::{io, path::Path};

pub type Result<T> = std::result::Result<T, AppError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppErrorKind {
    PermissionDenied,
    NotFound,
    DiskFull,
    Busy,
    InvalidPath,
    Conflict,
    Cancelled,
    TrashUnsupported,
    Unsupported,
    Authentication,
    HostKeyUnknown,
    HostKeyChanged,
    ResourceLimit,
    SourceChanged,
    Network,
    Internal,
}

#[derive(Clone, Debug, Serialize, Deserialize, thiserror::Error)]
#[error("{kind:?}: {detail}")]
pub struct AppError {
    pub kind: AppErrorKind,
    pub detail: String,
    pub location: Option<Location>,
    pub code: String,
}

impl AppError {
    pub fn new(kind: AppErrorKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
            location: None,
            code: format!("{kind:?}"),
        }
    }
    pub fn at(mut self, path: impl AsRef<Path>) -> Self {
        self.location = Some(Location::Local(path.as_ref().to_owned()));
        self
    }
    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = code.into();
        self
    }
    pub fn from_io(error: &io::Error, path: &Path) -> Self {
        #[cfg(windows)]
        if error.raw_os_error() == Some(995) {
            return Self::new(AppErrorKind::Cancelled, "I/O operation was cancelled").at(path);
        }
        let kind = match error.kind() {
            io::ErrorKind::NotFound => AppErrorKind::NotFound,
            io::ErrorKind::PermissionDenied => AppErrorKind::PermissionDenied,
            io::ErrorKind::AlreadyExists => AppErrorKind::Conflict,
            io::ErrorKind::StorageFull => AppErrorKind::DiskFull,
            io::ErrorKind::InvalidInput => AppErrorKind::InvalidPath,
            io::ErrorKind::ResourceBusy => AppErrorKind::Busy,
            _ => AppErrorKind::Internal,
        };
        let result = Self::new(kind, error.to_string()).at(path);
        if error.kind() == io::ErrorKind::CrossesDevices {
            result.with_code("EXDEV")
        } else {
            result
        }
    }
    pub fn internal(detail: impl Into<String>) -> Self {
        Self::new(AppErrorKind::Internal, detail)
    }
}
#[cfg(feature = "rusqlite")]
impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        Self::internal(format!("Database: {error}"))
    }
}
impl From<aether_plugin_protocol::declaration::DeclarationError> for AppError {
    fn from(error: aether_plugin_protocol::declaration::DeclarationError) -> Self {
        Self::new(AppErrorKind::InvalidPath, error.detail).with_code("plugin.invalid")
    }
}
impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        Self::new(AppErrorKind::InvalidPath, format!("Invalid data: {error}"))
    }
}
