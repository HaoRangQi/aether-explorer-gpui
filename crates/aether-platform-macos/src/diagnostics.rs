//! Private, bounded panic records. The panic payload is deliberately never read.
use crate::AppPaths;
use aether_core::{AppError, AppErrorKind, Result};
use serde::{Deserialize, Serialize};
use std::{
    ffi::{CStr, CString},
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
    },
    panic,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_READ_BYTES: u64 = 4096;
const LOG_NAMES: [&CStr; 4] = [c"panic.log", c"panic.1.log", c"panic.2.log", c"panic.3.log"];
static WRITE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrashNotice {
    pub record_id: String,
    pub message: String,
    pub path: PathBuf,
    pub occurred_at_unix_seconds: u64,
}

pub(crate) fn prepare_logs(paths: &AppPaths) -> Result<()> {
    Directory::open(paths, true).map(|_| ())
}

/// Install after resolving AppPaths. Errors are recoverable startup notices.
/// The previous hook is replaced: forwarding would expose its raw panic payload.
pub fn install_panic_hook(paths: &AppPaths) -> Result<()> {
    if std::thread::panicking() {
        return Err(invalid("Cannot install diagnostics during a panic"));
    }
    let prepared = prepare_logs(paths);
    let paths = paths.clone();
    panic::set_hook(Box::new(move |info| {
        let location = info.location();
        let source = location
            .and_then(|location| Path::new(location.file()).file_name())
            .and_then(|name| name.to_str())
            .filter(|name| safe_atom(name, 128))
            .unwrap_or("unknown");
        let record = Record {
            record_id: record_id(),
            occurred_at_unix_seconds: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            version: env!("CARGO_PKG_VERSION").into(),
            source: source.into(),
            line: location.map_or(0, |location| location.line()),
            column: location.map_or(0, |location| location.column()),
        };
        if write_record(&paths, &record).is_err() {
            // Ignore stderr errors too: a failing hook must not trigger another panic.
            let _ = std::io::stderr()
                .write_all(b"Aether Explorer could not write its private crash record.\n");
        }
    }));
    prepared
}

/// Read the unseen notice without marking it seen. A UI must acknowledge only
/// after the user has viewed and closed it.
pub fn take_previous_crash(paths: &AppPaths) -> Result<Option<CrashNotice>> {
    let Some(notice) = read_latest_crash(paths)? else {
        return Ok(None);
    };
    let Some(directory) = Directory::open(paths, false)? else {
        return Ok(Some(notice));
    };
    let seen = directory.read(c"panic.seen", 64, false)?;
    let seen = match seen {
        Some(bytes) => {
            let value = std::str::from_utf8(&bytes)
                .map_err(|_| invalid("Invalid crash acknowledgement"))?
                .trim();
            validate_id(value)?;
            Some(value.to_owned())
        }
        None => None,
    };
    Ok((seen.as_deref() != Some(notice.record_id.as_str())).then_some(notice))
}

pub fn acknowledge_crash(paths: &AppPaths, record_id: &str) -> Result<()> {
    validate_id(record_id)?;
    let _lock = WRITE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let directory =
        Directory::open(paths, true)?.ok_or_else(|| invalid("Crash directory unavailable"))?;
    directory.write(c"panic.seen", record_id.as_bytes(), false)
}

pub fn latest_crash(paths: &AppPaths) -> Result<Option<PathBuf>> {
    Ok(read_latest_crash(paths)?.map(|notice| notice.path))
}

/// Read at most 4 KiB from the tail and reconstruct the displayable report from
/// its allowlisted schema. UI callers should never copy the raw log file.
pub fn read_latest_crash(paths: &AppPaths) -> Result<Option<CrashNotice>> {
    let Some(directory) = Directory::open(paths, false)? else {
        return Ok(None);
    };
    let mut latest = None;
    for name in LOG_NAMES {
        if let Some(bytes) = directory.read(name, MAX_READ_BYTES, true)? {
            if bytes.is_empty() {
                continue;
            }
            latest = Some((name, bytes));
            break;
        }
    }
    let Some((name, bytes)) = latest else {
        return Ok(None);
    };
    let Some(line) = bytes
        .split(|byte| *byte == b'\n')
        .rev()
        .find(|line| !line.is_empty())
    else {
        return Ok(None);
    };
    let record: Record =
        serde_json::from_slice(line).map_err(|_| invalid("Crash record is unreadable"))?;
    validate_id(&record.record_id)?;
    if !safe_atom(&record.source, 128) || !safe_atom(&record.version, 64) {
        return Err(invalid("Crash record contains invalid diagnostic fields"));
    }
    Ok(Some(CrashNotice {
        message: format!(
            "Aether Explorer GPUI {}\nRust panic at {} (Unix seconds)\nSource: {}:{}:{}",
            record.version,
            record.occurred_at_unix_seconds,
            record.source,
            record.line,
            record.column
        ),
        record_id: record.record_id,
        occurred_at_unix_seconds: record.occurred_at_unix_seconds,
        path: paths.logs.join(name.to_string_lossy().as_ref()),
    }))
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    record_id: String,
    occurred_at_unix_seconds: u64,
    version: String,
    source: String,
    line: u32,
    column: u32,
}

fn write_record(paths: &AppPaths, record: &Record) -> Result<()> {
    let mut bytes =
        serde_json::to_vec(record).map_err(|_| invalid("Cannot encode crash record"))?;
    bytes.push(b'\n');
    let _lock = WRITE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let directory =
        Directory::open(paths, true)?.ok_or_else(|| invalid("Crash directory unavailable"))?;
    directory.write(LOG_NAMES[0], &bytes, true)
}

