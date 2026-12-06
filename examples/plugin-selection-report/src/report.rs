mod table;

use aether_plugin_sdk::{ErrorCode, PluginError, SelectedFile, TableUpdate, failed};

const MAX_FILES: usize = 1024;
const MAX_CELL_BYTES: usize = 16 * 1024;
const BATCH_TEXT_BYTES: usize = 96 * 1024;
const TABLE_TEXT_BYTES: usize = 8 * 1024 * 1024;

pub(crate) fn report(
    files: Vec<SelectedFile>,
    publish: impl FnMut(TableUpdate) -> Result<(), PluginError>,
) -> Result<(), PluginError> {
    if files.is_empty() {
        return Err(failed("select at least one file"));
    }
    if files.len() > MAX_FILES {
        return Err(limited("selection report supports at most 1024 files"));
    }
    let count = files.len();
    let mut known_bytes = 0_u128;
    let mut unknown = 0;
    let mut table = table::Table::new(publish);
    for (index, file) in files.into_iter().enumerate() {
        let extension = file
            .display_name
            .rsplit_once('.')
            .filter(|(stem, extension)| !stem.is_empty() && !extension.is_empty())
            .map(|(_, extension)| extension.to_lowercase())
            .unwrap_or_default();
        let (size, missing) = match file.size {
            Some(size) => {
                known_bytes += u128::from(size);
                (size.to_string(), "0")
            }
            None => {
                unknown += 1;
                ("未知".into(), "1")
            }
        };
        table.push(
            format!("file-{index}"),
            vec![
                file.display_name,
                extension,
                size,
                "1".into(),
                missing.into(),
            ],
        )?;
    }
    table.push(
        "summary".into(),
        vec![
            "合计".into(),
            String::new(),
            known_bytes.to_string(),
            count.to_string(),
            unknown.to_string(),
        ],
    )?;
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
