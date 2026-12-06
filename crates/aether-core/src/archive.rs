use crate::{
    AppError, AppErrorKind, FileKind, ObjectIdentity, OperationContext, OutputIdentity, Result,
    fs::anchored::Source, platform::AtomicFs,
};
#[cfg(windows)]
use std::ffi::OsStr;
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};
use zip::ZipArchive;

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
#[deprecated(note = "Use operations::execute_operation_with_archive with an explicit provider")]
pub fn write_zip<W: Write + Seek>(
    _output: W,
    _sources: &[PathBuf],
    _excluded: &[PathBuf],
    _context: &OperationContext,
) -> Result<()> {
    Err(crate::operations::archive::provider_required())
}

pub(crate) fn validate_encoded_output(
    file: &File,
    mut expected: HashMap<String, crate::operations::archive::Evidence>,
    budget: crate::operations::ArchiveExecutionBudget,
    encoder: &dyn crate::operations::ArchiveEncoder,
    context: &OperationContext,
) -> Result<()> {
    use aether_plugin_protocol::ipc::ArchiveEntryKind;
    use zip::{
        read::{ArchiveOffset, Config},
        unstable::read::ZipIterable,
    };
    let mut reader = file.try_clone().map_err(zip_error)?;
    let mut layout = EncodedLayout::read(&mut reader)?;
    if layout.entries > budget.entries as u64 || layout.entries != expected.len() as u64 {
        return Err(zip_error(
            "Archive output does not contain the complete input inventory",
        ));
    }
    let mut zip = ZipIterable::try_new(
        reader,
        Config {
            archive_offset: ArchiveOffset::Known(0),
        },
    )
    .map_err(zip_error)?
    .enforce_header_consistency(true);
    if zip.len() as u64 != layout.entries {
        return Err(zip_error("Archive entry count is inconsistent"));
    }
    let files = zip.files().map_err(zip_error)?;
    let mut content = EncodedContent {
        budget,
        encoder,
        context,
        decoded_bytes: 0,
        buffer: vec![0; 65_536],
    };
    while let Some(metadata) = files.next() {
        context.cancel.check()?;
        encoder.check_authorization()?;
        let metadata = metadata.map_err(zip_error)?;
        let raw_name = metadata.name().map_err(zip_error)?.into_owned();
        let kind = if metadata.is_symlink() {
            ArchiveEntryKind::Symlink
        } else if metadata.is_dir() {
            ArchiveEntryKind::Directory
        } else {
            ArchiveEntryKind::File
        };
        let mode_type = metadata.unix_mode().unwrap_or(0) & 0o170000;
        let allowed_type = match kind {
            ArchiveEntryKind::File => matches!(mode_type, 0 | 0o100000),
            ArchiveEntryKind::Directory => matches!(mode_type, 0 | 0o040000),
            ArchiveEntryKind::Symlink => mode_type == 0o120000 && !raw_name.ends_with('/'),
        };
        if !allowed_type {
            return Err(zip_error(
                "Archive member type differs from its name or input",
            ));
        }
        let name = raw_name.strip_suffix('/').unwrap_or(&raw_name);
        if name.len() > budget.name_bytes || normalize_name(name)? != name {
            return Err(zip_error("Archive output member name is not canonical"));
        }
        let evidence = expected
            .remove(name)
            .ok_or_else(|| zip_error("Duplicate or unexpected archive output member"))?;
        if evidence.kind != kind || evidence.size != metadata.size() {
            return Err(zip_error(
                "Archive output member type or size differs from consumed input",
            ));
        }
        let span = layout.member(files.reader_mut(), &metadata)?;
        let mut entry = metadata
            .with_reader(files.reader_mut(), zip::ZipReadOptions::default())
            .map_err(zip_error)?;
        let crc = entry.crc32();
        if entry.compression() == zip::CompressionMethod::Deflated {
            let start = entry
                .data_start()
                .ok_or_else(|| zip_error("Missing archive member data offset"))?;
            let compressed_size = entry.compressed_size();
            drop(entry);
            let reader = files.reader_mut();
            reader.seek(SeekFrom::Start(start)).map_err(zip_error)?;
            let mut decoder =
                flate2::bufread::DeflateDecoder::new(BufReader::new(reader.take(compressed_size)));
            content.validate(&mut decoder, &evidence, crc)?;
            // total_in 不包含缓冲器预读后未被 Deflate 消费的字节。
            if decoder.total_in() != compressed_size {
                return Err(zip_error(
                    "Archive member contains unconsumed compressed bytes",
                ));
            }
        } else {
            content.validate(&mut entry, &evidence, crc)?;
        }
        layout.spans.push(span);
    }
    if !expected.is_empty() {
        return Err(zip_error("Archive output omitted input members"));
    }
    layout.finish()?;
    context.cancel.check()?;
    encoder.check_authorization()
}

