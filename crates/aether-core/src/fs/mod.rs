#[cfg_attr(windows, path = "anchored_windows.rs")]
pub(crate) mod anchored;
#[cfg(windows)]
pub mod windows;
use crate::{
    AppError, AppErrorKind, CancelToken, DirectoryEvent, FileEntry, ObjectIdentity,
    OperationContext, Progress, RequestKey, Result,
};
use sha2::{Digest, Sha256};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    io::Read,
    path::Path,
    time::{Duration, Instant},
};

pub fn list_directory(
    path: &Path,
    show_hidden: bool,
    cancel: &CancelToken,
) -> Result<Vec<FileEntry>> {
    let mut entries = Vec::new();
    scan_local_directory(
        path,
        show_hidden,
        RequestKey {
            tab_id: 0,
            pane_id: 0,
            generation: 0,
        },
        cancel,
        |event| {
            if let DirectoryEvent::Batch { entries: batch, .. } = event {
                entries.extend(batch);
            }
            true
        },
    )?;
    Ok(entries)
}
fn is_hidden(entry: &std::fs::DirEntry) -> Result<bool> {
    if entry.file_name().as_encoded_bytes().first() == Some(&b'.') {
        return Ok(true);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        entry
            .metadata()
            .map(|meta| meta.file_attributes() & 2 != 0)
            .map_err(|error| AppError::from_io(&error, &entry.path()))
    }
    #[cfg(unix)]
    Ok(false)
}
pub fn scan_local_directory(
    path: &Path,
    show_hidden: bool,
    request: RequestKey,
    cancel: &CancelToken,
    mut sink: impl FnMut(DirectoryEvent) -> bool,
) -> Result<()> {
    let mut scan = || -> Result<()> {
        cancel.check()?;
        let directory = std::fs::read_dir(path).map_err(|e| AppError::from_io(&e, path))?;
        let mut batch = Vec::with_capacity(256);
        let mut total = 0;
        let mut warnings = Vec::new();
        for entry in directory {
            cancel.check()?;
            let entry = entry.map_err(|e| AppError::from_io(&e, path))?;
            if !show_hidden {
                match is_hidden(&entry) {
                    Ok(true) => continue,
                    Ok(false) => {}
                    Err(error) => warnings.push(error),
                }
            }
            match FileEntry::from_path(&entry.path()) {
                Ok(entry) => {
                    total += 1;
                    batch.push(entry);
                }
                Err(error) if error.kind == AppErrorKind::NotFound => {
                    warnings.push(error);
                    continue;
                }
                Err(error) => {
                    if !batch.is_empty() {
                        sink(DirectoryEvent::Batch {
                            request,
                            entries: std::mem::take(&mut batch),
                        });
                    }
                    return Err(error);
                }
            }
            if batch.len() == 256
                && !sink(DirectoryEvent::Batch {
                    request,
                    entries: std::mem::take(&mut batch),
                })
            {
                cancel.cancel();
                cancel.check()?;
            }
        }
        cancel.check()?;
        if !batch.is_empty()
            && !sink(DirectoryEvent::Batch {
                request,
                entries: batch,
            })
        {
            cancel.cancel();
            cancel.check()?;
        }
        cancel.check()?;
        sink(DirectoryEvent::Finished {
            request,
            total,
            warnings,
        });
        Ok(())
    };
    let result = scan();
    if let Err(error) = &result {
        sink(DirectoryEvent::Failed {
            request,
            error: error.clone(),
        });
    }
    result
}
pub fn metadata(path: &Path) -> Result<FileEntry> {
    FileEntry::from_path(path)
}
pub fn child_count(path: &Path, cancel: &CancelToken) -> Result<usize> {
    let mut count = 0;
    for entry in std::fs::read_dir(path).map_err(|e| AppError::from_io(&e, path))? {
        cancel.check()?;
        entry.map_err(|e| AppError::from_io(&e, path))?;
        count += 1;
    }
    Ok(count)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectorySignature {
    pub fingerprint: u64,
    pub entry_count: usize,
}
pub fn directory_signature(
    path: &Path,
    show_hidden: bool,
    cancel: &CancelToken,
) -> Result<DirectorySignature> {
    let entries = list_directory(path, show_hidden, cancel)?;
    let mut values = Vec::with_capacity(entries.len());
    for entry in &entries {
        cancel.check()?;
        let mut h = DefaultHasher::new();
        entry.name.hash(&mut h);
        if let Some(identity) = &entry.identity {
            identity.inode.hash(&mut h);
            identity.modified.hash(&mut h);
            identity.size_bytes.hash(&mut h);
        }
        values.push(h.finish());
    }
    values.sort_unstable();
    let mut hash = DefaultHasher::new();
    values.hash(&mut hash);
    Ok(DirectorySignature {
        fingerprint: hash.finish(),
        entry_count: entries.len(),
    })
}
#[derive(Clone, Debug)]
pub struct TextPreview {
    pub text: String,
    pub truncated: bool,
}
pub fn read_text_preview(path: &Path, cancel: &CancelToken) -> Result<TextPreview> {
    cancel.check()?;
    let resolved = path
        .canonicalize()
        .map_err(|e| AppError::from_io(&e, path))?;
    if sensitive_preview(path) || sensitive_preview(&resolved) {
        return Err(AppError::new(
            AppErrorKind::PermissionDenied,
            "Sensitive files are excluded from automatic text preview",
        )
        .at(path));
    }
    let mut file = std::fs::File::open(&resolved).map_err(|e| AppError::from_io(&e, path))?;
    let mut bytes = Vec::with_capacity(8193);
    file.by_ref()
        .take(8193)
        .read_to_end(&mut bytes)
        .map_err(|e| AppError::from_io(&e, path))?;
    cancel.check()?;
    let truncated = bytes.len() > 8192;
    bytes.truncate(8192);
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text.to_owned(),
        Err(error) if error.error_len().is_none() && truncated => {
            std::str::from_utf8(&bytes[..error.valid_up_to()])
                .expect("valid prefix")
                .to_owned()
        }
        Err(_) => {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "This file is not valid UTF-8 text",
            )
            .at(path));
        }
    };
    if text.contains('\0') {
        return Err(AppError::new(
            AppErrorKind::Unsupported,
            "Binary data is not shown as text",
        )
        .at(path));
    }
    Ok(TextPreview { text, truncated })
}
fn sensitive_preview(path: &Path) -> bool {
    let full = path.to_string_lossy().to_lowercase();
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    [
        ".env",
        ".envrc",
        ".npmrc",
        ".pypirc",
        ".netrc",
        "id_rsa",
        "id_dsa",
        "id_ed25519",
        "id_ecdsa",
        ".aws/credentials",
        "kubeconfig",
        ".gnupg",
    ]
    .iter()
    .any(|suffix| {
        name == *suffix || name.ends_with(&format!(".{suffix}")) || full.ends_with(suffix)
    })
}
#[derive(Clone, Debug, Default)]
pub struct DirectorySize {
    pub bytes: u64,
    pub allocated_bytes: u64,
    pub file_count: u64,
    pub directory_count: u64,
    pub skipped_count: u64,
    pub is_approximate: bool,
    pub warnings: Vec<AppError>,
}
#[derive(Clone, Copy, Debug)]
pub struct SizeBudget {
    pub directories: usize,
    pub pending: usize,
    pub files: u64,
    pub entries: usize,
    pub duration: Duration,
}
impl Default for SizeBudget {
    fn default() -> Self {
        Self {
            directories: 64,
            pending: 128,
            files: 600,
            entries: 1800,
            duration: Duration::from_millis(16),
        }
    }
}
pub fn directory_size(
    path: &Path,
    budget: Option<SizeBudget>,
    context: &OperationContext,
) -> Result<DirectorySize> {
    context.cancel.check()?;
    let root = std::fs::symlink_metadata(path).map_err(|e| AppError::from_io(&e, path))?;
    if !root.is_dir() {
        let mut result = DirectorySize {
            bytes: if root.file_type().is_symlink() {
                0
            } else {
                root.len()
            },
            file_count: u64::from(root.is_file()),
            ..Default::default()
        };
        if root.is_file() {
            match crate::os::allocated_bytes_at(path, &root) {
                Ok(bytes) => result.allocated_bytes = bytes,
                Err(error) => {
                    result.skipped_count = 1;
                    result.is_approximate = true;
                    result.warnings.push(error);
                }
            }
        }
        context.cancel.check()?;
        return Ok(result);
    }
    let start = Instant::now();
    let mut last = Instant::now();
    let mut dirs = vec![path.to_owned()];
    let mut result = DirectorySize::default();
    let mut visited = 0;
    let mut entries = 0;
    'scan: while let Some(dir) = dirs.pop() {
        context.cancel.check()?;
        if budget.is_some_and(|b| {
            visited >= b.directories
                || result.file_count >= b.files
                || entries >= b.entries
                || start.elapsed() >= b.duration
        }) {
            result.is_approximate = true;
            break;
        }
        visited += 1;
        let reader = match std::fs::read_dir(&dir) {
            Ok(reader) => reader,
            Err(e) => {
                result.skipped_count += 1;
                result.is_approximate = true;
                result.warnings.push(AppError::from_io(&e, &dir));
                continue;
            }
        };
        for entry in reader {
            context.cancel.check()?;
            entries += 1;
            if budget.is_some_and(|b| {
                result.file_count >= b.files || entries > b.entries || start.elapsed() >= b.duration
            }) {
                result.is_approximate = true;
                break 'scan;
            }
            let entry = match entry {
                Ok(entry) => entry,
                Err(e) => {
                    result.skipped_count += 1;
                    result.is_approximate = true;
                    result.warnings.push(AppError::from_io(&e, &dir));
                    continue;
                }
            };
            let meta = match std::fs::symlink_metadata(entry.path()) {
                Ok(meta) => meta,
                Err(e) => {
                    result.skipped_count += 1;
                    result.is_approximate = true;
                    result.warnings.push(AppError::from_io(&e, &entry.path()));
                    continue;
                }
            };
            if meta.file_type().is_symlink() {
                continue;
            } else if meta.is_dir() {
                result.directory_count += 1;
                if budget.is_none_or(|b| dirs.len() < b.pending) {
                    dirs.push(entry.path());
                } else {
                    result.is_approximate = true;
                }
            } else if meta.is_file() {
                result.bytes = result.bytes.saturating_add(meta.len());
                match crate::os::allocated_bytes_at(&entry.path(), &meta) {
                    Ok(bytes) => {
                        result.allocated_bytes = result.allocated_bytes.saturating_add(bytes)
                    }
                    Err(error) => {
                        result.skipped_count += 1;
                        result.is_approximate = true;
                        result.warnings.push(error);
                    }
                }
                result.file_count += 1;
            }
            if last.elapsed() >= Duration::from_millis(50) {
                context.report(Progress {
                    bytes_completed: result.bytes,
                    items_completed: result.file_count as usize,
                    phase: "Scanning".into(),
                    ..Default::default()
                });
                last = Instant::now();
            }
        }
    }
    context.cancel.check()?;
    Ok(result)
}

