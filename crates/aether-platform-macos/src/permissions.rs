use aether_core::Result;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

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
        match self {
            Self::FilesAndFolders => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders"
            }
            Self::FullDiskAccess => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles"
            }
        }
    }
}

/// 检查指定目录的实际读取能力，不将结果等同于 TCC 授权状态。
pub fn directory_access(path: &Path) -> DirectoryAccess {
    let result =
        std::fs::read_dir(path).and_then(|mut entries| entries.next().transpose().map(|_| ()));
    let status = match &result {
        Ok(()) => DirectoryAccessStatus::Readable,
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            DirectoryAccessStatus::Denied
        }
        Err(_) => DirectoryAccessStatus::Unavailable,
    };
    DirectoryAccess {
        path: path.to_owned(),
        status,
        detail: result.err().map(|error| error.to_string()),
    }
}

pub fn check_file_access(home: &Path, directory: Option<&Path>) -> FileAccessCheck {
    FileAccessCheck {
        directory: directory.map(directory_access),
        full_disk: full_disk_access(home),
    }
}

pub fn full_disk_access(home: &Path) -> FullDiskAccess {
    // 隔离的权限流程只检查夹具目录，不尝试打开真实隐私数据库。
    #[cfg(feature = "test-support")]
    if testing::capturing() {
        return FullDiskAccess {
            status: FullDiskAccessStatus::Unknown,
            probes: Vec::new(),
        };
    }
    let paths = [
        PathBuf::from("/Library/Application Support/com.apple.TCC/TCC.db"),
        home.join("Library/Application Support/com.apple.TCC/TCC.db"),
    ];
    let probes: Vec<_> = paths
        .into_iter()
        .map(|path| {
            // 仅打开受保护文件，不读取内容。能列出父目录不能证明 FDA 有效。
            let result = std::fs::File::open(&path).map(|_| ());
            let readable = result.is_ok();
            let denied = result
                .as_ref()
                .err()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied);
            PermissionProbe {
                path,
                readable,
                denied,
                detail: result.err().map(|e| e.to_string()),
            }
        })
        .collect();
    let status = if probes.iter().any(|p| p.readable) {
        FullDiskAccessStatus::Granted
    } else if probes.iter().any(|p| p.denied) {
        FullDiskAccessStatus::Denied
    } else {
        FullDiskAccessStatus::Unknown
    };
    FullDiskAccess { status, probes }
}

pub fn open_full_disk_access_settings() -> Result<()> {
    open_privacy_settings(PrivacySettingsTarget::FullDiskAccess)
}

pub fn open_privacy_settings(target: PrivacySettingsTarget) -> Result<()> {
    #[cfg(feature = "test-support")]
    if testing::capture(target) {
        return Ok(());
    }
    let mut c = Command::new("/usr/bin/open");
    c.arg(target.url());
    super::workspace::run(c)
}

#[cfg(feature = "test-support")]
pub mod testing {
    use super::PrivacySettingsTarget;
    use std::sync::Mutex;
    static CAPTURED: Mutex<Option<Vec<PrivacySettingsTarget>>> = Mutex::new(None);

    pub fn start_capture() {
        *CAPTURED.lock().unwrap() = Some(Vec::new());
    }

    pub(super) fn capturing() -> bool {
        CAPTURED.lock().unwrap().is_some()
    }

    pub fn finish_capture() -> Vec<PrivacySettingsTarget> {
        CAPTURED.lock().unwrap().take().unwrap_or_default()
    }

    pub(super) fn capture(target: PrivacySettingsTarget) -> bool {
        let mut captured = CAPTURED.lock().unwrap();
        if let Some(captured) = captured.as_mut() {
            captured.push(target);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_directory_probe_does_not_claim_full_disk_access() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(
            directory_access(root.path()).status,
            DirectoryAccessStatus::Readable
        );
        std::fs::write(root.path().join("file.txt"), b"sample").unwrap();
        assert_eq!(
            directory_access(root.path()).status,
            DirectoryAccessStatus::Readable
        );
        assert_eq!(
            directory_access(&root.path().join("missing")).status,
            DirectoryAccessStatus::Unavailable
        );
        assert_eq!(
            directory_access(&root.path().join("file.txt")).status,
            DirectoryAccessStatus::Unavailable
        );
    }

    #[test]
    fn privacy_targets_keep_folder_access_separate_from_full_disk_access() {
        assert!(
            PrivacySettingsTarget::FilesAndFolders
                .url()
                .ends_with("Privacy_FilesAndFolders")
        );
        assert!(
            PrivacySettingsTarget::FullDiskAccess
                .url()
                .ends_with("Privacy_AllFiles")
        );
    }
}
