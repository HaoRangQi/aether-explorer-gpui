use std::io::{self, Read};

use aether_plugin_sdk::{
    ErrorCode, PluginError, SelectedFile, TableColumn, TableRow, TableUpdate, failed, reader_error,
};

pub(super) const MAX_TEXT_BYTES: u64 = 32 * 1024 * 1024;
const MAX_FILES: usize = 1024;
const MAX_BATCH_BYTES: usize = 96 * 1024;

#[derive(Debug, Default, Eq, PartialEq)]
struct Statistics {
    bytes: u64,
    characters: u64,
    words: u64,
    lines: u64,
    lf: u64,
    crlf: u64,
}

fn summarize(
    mut reader: impl Read,
    mut progress: impl FnMut(u64) -> Result<(), PluginError>,
) -> Result<Statistics, PluginError> {
    let mut stats = Statistics::default();
    let mut buffer = [0; 64 * 1024 + 4];
    let mut carry = 0;
    let mut in_word = false;
    let mut previous_cr = false;
    let mut final_lf = false;
    loop {
        let maximum = (MAX_TEXT_BYTES - stats.bytes + 1).min(64 * 1024) as usize;
        let count = match reader.read(&mut buffer[carry..carry + maximum]) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            result => result.map_err(reader_error)?,
        };
        if count == 0 {
            if carry != 0 {
                return Err(failed("text contains incomplete UTF-8"));
            }
            break;
        }
        stats.bytes += count as u64;
        if stats.bytes > MAX_TEXT_BYTES {
            return Err(limit_error());
        }
        let length = carry + count;
        let valid = match std::str::from_utf8(&buffer[..length]) {
            Ok(_) => length,
            Err(error) if error.error_len().is_none() => error.valid_up_to(),
            Err(_) => return Err(failed("text contains invalid UTF-8")),
        };
        let text = std::str::from_utf8(&buffer[..valid])
            .map_err(|_| failed("text contains invalid UTF-8"))?;
        for character in text.chars() {
            stats.characters += 1;
            let word = !character.is_whitespace();
            stats.words += u64::from(word && !in_word);
            in_word = word;
            if character == '\n' {
                stats.crlf += u64::from(previous_cr);
                stats.lf += u64::from(!previous_cr);
            }
            previous_cr = character == '\r';
            final_lf = character == '\n';
        }
        carry = length - valid;
        buffer.copy_within(valid..length, 0);
        progress(stats.bytes)?;
    }
    stats.lines = stats.lf + stats.crlf + u64::from(stats.bytes != 0 && !final_lf);
    Ok(stats)
}

pub(super) fn analyze<R: Read>(
    files: Vec<SelectedFile>,
    mut open: impl FnMut(&SelectedFile) -> Result<R, PluginError>,
    mut progress: impl FnMut(u64, Option<u64>) -> Result<(), PluginError>,
    mut publish: impl FnMut(TableUpdate) -> Result<(), PluginError>,
) -> Result<(), PluginError> {
    if files.is_empty() {
        return Err(failed("select at least one UTF-8 text file"));
    }
    if files.len() > MAX_FILES {
        return Err(PluginError {
            code: ErrorCode::ResourceLimit,
            message: "select at most 1024 text files".into(),
        });
    }
    let mut rows = Vec::new();
    let mut bytes = 0;
    let mut offset = 0;
    for file in files {
        let mut reporting_failed = false;
        let result = if file.size.is_some_and(|size| size > MAX_TEXT_BYTES) {
            Err(limit_error())
        } else {
            open(&file).and_then(|reader| {
                summarize(reader, |completed| {
                    let result = progress(completed, file.size);
                    reporting_failed = result.is_err();
                    result
                })
            })
        };
        let mut cells = vec![bounded(file.display_name)];
        match result {
            Ok(stats) => cells.extend([
                stats.bytes.to_string(),
                stats.characters.to_string(),
                stats.words.to_string(),
                stats.lines.to_string(),
                stats.lf.to_string(),
                stats.crlf.to_string(),
                "OK".into(),
            ]),
            Err(error)
                if reporting_failed
                    || matches!(
                        error.code,
                        ErrorCode::Cancelled | ErrorCode::PermissionDenied
                    ) =>
            {
                return Err(error);
            }
            Err(error) => {
                cells.extend(std::iter::repeat_n(String::new(), 6));
                cells.push(bounded(format!("{:?}: {}", error.code, error.message)));
            }
        }
        let row_bytes = cells.iter().map(String::len).sum::<usize>();
        if rows.len() == 128 || bytes + row_bytes > MAX_BATCH_BYTES {
            let count = rows.len() as u64;
            publish(update(offset, std::mem::take(&mut rows), false))?;
            offset += count;
            bytes = 0;
        }
        rows.push(TableRow {
            id: format!("file-{}", offset + rows.len() as u64),
            cells,
        });
        bytes += row_bytes;
    }
    publish(update(offset, rows, true))
}

fn update(offset: u64, rows: Vec<TableRow>, complete: bool) -> TableUpdate {
    TableUpdate {
        title: "Text statistics".into(),
        columns: [
            ("file", "File"),
            ("bytes", "Bytes"),
            ("characters", "Characters"),
            ("words", "Words"),
            ("lines", "Lines"),
            ("lf", "LF"),
            ("crlf", "CRLF"),
            ("status", "Status"),
        ]
        .into_iter()
        .map(|(id, title)| TableColumn {
            id: id.into(),
            title: title.into(),
        })
        .collect(),
        offset,
        rows,
        complete,
    }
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
        message: "text file exceeds the 32 MiB read limit".into(),
    }
}

#[cfg(test)]
mod tests;