struct EncodedContent<'a> {
    budget: crate::operations::ArchiveExecutionBudget,
    encoder: &'a dyn crate::operations::ArchiveEncoder,
    context: &'a OperationContext,
    decoded_bytes: u64,
    buffer: Vec<u8>,
}
impl EncodedContent<'_> {
    fn validate(
        &mut self,
        reader: &mut dyn Read,
        evidence: &crate::operations::archive::Evidence,
        expected_crc: u32,
    ) -> Result<()> {
        use sha2::{Digest, Sha256};
        let mut digest = Sha256::new();
        let mut crc = flate2::Crc::new();
        let mut size = 0u64;
        loop {
            self.context.cancel.check()?;
            self.encoder.check_authorization()?;
            let count = reader.read(&mut self.buffer).map_err(zip_error)?;
            if count == 0 {
                break;
            }
            size = size.checked_add(count as u64).ok_or_else(limit)?;
            self.decoded_bytes = self
                .decoded_bytes
                .checked_add(count as u64)
                .ok_or_else(limit)?;
            if size > evidence.size
                || size > self.budget.file_bytes
                || self.decoded_bytes > self.budget.input_bytes
            {
                return Err(limit());
            }
            digest.update(&self.buffer[..count]);
            crc.update(&self.buffer[..count]);
        }
        if size != evidence.size
            || <[u8; 32]>::from(digest.finalize()) != evidence.digest
            || crc.sum() != expected_crc
        {
            return Err(zip_error(
                "Archive output content differs from consumed input or its checksum",
            ));
        }
        Ok(())
    }
}

