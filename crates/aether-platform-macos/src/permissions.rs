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

pub fn full_disk_access(home: &Path) -> FullDiskAccess {
    let paths = [
        PathBuf::from("/Library/Application Support/com.apple.TCC/TCC.db"),
        home.join("Library/Application Support/com.apple.TCC"),
        home.join("Library/Application Support/com.apple.TCC/TCC.db"),
    ];
    let probes: Vec<_> = paths
        .into_iter()
        .map(|path| {
            let result = if path.file_name().is_some_and(|n| n == "com.apple.TCC") {
                std::fs::read_dir(&path).map(|_| ())
            } else {
                std::fs::File::open(&path).map(|_| ())
            };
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
    let mut c = Command::new("/usr/bin/open");
    c.arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles");
    super::workspace::run(c)
}
