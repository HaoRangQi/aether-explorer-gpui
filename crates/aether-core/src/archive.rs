use crate::{
    AppError, AppErrorKind, FileKind, ObjectIdentity, OperationContext, OutputIdentity, Result,
    fs::anchored::Source, platform::AtomicFs,
};
#[cfg(windows)]
use std::ffi::OsStr;
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

#[derive(Clone, Copy, Debug)]
pub struct ArchiveBudget {
    pub entries: usize,
    pub total_bytes: u64,
    pub file_bytes: u64,
}
impl Default for ArchiveBudget {
    fn default() -> Self {
        Self {
            entries: 100_000,
            total_bytes: 20 * 1024 * 1024 * 1024,
            file_bytes: 8 * 1024 * 1024 * 1024,
        }
    }
}
#[derive(Clone, Debug)]
pub struct ArchiveEntry {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}
fn zip_error(error: impl std::fmt::Display) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, format!("ZIP: {error}")).with_code("archive.invalid")
}
fn limit() -> AppError {
    AppError::new(
        AppErrorKind::ResourceLimit,
        "Archive exceeds the approved extraction budget",
    )
    .with_code("archive.limit")
}

pub fn list_zip(path: &Path, budget: ArchiveBudget) -> Result<Vec<ArchiveEntry>> {
    let file = File::open(path).map_err(|e| AppError::from_io(&e, path))?;
    let mut zip = ZipArchive::new(file).map_err(zip_error)?;
    validated_entries(&mut zip, budget)
}
fn validated_entries<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    budget: ArchiveBudget,
) -> Result<Vec<ArchiveEntry>> {
    if zip.len() > budget.entries {
        return Err(limit());
    }
    let mut entries = Vec::with_capacity(zip.len());
    let mut seen = HashMap::<String, bool>::new();
    let mut total = 0u64;
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(zip_error)?;
        if entry
            .unix_mode()
            .is_some_and(|mode| mode & 0o170000 == 0o120000)
        {
            return Err(
                zip_error("Symbolic-link entries are not extracted").with_code("archive.symlink")
            );
        }
        let name = normalize_name(&entry.name().map_err(zip_error)?)?;
        let key = collision_key(&name);
        if seen.insert(key.clone(), entry.is_dir()).is_some() {
            return Err(zip_error("Duplicate archive destination").with_code("archive.duplicate"));
        }
        for prefix in parents(&name) {
            if seen.get(&collision_key(prefix)) == Some(&false) {
                return Err(zip_error("An archive file is also used as a directory")
                    .with_code("archive.duplicate"));
            }
        }
        if !entry.is_dir()
            && seen
                .keys()
                .any(|other| other.starts_with(&format!("{key}/")))
        {
            return Err(zip_error("An archive file is also used as a directory")
                .with_code("archive.duplicate"));
        }
        total = total.checked_add(entry.size()).ok_or_else(limit)?;
        if entry.size() > budget.file_bytes || total > budget.total_bytes {
            return Err(limit());
        }
        entries.push(ArchiveEntry {
            name,
            size: entry.size(),
            is_dir: entry.is_dir(),
        });
    }
    Ok(entries)
}
#[cfg(windows)]
fn collision_key(name: &str) -> String {
    name.to_lowercase()
}
#[cfg(not(windows))]
fn collision_key(name: &str) -> String {
    name.to_owned()
}
fn normalize_name(name: &str) -> Result<String> {
    if name.is_empty() || name.starts_with('/') || name.contains('\0') || name.contains('\\') {
        return Err(
            zip_error("Archive name is not a relative path").with_code("archive.unsafe_path")
        );
    }
    let mut segments = Vec::new();
    for component in name.split('/') {
        if component == ".." {
            return Err(
                zip_error("Parent path components are forbidden").with_code("archive.unsafe_path")
            );
        }
        if component.is_empty() || component == "." {
            continue;
        }
        if segments.is_empty() && component.contains(':') {
            return Err(
                zip_error("Drive-prefixed paths are forbidden").with_code("archive.unsafe_path")
            );
        }
        #[cfg(windows)]
        crate::validate_child_name(OsStr::new(component))
            .map_err(|error| zip_error(error.detail).with_code("archive.unsafe_path"))?;
        segments.push(component);
    }
    if segments.is_empty() {
        return Err(zip_error("Archive entry has no name"));
    }
    Ok(segments.join("/"))
}
fn parents(name: &str) -> impl Iterator<Item = &str> {
    name.match_indices('/').map(|(index, _)| &name[..index])
}
pub fn extract_zip<A: AtomicFs>(
    archive: &Path,
    output_dir: &Path,
    budget: ArchiveBudget,
    atomic: &A,
    context: &OperationContext,
) -> Result<Vec<OutputIdentity>> {
    let source = Source::open(archive, None)?;
    let root = atomic.open_root(output_dir)?;
    let output = atomic.directory_path(&root)?;
    extract_zip_anchored(source, &root, &output, budget, atomic, context)
}
pub(crate) fn extract_zip_anchored<A: AtomicFs>(
    source: Source,
    root: &A::Dir,
    output_dir: &Path,
    budget: ArchiveBudget,
    atomic: &A,
    context: &OperationContext,
) -> Result<Vec<OutputIdentity>> {
    context.cancel.check()?;
    let file = source
        .file
        .as_ref()
        .ok_or_else(|| zip_error("Archive must be a regular file"))?
        .try_clone()
        .map_err(|error| AppError::from_io(&error, &source.path))?;
    let mut zip = ZipArchive::new(file).map_err(zip_error)?;
    let entries = validated_entries(&mut zip, budget)?;
    let mut outputs = Vec::new();
    let mut total = 0u64;
    let result = (|| -> Result<()> {
        for (index, entry) in entries.iter().enumerate() {
            context.cancel.check()?;
            let parts: Vec<_> = entry.name.split('/').collect();
            let parent_count = parts.len() - usize::from(!entry.is_dir);
            let mut handles = Vec::new();
            let mut current_path = output_dir.to_owned();
            for part in &parts[..parent_count] {
                context.cancel.check()?;
                let parent = handles.last().unwrap_or(root);
                current_path.push(part);
                let child = match atomic.open_child_no_follow(parent, part.as_ref()) {
                    Ok(child) => child,
                    Err(error) if error.kind == AppErrorKind::NotFound => {
                        match atomic.create_new_dir(parent, part.as_ref()) {
                            Ok(child) => {
                                outputs.push(OutputIdentity {
                                    path: current_path.clone(),
                                    identity: atomic.identity_at(parent, part.as_ref())?,
                                });
                                child
                            }
                            Err(error) if error.kind == AppErrorKind::Conflict => {
                                atomic.open_child_no_follow(parent, part.as_ref())?
                            }
                            Err(error) => return Err(error),
                        }
                    }
                    Err(error) => return Err(error),
                };
                handles.push(child);
            }
            if entry.is_dir {
                continue;
            }
            let parent = handles.last().unwrap_or(root);
            let name = parts.last().expect("entry name");
            let path = current_path.join(name);
            let mut output = atomic.create_new_file(parent, name.as_ref())?;
            let mut input = zip.by_index(index).map_err(zip_error)?;
            let mut file_bytes = 0u64;
            let mut buffer = vec![0; 1024 * 1024];
            let write = (|| -> Result<()> {
                loop {
                    context.cancel.check()?;
                    let count = input.read(&mut buffer).map_err(zip_error)?;
                    if count == 0 {
                        break;
                    }
                    file_bytes = file_bytes.checked_add(count as u64).ok_or_else(limit)?;
                    total = total.checked_add(count as u64).ok_or_else(limit)?;
                    if file_bytes > budget.file_bytes || total > budget.total_bytes {
                        return Err(limit());
                    }
                    output
                        .write_all(&buffer[..count])
                        .map_err(|e| AppError::from_io(&e, &path))?;
                }
                output
                    .sync_all()
                    .map_err(|e| AppError::from_io(&e, &path))?;
                Ok(())
            })();
            outputs.push(OutputIdentity {
                path: path.clone(),
                identity: ObjectIdentity::from_file(&output)?,
            });
            write?;
        }
        source.check()?;
        Ok(())
    })();
    // Directory revisions change while their children are created; record the final revision.
    for output in &mut outputs {
        if output.identity.kind == FileKind::Directory
            && let Ok(current) = ObjectIdentity::read(&output.path)
            && current.same_object(&output.identity)
        {
            output.identity = current;
        }
    }
    if let Err(mut error) = result {
        let cleanup = crate::operations::staging::cleanup_owned(&outputs, atomic, root, output_dir);
        if !cleanup.is_empty() {
            error.code = "CleanupPending".into();
            error
                .detail
                .push_str(&format!("; {} outputs could not be cleaned", cleanup.len()));
        }
        return Err(error);
    }
    Ok(outputs)
}
pub fn write_zip<W: Write + Seek>(
    output: W,
    sources: &[PathBuf],
    excluded: &[PathBuf],
    context: &OperationContext,
) -> Result<()> {
    let mut sources = sources
        .iter()
        .map(|path| Source::open(path, None))
        .collect::<Result<Vec<_>>>()?;
    write_zip_sources(output, &mut sources, excluded, context)
}
pub(crate) fn write_zip_sources<W: Write + Seek>(
    output: W,
    sources: &mut [Source],
    excluded: &[PathBuf],
    context: &OperationContext,
) -> Result<()> {
    context.cancel.check()?;
    let exclusions = excluded
        .iter()
        .map(|path| resolved_parent_path(path))
        .collect::<Result<Vec<_>>>()?;
    let resolved = sources
        .iter()
        .map(|source| resolved_parent_path(&source.path))
        .collect::<Result<Vec<_>>>()?;
    let mut zip = ZipWriter::new(output);
    let mut names = HashSet::new();
    for (source, actual) in sources.iter_mut().zip(resolved) {
        let name = source
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                AppError::new(
                    AppErrorKind::Unsupported,
                    "ZIP filenames must be valid UTF-8",
                )
            })?
            .to_owned();
        add_zip(
            &mut zip,
            source,
            &actual,
            &name,
            &exclusions,
            context,
            &mut names,
        )?;
    }
    context.cancel.check()?;
    zip.finish().map_err(zip_error)?;
    Ok(())
}
fn add_zip<W: Write + Seek>(
    zip: &mut ZipWriter<W>,
    source: &mut Source,
    actual: &Path,
    name: &str,
    excluded: &[PathBuf],
    context: &OperationContext,
    names: &mut HashSet<String>,
) -> Result<()> {
    context.cancel.check()?;
    if excluded.iter().any(|excluded| actual == excluded) {
        return Ok(());
    }
    if !names.insert(name.to_owned()) {
        return Err(zip_error("Selected inputs have duplicate archive names"));
    }
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    #[cfg(unix)]
    let options = options.unix_permissions(source.mode);
    if let Some(target) = &source.link {
        let target = target.to_str().ok_or_else(|| {
            AppError::new(
                AppErrorKind::Unsupported,
                "ZIP link targets must be valid UTF-8",
            )
        })?;
        zip.add_symlink(name, target, options).map_err(zip_error)?;
    } else if source.identity.kind == FileKind::Directory {
        let directory = source.directory()?;
        zip.add_directory(format!("{name}/"), options)
            .map_err(zip_error)?;
        for child_name in directory.entries()? {
            context.cancel.check()?;
            let child_path = actual.join(&child_name);
            if excluded.contains(&child_path) {
                continue;
            }
            let name_part = child_name.to_str().ok_or_else(|| {
                AppError::new(
                    AppErrorKind::Unsupported,
                    "ZIP filenames must be valid UTF-8",
                )
            })?;
            let mut child = Source::at(
                source.directory()?,
                &child_name,
                &source.path.join(&child_name),
                None,
            )?;
            add_zip(
                zip,
                &mut child,
                &child_path,
                &format!("{name}/{name_part}"),
                excluded,
                context,
                names,
            )?;
        }
    } else {
        zip.start_file(name, options).map_err(zip_error)?;
        let file = source.file.as_mut().expect("regular source file");
        let mut buffer = vec![0; 1024 * 1024];
        loop {
            context.cancel.check()?;
            let count = file
                .read(&mut buffer)
                .map_err(|error| AppError::from_io(&error, &source.path))?;
            if count == 0 {
                break;
            }
            zip.write_all(&buffer[..count]).map_err(zip_error)?;
        }
    }
    source.check()
}
fn resolved_parent_path(path: &Path) -> Result<PathBuf> {
    let parent = path
        .parent()
        .ok_or_else(|| zip_error("Archive input has no parent"))?;
    let parent = parent
        .canonicalize()
        .map_err(|error| AppError::from_io(&error, parent))?;
    Ok(parent.join(
        path.file_name()
            .ok_or_else(|| zip_error("Archive input has no name"))?,
    ))
}