struct EncodedLayout {
    entries: u64,
    central_start: u64,
    central_next: u64,
    central_end: u64,
    spans: Vec<(u64, u64)>,
}
impl EncodedLayout {
    fn read(file: &mut File) -> Result<Self> {
        let length = file.seek(SeekFrom::End(0)).map_err(zip_error)?;
        let tail_size = length.min(65_557) as usize;
        file.seek(SeekFrom::End(-(tail_size as i64)))
            .map_err(zip_error)?;
        let mut tail = vec![0; tail_size];
        file.read_exact(&mut tail).map_err(zip_error)?;
        let offset = (0..tail_size.saturating_sub(21))
            .rev()
            .find(|&offset| {
                tail[offset..].starts_with(b"PK\x05\x06")
                    && offset + 22 + le16(&tail[offset + 20..]) as usize == tail_size
            })
            .ok_or_else(|| {
                zip_error("Archive has a missing end record or unconsumed trailing bytes")
            })?;
        let end = &tail[offset..];
        let end_position = length - tail_size as u64 + offset as u64;
        if le16(&end[4..]) != 0 || le16(&end[6..]) != 0 || le16(&end[8..]) != le16(&end[10..]) {
            return Err(zip_error("Multi-disk archive output is unsupported"));
        }
        let mut entries = le16(&end[10..]) as u64;
        let mut size = le32(&end[12..]) as u64;
        let mut start = le32(&end[16..]) as u64;
        let mut records_start = end_position;
        if entries == u16::MAX as u64 || size == u32::MAX as u64 || start == u32::MAX as u64 {
            let locator_position = end_position
                .checked_sub(20)
                .ok_or_else(|| zip_error("Missing ZIP64 locator"))?;
            let locator = read_at::<20>(file, locator_position)?;
            if !locator.starts_with(b"PK\x06\x07")
                || le32(&locator[4..]) != 0
                || le32(&locator[16..]) != 1
            {
                return Err(zip_error("Invalid ZIP64 locator"));
            }
            records_start = le64(&locator[8..]);
            let header = read_at::<56>(file, records_start)?;
            let record_size = le64(&header[4..]);
            if !header.starts_with(b"PK\x06\x06")
                || record_size < 44
                || records_start
                    .checked_add(12)
                    .and_then(|start| start.checked_add(record_size))
                    != Some(locator_position)
                || le32(&header[16..]) != 0
                || le32(&header[20..]) != 0
                || le64(&header[24..]) != le64(&header[32..])
            {
                return Err(zip_error("Invalid ZIP64 end record"));
            }
            entries = le64(&header[32..]);
            size = le64(&header[40..]);
            start = le64(&header[48..]);
        }
        if start.checked_add(size) != Some(records_start) {
            return Err(zip_error(
                "Archive central directory contains unconsumed bytes",
            ));
        }
        Ok(Self {
            entries,
            central_start: start,
            central_next: start,
            central_end: records_start,
            spans: Vec::new(),
        })
    }
    fn member(
        &mut self,
        file: &mut File,
        entry: &zip::read::ZipFileEntry<'_>,
    ) -> Result<(u64, u64)> {
        if entry.central_header_start() != self.central_next {
            return Err(zip_error("Discontinuous archive central directory"));
        }
        let central = read_at::<46>(file, self.central_next)?;
        self.central_next = self
            .central_next
            .checked_add(
                46 + le16(&central[28..]) as u64
                    + le16(&central[30..]) as u64
                    + le16(&central[32..]) as u64,
            )
            .filter(|&end| end <= self.central_end)
            .ok_or_else(|| zip_error("Archive central header exceeds its boundary"))?;
        let start = entry.header_start();
        let local = read_at::<30>(file, start)?;
        let data_start = start
            .checked_add(30 + le16(&local[26..]) as u64 + le16(&local[28..]) as u64)
            .ok_or_else(|| zip_error("Archive local header overflows"))?;
        let mut end = data_start
            .checked_add(entry.compressed_size())
            .ok_or_else(|| zip_error("Archive member span overflows"))?;
        if entry.flags().is_using_data_descriptor() {
            let descriptor = read_at::<24>(file, end)?;
            let signature = usize::from(descriptor.starts_with(b"PK\x07\x08")) * 4;
            let zip64 = has_local_zip64(file, start, &local)?
                || le32(&local[18..]) == u32::MAX
                || le32(&local[22..]) == u32::MAX
                || entry.size() >= u32::MAX as u64
                || entry.compressed_size() >= u32::MAX as u64;
            let values = &descriptor[signature..];
            let (compressed, uncompressed, size) = if zip64 {
                (le64(&values[4..]), le64(&values[12..]), 20)
            } else {
                (le32(&values[4..]) as u64, le32(&values[8..]) as u64, 12)
            };
            if le32(values) != entry.crc32()
                || compressed != entry.compressed_size()
                || uncompressed != entry.size()
            {
                return Err(zip_error(
                    "Archive data descriptor differs from the central directory",
                ));
            }
            end = end
                .checked_add((signature + size) as u64)
                .ok_or_else(|| zip_error("Archive data descriptor overflows"))?;
        }
        if end > self.central_start {
            return Err(zip_error("Archive member overlaps the central directory"));
        }
        Ok((start, end))
    }
    fn finish(mut self) -> Result<()> {
        if self.central_next != self.central_end || self.spans.len() as u64 != self.entries {
            return Err(zip_error(
                "Archive central directory contains omitted records",
            ));
        }
        self.spans.sort_unstable();
        let mut position = 0;
        for (start, end) in self.spans {
            if start != position || end < start {
                return Err(zip_error(
                    "Archive contains overlapping or unconsumed member bytes",
                ));
            }
            position = end;
        }
        if position != self.central_start {
            return Err(zip_error("Archive contains unconsumed local records"));
        }
        Ok(())
    }
}
fn read_at<const N: usize>(file: &mut File, offset: u64) -> Result<[u8; N]> {
    file.seek(SeekFrom::Start(offset)).map_err(zip_error)?;
    let mut bytes = [0; N];
    file.read_exact(&mut bytes).map_err(zip_error)?;
    Ok(bytes)
}
fn has_local_zip64(file: &mut File, start: u64, header: &[u8; 30]) -> Result<bool> {
    let offset = start
        .checked_add(30 + le16(&header[26..]) as u64)
        .ok_or_else(|| zip_error("Archive extra field offset overflows"))?;
    file.seek(SeekFrom::Start(offset)).map_err(zip_error)?;
    let mut extra = vec![0; le16(&header[28..]) as usize];
    file.read_exact(&mut extra).map_err(zip_error)?;
    let mut offset = 0;
    while offset < extra.len() {
        if extra.len() - offset < 4 {
            return Err(zip_error("Truncated archive extra field"));
        }
        let tag = le16(&extra[offset..]);
        let length = le16(&extra[offset + 2..]) as usize;
        offset = offset
            .checked_add(4 + length)
            .filter(|&end| end <= extra.len())
            .ok_or_else(|| zip_error("Truncated archive extra field payload"))?;
        if tag == 1 {
            return Ok(true);
        }
    }
    Ok(false)
}
fn le16(bytes: &[u8]) -> u16 {
    u16::from_le_bytes(bytes[..2].try_into().expect("two bytes"))
}
fn le32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().expect("four bytes"))
}
fn le64(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[..8].try_into().expect("eight bytes"))
}
