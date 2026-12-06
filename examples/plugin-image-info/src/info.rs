mod table;

use std::io::{Cursor, Read};

use aether_plugin_sdk::{ErrorCode, PluginError, SelectedFile, TableUpdate, failed, reader_error};
use image::{ImageFormat, ImageReader, Limits};

pub(super) const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;

fn dimensions(reader: impl Read) -> Result<Vec<String>, PluginError> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(reader_error)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(limited("image file exceeds the 32 MiB input limit"));
    }
    let format = image::guess_format(&bytes).map_err(|_| failed("unrecognized image format"))?;
    let name = match format {
        ImageFormat::Png => "PNG",
        ImageFormat::Jpeg => "JPEG",
        ImageFormat::Gif => "GIF",
        ImageFormat::WebP => "WebP",
        ImageFormat::Bmp => "BMP",
        _ => {
            return Err(failed(
                "supported image formats are PNG, JPEG, GIF, WebP and BMP",
            ));
        }
    };
    let length = bytes.len();
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_FILE_BYTES);
    reader.limits(limits);
    // 只构造头部 decoder，不调用 decode 或分配 width × height 的像素缓冲。
    let (width, height) = reader.into_dimensions().map_err(|error| match error {
        image::ImageError::Limits(_) => limited("image header exceeds the parser resource limit"),
        _ => failed("invalid or unsupported image header"),
    })?;
    Ok(vec![
        name.into(),
        width.to_string(),
        height.to_string(),
        (u64::from(width) * u64::from(height)).to_string(),
        length.to_string(),
        "OK".into(),
    ])
}

pub(super) fn inspect<R: Read>(
    files: Vec<SelectedFile>,
    mut open: impl FnMut(&SelectedFile) -> Result<R, PluginError>,
    mut progress: impl FnMut(u64, u64) -> Result<(), PluginError>,
    publish: impl FnMut(TableUpdate) -> Result<(), PluginError>,
) -> Result<(), PluginError> {
    if files.is_empty() {
        return Err(failed("select at least one image file"));
    }
    if files.len() > 1024 {
        return Err(limited("image information supports at most 1024 files"));
    }
    let total = files.len() as u64;
    let mut table = table::Table::new(publish);
    for (index, file) in files.into_iter().enumerate() {
        progress(index as u64, total)?;
        let result = if file.size.is_some_and(|size| size > MAX_FILE_BYTES) {
            Err(limited("image file exceeds the 32 MiB input limit"))
        } else {
            open(&file).and_then(dimensions)
        };
        let mut cells = vec![file.display_name];
        match result {
            Ok(values) => cells.extend(values),
            Err(error)
                if matches!(
                    error.code,
                    ErrorCode::Cancelled | ErrorCode::PermissionDenied
                ) =>
            {
                return Err(error);
            }
            Err(error) => {
                cells.extend(std::iter::repeat_n(String::new(), 5));
                cells.push(format!("{:?}: {}", error.code, error.message));
            }
        }
        table.push(index, cells)?;
    }
    progress(total, total)?;
    table.finish()
}

fn limited(message: impl Into<String>) -> PluginError {
    PluginError {
        code: ErrorCode::ResourceLimit,
        message: message.into(),
    }
}

#[cfg(test)]
mod tests;
