use aether_core::Result;
use std::path::{Path, PathBuf};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FullDiskAccessStatus {
    Granted,
    Denied,
    Unknown,
}
#[derive(Clone, Debug)]
pub struct PermissionProbe {
    pub path: PathBuf,
    pub readable: bool,
    pub denied: bool,
    pub detail: Option<String>,
}
#[derive(Clone, Debug)]
pub struct FullDiskAccess {
    pub status: FullDiskAccessStatus,
    pub probes: Vec<PermissionProbe>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectoryAccessStatus {
    Readable,
    Denied,
    Unavailable,
}
#[derive(Clone, Debug)]
pub struct DirectoryAccess {
    pub path: PathBuf,
    pub status: DirectoryAccessStatus,
    pub detail: Option<String>,
}
#[derive(Clone, Debug)]
pub struct FileAccessCheck {
    pub directory: Option<DirectoryAccess>,
    pub full_disk: FullDiskAccess,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrivacySettingsTarget {
    FilesAndFolders,
    FullDiskAccess,
}
impl PrivacySettingsTarget {
    pub fn url(self) -> &'static str {
        "ms-settings:privacy-broadfilesystemaccess"
    }
}
pub fn directory_access(path: &Path) -> DirectoryAccess {
    let (status, detail) = match std::fs::read_dir(path) {
        Ok(_) => (DirectoryAccessStatus::Readable, None),
        Err(error) => (
            if error.kind() == std::io::ErrorKind::PermissionDenied {
                DirectoryAccessStatus::Denied
            } else {
                DirectoryAccessStatus::Unavailable
            },
            Some(error.to_string()),
        ),
    };
    DirectoryAccess {
        path: path.into(),
        status,
        detail,
    }
}
pub fn full_disk_access(_home: &Path) -> FullDiskAccess {
    FullDiskAccess {
        status: FullDiskAccessStatus::Unknown,
        probes: Vec::new(),
    }
}
pub fn check_file_access(home: &Path, path: Option<&Path>) -> FileAccessCheck {
    FileAccessCheck {
        directory: path.map(directory_access),
        full_disk: full_disk_access(home),
    }
}
pub fn open_full_disk_access_settings() -> Result<()> {
    open_privacy_settings(PrivacySettingsTarget::FullDiskAccess)
}
pub fn open_privacy_settings(target: PrivacySettingsTarget) -> Result<()> {
    super::workspace::open_url(target.url())
}
