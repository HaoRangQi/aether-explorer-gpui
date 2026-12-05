//! 仅保存白名单字段，不读取 panic payload，最多保留一份 4 KiB 记录。
use crate::AppPaths;
use aether_core::{AppError, AppErrorKind, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrashNotice {
    pub record_id: String,
    pub message: String,
    pub path: PathBuf,
    pub occurred_at_unix_seconds: u64,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    id: String,
    at: u64,
    version: String,
    source: String,
    line: u32,
    column: u32,
}
fn invalid() -> AppError {
    AppError::new(AppErrorKind::InvalidPath, "Invalid crash record")
}
fn replace_record(source: &Path, destination: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    let source: Vec<_> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination: Vec<_> = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    let replaced = unsafe {
        windows_sys::Win32::Storage::FileSystem::MoveFileExW(
            source.as_ptr(),
            destination.as_ptr(),
            windows_sys::Win32::Storage::FileSystem::MOVEFILE_REPLACE_EXISTING
                | windows_sys::Win32::Storage::FileSystem::MOVEFILE_WRITE_THROUGH,
        )
    };
    if replaced == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}
fn persist_record(logs: &Path, id: &str, bytes: &[u8]) -> std::io::Result<()> {
    let temp = logs.join(format!(".panic-{id}.tmp"));
    fs::write(&temp, bytes)?;
    let result = replace_record(&temp, &logs.join("panic.log"));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
pub fn install_panic_hook(paths: &AppPaths) -> Result<()> {
    fs::create_dir_all(&paths.logs).map_err(|e| crate::io_error(e, &paths.logs))?;
    let paths = paths.clone();
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location();
        let source = location
            .and_then(|l| std::path::Path::new(l.file()).file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");
        let record = Record {
            id: uuid::Uuid::new_v4().to_string(),
            at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            version: env!("CARGO_PKG_VERSION").into(),
            source: source.into(),
            line: location.map_or(0, |l| l.line()),
            column: location.map_or(0, |l| l.column()),
        };
        if let Ok(bytes) = serde_json::to_vec(&record) {
            let _ = persist_record(&paths.logs, &record.id, &bytes);
        }
    }));
    Ok(())
}
pub fn read_latest_crash(paths: &AppPaths) -> Result<Option<CrashNotice>> {
    let path = paths.logs.join("panic.log");
    let mut bytes = Vec::new();
    let file = match fs::File::open(&path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(crate::io_error(e, &path)),
    };
    file.take(4097)
        .read_to_end(&mut bytes)
        .map_err(|e| crate::io_error(e, &path))?;
    if bytes.len() > 4096 {
        return Err(invalid());
    }
    let record: Record = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    uuid::Uuid::parse_str(&record.id).map_err(|_| invalid())?;
    if ![&record.source, &record.version].iter().all(|s| {
        !s.is_empty()
            && s.len() < 256
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    }) {
        return Err(invalid());
    }
    Ok(Some(CrashNotice {
        message: format!(
            "Aether Explorer GPUI {}\nRust panic at {} (Unix seconds)\nSource: {}:{}:{}",
            record.version, record.at, record.source, record.line, record.column
        ),
        record_id: record.id,
        occurred_at_unix_seconds: record.at,
        path,
    }))
}
pub fn take_previous_crash(paths: &AppPaths) -> Result<Option<CrashNotice>> {
    let Some(notice) = read_latest_crash(paths)? else {
        return Ok(None);
    };
    match fs::read_to_string(paths.logs.join("panic.seen")) {
        Ok(id) if id == notice.record_id => Ok(None),
        Ok(_) => Ok(Some(notice)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Some(notice)),
        Err(e) => Err(crate::io_error(e, &paths.logs)),
    }
}
pub fn acknowledge_crash(paths: &AppPaths, record_id: &str) -> Result<()> {
    uuid::Uuid::parse_str(record_id).map_err(|_| invalid())?;
    fs::write(paths.logs.join("panic.seen"), record_id).map_err(|e| crate::io_error(e, &paths.logs))
}
pub fn latest_crash(paths: &AppPaths) -> Result<Option<PathBuf>> {
    Ok(read_latest_crash(paths)?.map(|notice| notice.path))
}

#[cfg(test)]
mod tests {
    use super::persist_record;

    #[test]
    fn later_panic_record_replaces_the_previous_record() {
        let temp = tempfile::tempdir().unwrap();
        persist_record(temp.path(), "first", b"first record").unwrap();
        persist_record(temp.path(), "second", b"second record").unwrap();
        assert_eq!(
            std::fs::read(temp.path().join("panic.log")).unwrap(),
            b"second record"
        );
    }
}
