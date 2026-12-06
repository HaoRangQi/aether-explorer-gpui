use std::io::{Read, Seek, Write};

use aether_plugin_sdk::v02::{ArchiveEntry, ArchiveEntryKind, PluginError, failed, io_error};
use zip::{ZipWriter, result::ZipError, write::SimpleFileOptions};

pub fn codec_error(error: ZipError) -> PluginError {
    match error {
        ZipError::Io(error) => io_error(error),
        error => failed(error.to_string()),
    }
}

pub fn write_entry<W: Write + Seek>(
    zip: &mut ZipWriter<W>,
    entry: &ArchiveEntry,
    input: &mut dyn Read,
) -> Result<(), PluginError> {
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(entry.mode & 0o7777)
        .large_file(entry.size >= u64::from(u32::MAX));
    match entry.kind {
        ArchiveEntryKind::Directory => zip.add_directory(format!("{}/", entry.name), options).map_err(codec_error),
        ArchiveEntryKind::Symlink => {
            let target = entry.link_target.as_deref().ok_or_else(|| failed("missing archive link text"))?;
            zip.add_symlink(&entry.name, target, options).map_err(codec_error)
        }
        ArchiveEntryKind::File => {
            zip.start_file(&entry.name, options).map_err(codec_error)?;
            let bytes = std::io::copy(input, zip).map_err(io_error)?;
            if bytes != entry.size {
                return Err(failed("archive source size changed"));
            }
            Ok(())
        }
    }
}
