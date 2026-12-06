use std::io::{self, Read};

use aether_plugin_sdk::{
    ErrorCode, PluginError, SelectedFile, TableColumn, TableRow, TableUpdate, failed, reader_error,
};

pub(super) const MAX_FILE_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Debug, Eq, PartialEq)]
struct Comparison {
    left_bytes: u64,
    right_bytes: u64,
    first_difference: Option<u64>,
}

fn compare_streams(
    mut left: impl Read,
    mut right: impl Read,
    mut progress: impl FnMut(u64) -> Result<(), PluginError>,
) -> Result<Comparison, PluginError> {
    let mut result = Comparison {
        left_bytes: 0,
        right_bytes: 0,
        first_difference: None,
    };
    let mut left_buffer = [0; 64 * 1024];
    let mut right_buffer = [0; 64 * 1024];
    let mut offset = 0;
    loop {
        let left_count = read_block(&mut left, &mut left_buffer, result.left_bytes)?;
        let right_count = read_block(&mut right, &mut right_buffer, result.right_bytes)?;
        if left_count == 0 && right_count == 0 {
            break;
        }
        if result.first_difference.is_none() {
            let common = left_count.min(right_count);
            let difference = left_buffer[..common]
                .iter()
                .zip(&right_buffer[..common])
                .position(|(left, right)| left != right)
                .or_else(|| (left_count != right_count).then_some(common));
            result.first_difference = difference.map(|index| offset + index as u64);
        }
        result.left_bytes += left_count as u64;
        result.right_bytes += right_count as u64;
        offset += left_count.max(right_count) as u64;
        progress(result.left_bytes + result.right_bytes)?;
    }
    Ok(result)
}

fn read_block(
    reader: &mut impl Read,
    buffer: &mut [u8],
    previous_bytes: u64,
) -> Result<usize, PluginError> {
    let maximum = buffer
        .len()
        .min((MAX_FILE_BYTES - previous_bytes + 1) as usize);
    let mut length = 0;
    while length < maximum {
        let count = match reader.read(&mut buffer[length..maximum]) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            result => result.map_err(reader_error)?,
        };
        if count == 0 {
            break;
        }
        length += count;
        if previous_bytes + length as u64 > MAX_FILE_BYTES {
            return Err(limit_error());
        }
    }
    Ok(length)
}

pub(super) fn compare<R: Read>(
    files: Vec<SelectedFile>,
    mut open: impl FnMut(&SelectedFile) -> Result<R, PluginError>,
    mut progress: impl FnMut(u64, Option<u64>) -> Result<(), PluginError>,
    mut publish: impl FnMut(TableUpdate) -> Result<(), PluginError>,
) -> Result<(), PluginError> {
    if files.len() != 2 {
        return Err(failed("select exactly two local regular files"));
    }
    if files
        .iter()
        .any(|file| file.size.is_some_and(|size| size > MAX_FILE_BYTES))
    {
        return Err(limit_error());
    }
    let total = files[0]
        .size
        .zip(files[1].size)
        .map(|(left, right)| left + right);
    let result = compare_streams(open(&files[0])?, open(&files[1])?, |completed| {
        progress(completed, total)
    })?;
    publish(TableUpdate {
        title: "File comparison".into(),
        columns: [
            ("first-file", "First file"),
            ("second-file", "Second file"),
            ("first-bytes", "First bytes"),
            ("second-bytes", "Second bytes"),
            ("result", "Result"),
            ("first-difference", "First difference (byte offset)"),
        ]
        .into_iter()
        .map(|(id, title)| TableColumn {
            id: id.into(),
            title: title.into(),
        })
        .collect(),
        offset: 0,
        rows: vec![TableRow {
            id: "comparison".into(),
            cells: vec![
                bounded(files[0].display_name.clone()),
                bounded(files[1].display_name.clone()),
                result.left_bytes.to_string(),
                result.right_bytes.to_string(),
                if result.first_difference.is_some() {
                    "Different"
                } else {
                    "Identical"
                }
                .into(),
                result
                    .first_difference
                    .map(|offset| offset.to_string())
                    .unwrap_or_default(),
            ],
        }],
        complete: true,
    })
}

fn bounded(mut text: String) -> String {
    if text.len() > 16 * 1024 {
        let mut end = 16 * 1024 - '…'.len_utf8();
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
        text.push('…');
    }
    text
}

fn limit_error() -> PluginError {
    PluginError {
        code: ErrorCode::ResourceLimit,
        message: "each file must be at most 128 MiB".into(),
    }
}

#[cfg(test)]
mod tests;
