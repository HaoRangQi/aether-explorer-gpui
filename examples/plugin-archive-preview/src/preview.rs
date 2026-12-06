mod table;

use std::io::{Cursor, Read};

use aether_plugin_sdk::{ErrorCode, PluginError, SelectedFile, TableUpdate, failed, reader_error};
use zip::{read::Config, unstable::read::ZipIterable};

pub(crate) const MAX_ARCHIVE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_ENTRIES: usize = 10_000;
const MAX_CELL_BYTES: usize = 16 * 1024;
const BATCH_TEXT_BYTES: usize = 96 * 1024;
const TABLE_TEXT_BYTES: usize = 8 * 1024 * 1024;

pub(crate) fn selected_zip(files: &[SelectedFile]) -> Result<&SelectedFile, PluginError> {
    let [file] = files else {
        return Err(failed("select exactly one ZIP file"));
    };
    if !file
        .display_name
        .rsplit_once('.')
        .is_some_and(|(stem, extension)| !stem.is_empty() && extension.eq_ignore_ascii_case("zip"))
    {
        return Err(failed("supported file type is .zip"));
    }
    if file.size.is_some_and(|size| size > MAX_ARCHIVE_BYTES) {
        return Err(limited("ZIP archive exceeds the 32 MiB input limit"));
    }
    Ok(file)
}

pub(crate) fn preview(
    reader: impl Read,
    publish: impl FnMut(TableUpdate) -> Result<(), PluginError>,
) -> Result<(), PluginError> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_ARCHIVE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(reader_error)?;
    if bytes.len() as u64 > MAX_ARCHIVE_BYTES {
        return Err(limited("ZIP archive exceeds the 32 MiB input limit"));
    }
    // ZipArchive 按名称去重；ZipIterable 仅解析中央目录并保留每个同名条目。
    let mut archive =
        ZipIterable::try_new(Cursor::new(bytes), Config::default()).map_err(zip_error)?;
    if archive.len() > MAX_ENTRIES {
        return Err(limited("ZIP archive exceeds the 10000-entry limit"));
    }
    let mut table = table::Table::new(publish);
    for (index, entry) in archive.files().map_err(zip_error)?.enumerate() {
        let entry = entry.map_err(zip_error)?;
        let kind = if entry.is_symlink() {
            "符号链接"
        } else if entry.is_dir() {
            "目录"
        } else {
            "文件"
        };
        table.push(
            index,
            vec![
                entry.name().map_err(zip_error)?.into_owned(),
                kind.into(),
                entry.size().to_string(),
                entry.compressed_size().to_string(),
                entry.compression().to_string(),
            ],
        )?;
    }
    table.finish()
}

fn zip_error(error: zip::result::ZipError) -> PluginError {
    failed(format!("invalid ZIP archive: {error}"))
}

fn limited(message: impl Into<String>) -> PluginError {
    PluginError {
        code: ErrorCode::ResourceLimit,
        message: message.into(),
    }
}

#[cfg(test)]
mod tests;