/// 完整统计选区；父目录已经覆盖的子项不重复累加。
pub fn selection_size(
    paths: &[std::path::PathBuf],
    context: &OperationContext,
) -> Result<DirectorySize> {
    let mut paths = paths.iter().collect::<Vec<_>>();
    paths.sort();
    paths.dedup();
    let mut ancestor: Option<&Path> = None;
    let mut total = DirectorySize::default();
    let mut succeeded = false;
    for path in paths {
        context.cancel.check()?;
        if ancestor.is_some_and(|parent| path.starts_with(parent)) {
            continue;
        }
        match directory_size(path, None, context) {
            Ok(size) => {
                succeeded = true;
                if std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir()) {
                    ancestor = Some(path);
                }
                total.bytes = total.bytes.saturating_add(size.bytes);
                total.allocated_bytes = total.allocated_bytes.saturating_add(size.allocated_bytes);
                total.file_count = total.file_count.saturating_add(size.file_count);
                total.directory_count = total.directory_count.saturating_add(size.directory_count);
                total.skipped_count = total.skipped_count.saturating_add(size.skipped_count);
                total.is_approximate |= size.is_approximate;
                total.warnings.extend(size.warnings);
            }
            Err(error) if error.kind == AppErrorKind::Cancelled => return Err(error),
            Err(error) => {
                total.is_approximate = true;
                total.skipped_count += 1;
                total.warnings.push(error);
            }
        }
    }
    context.cancel.check()?;
    if !succeeded && !total.warnings.is_empty() {
        return Err(total.warnings.remove(0));
    }
    Ok(total)
}
pub fn calculate_sha256(path: &Path, context: &OperationContext) -> Result<String> {
    context.cancel.check()?;
    let mut file = std::fs::File::open(path).map_err(|e| AppError::from_io(&e, path))?;
    let total = file.metadata().ok().map(|m| m.len());
    let mut hasher = Sha256::new();
    let mut bytes = vec![0; 1024 * 1024];
    let mut completed = 0;
    let mut last = Instant::now();
    loop {
        context.cancel.check()?;
        let n = file
            .read(&mut bytes)
            .map_err(|e| AppError::from_io(&e, path))?;
        if n == 0 {
            break;
        }
        hasher.update(&bytes[..n]);
        completed += n as u64;
        if last.elapsed() >= Duration::from_millis(50) {
            context.report(Progress {
                bytes_completed: completed,
                bytes_total: total,
                phase: "Hashing".into(),
                ..Default::default()
            });
            last = Instant::now();
        }
    }
    Ok(format!("{:x}", hasher.finalize()))
}
pub fn verify_identity(path: &Path, expected: &ObjectIdentity) -> Result<()> {
    let actual = ObjectIdentity::read(path)?;
    if &actual != expected {
        Err(AppError::new(
            AppErrorKind::SourceChanged,
            "Item changed since the operation was prepared",
        )
        .at(path))
    } else {
        Ok(())
    }
}