fn safe_atom(value: &str, limit: usize) -> bool {
    !value.is_empty()
        && value.len() <= limit
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn validate_id(value: &str) -> Result<()> {
    if value.len() != 36 || uuid::Uuid::parse_str(value).is_err() {
        Err(invalid("Invalid crash record identifier"))
    } else {
        Ok(())
    }
}

fn record_id() -> String {
    let mut bytes = [0u8; 16];
    // arc4random_buf has no fallible Rust RNG path that could panic inside the hook.
    unsafe { libc::arc4random_buf(bytes.as_mut_ptr().cast(), bytes.len()) };
    uuid::Builder::from_random_bytes(bytes)
        .into_uuid()
        .to_string()
}

fn invalid(detail: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, detail)
}

/// Fixed names are resolved relative to the open private directory. Symlink or
/// directory replacement cannot redirect a log write to another user file.
struct Directory(File);

impl Directory {
    fn open(paths: &AppPaths, create: bool) -> Result<Option<Self>> {
        if !paths.logs.is_absolute() {
            return Err(invalid("Crash logs require an absolute directory"));
        }
        if create {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(&paths.logs)
                .map_err(io_error)?;
        }
        let file = match fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
            .open(&paths.logs)
        {
            Ok(file) => file,
            Err(error) if !create && error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(None);
            }
            Err(error) => return Err(io_error(error)),
        };
        if file.metadata().map_err(io_error)?.uid() != unsafe { libc::geteuid() } {
            return Err(AppError::new(
                AppErrorKind::PermissionDenied,
                "Crash directory is not owned by the current user",
            ));
        }
        if create {
            file.set_permissions(fs::Permissions::from_mode(0o700))
                .map_err(io_error)?;
        }
        Ok(Some(Self(file)))
    }

    fn read(&self, name: &CStr, limit: u64, tail: bool) -> Result<Option<Vec<u8>>> {
        let descriptor = unsafe {
            libc::openat(
                self.0.as_raw_fd(),
                name.as_ptr(),
                libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK,
            )
        };
        if descriptor < 0 {
            let error = std::io::Error::last_os_error();
            return if error.kind() == std::io::ErrorKind::NotFound {
                Ok(None)
            } else {
                Err(io_error(error))
            };
        }
        let mut file = unsafe { File::from_raw_fd(descriptor) };
        let metadata = file.metadata().map_err(io_error)?;
        if !metadata.is_file()
            || metadata.uid() != unsafe { libc::geteuid() }
            || metadata.nlink() != 1
        {
            return Err(invalid("Crash record must be a private regular file"));
        }
        if metadata.len() > limit {
            if !tail {
                return Err(AppError::new(
                    AppErrorKind::ResourceLimit,
                    "Crash acknowledgement exceeds its size limit",
                ));
            }
            file.seek(SeekFrom::End(-(limit as i64)))
                .map_err(io_error)?;
        }
        let mut bytes = Vec::new();
        file.take(limit).read_to_end(&mut bytes).map_err(io_error)?;
        Ok(Some(bytes))
    }

    fn write(&self, name: &CStr, bytes: &[u8], rotate: bool) -> Result<()> {
        if bytes.len() as u64 > MAX_READ_BYTES {
            return Err(AppError::new(
                AppErrorKind::ResourceLimit,
                "Crash record exceeds its size limit",
            ));
        }
        let temporary = CString::new(format!(".crash-{}.tmp", record_id()))
            .map_err(|_| invalid("Invalid temporary crash identifier"))?;
        let descriptor = unsafe {
            libc::openat(
                self.0.as_raw_fd(),
                temporary.as_ptr(),
                libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                0o600,
            )
        };
        if descriptor < 0 {
            return Err(io_error(std::io::Error::last_os_error()));
        }
        let mut file = unsafe { File::from_raw_fd(descriptor) };
        let result = (|| {
            file.set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(io_error)?;
            file.write_all(bytes).map_err(io_error)?;
            file.sync_all().map_err(io_error)?;
            if rotate {
                for index in (1..LOG_NAMES.len()).rev() {
                    self.rename(LOG_NAMES[index - 1], LOG_NAMES[index], true)?;
                }
            }
            self.rename(&temporary, name, false)?;
            self.0.sync_all().map_err(io_error)
        })();
        if result.is_err() {
            unsafe {
                libc::unlinkat(self.0.as_raw_fd(), temporary.as_ptr(), 0);
            }
        }
        result
    }

    fn rename(&self, source: &CStr, destination: &CStr, allow_missing: bool) -> Result<()> {
        if unsafe {
            libc::renameat(
                self.0.as_raw_fd(),
                source.as_ptr(),
                self.0.as_raw_fd(),
                destination.as_ptr(),
            )
        } != 0
        {
            let error = std::io::Error::last_os_error();
            if !allow_missing || error.kind() != std::io::ErrorKind::NotFound {
                return Err(io_error(error));
            }
        }
        Ok(())
    }
}

fn io_error(error: std::io::Error) -> AppError {
    let kind = match error.kind() {
        std::io::ErrorKind::PermissionDenied => AppErrorKind::PermissionDenied,
        std::io::ErrorKind::StorageFull => AppErrorKind::DiskFull,
        _ => AppErrorKind::Internal,
    };
    AppError::new(kind, "Private crash record could not be accessed")
}
