use std::io::Read;

use aether_plugin_sdk::{
    CommandContext, ErrorCode, Guest, PluginError, Progress, SelectedFile, SelectedFileReader,
    TableColumn, TableRow, TableUpdate, failed, host, reader_error,
};
use sha2::{Digest, Sha256};

pub struct Checksum;

fn calculate<R: Read>(
    files: Vec<SelectedFile>,
    mut open: impl FnMut(&SelectedFile) -> Result<R, PluginError>,
    mut progress: impl FnMut(u64, Option<u64>) -> Result<(), PluginError>,
    mut publish: impl FnMut(TableUpdate) -> Result<(), PluginError>,
) -> Result<(), PluginError> {
    if files.is_empty() {
        return Err(failed("select at least one file"));
    }
    if files.len() > 10_000 {
        return Err(PluginError {
            code: ErrorCode::ResourceLimit,
            message: "at most 10000 files per invocation".into(),
        });
    }
    let columns = vec![
        TableColumn {
            id: "file".into(),
            title: "File".into(),
        },
        TableColumn {
            id: "sha256".into(),
            title: "SHA-256".into(),
        },
        TableColumn {
            id: "status".into(),
            title: "Status".into(),
        },
    ];
    let mut rows = Vec::new();
    let mut bytes = 0;
    let mut offset = 0;
    for file in files {
        let result = open(&file).and_then(|mut reader| {
            let mut digest = Sha256::new();
            let mut buffer = [0; 64 * 1024];
            let mut completed = 0;
            loop {
                let count = reader.read(&mut buffer).map_err(reader_error)?;
                if count == 0 {
                    break;
                }
                digest.update(&buffer[..count]);
                completed += count as u64;
                progress(completed, file.size)?;
            }
            Ok(format!("{:x}", digest.finalize()))
        });
        let (digest, status) = match result {
            Ok(digest) => (digest, "OK".into()),
            Err(error) if matches!(error.code, ErrorCode::Cancelled) => return Err(error),
            Err(error) => (
                String::new(),
                format!("{:?}: {}", error.code, error.message),
            ),
        };
        let cells = vec![bounded(file.display_name), digest, bounded(status)];
        let row_bytes = cells.iter().map(String::len).sum::<usize>();
        if rows.len() == 128 || bytes + row_bytes > 96 * 1024 {
            let count = rows.len();
            publish(TableUpdate {
                title: "SHA-256".into(),
                columns: columns.clone(),
                offset,
                rows: std::mem::take(&mut rows),
                complete: false,
            })?;
            offset += count as u64;
            bytes = 0;
        }
        rows.push(TableRow {
            id: format!("file-{}", offset + rows.len() as u64),
            cells,
        });
        bytes += row_bytes;
    }
    publish(TableUpdate {
        title: "SHA-256".into(),
        columns,
        offset,
        rows,
        complete: true,
    })
}

fn bounded(mut text: String) -> String {
    while text.len() > 16 * 1024 {
        text.pop();
    }
    text
}

impl Guest for Checksum {
    fn activate() -> Result<(), PluginError> {
        Ok(())
    }

    fn invoke(
        handler: String,
        request_id: u64,
        context: CommandContext,
    ) -> Result<(), PluginError> {
        if handler != "calculate" {
            return Err(failed(format!("unknown handler: {handler}")));
        }
        calculate(
            context.selected_files,
            |file| SelectedFileReader::new(request_id, file, u64::MAX),
            |completed, total| {
                host::publish_progress(&Progress {
                    request_id,
                    phase: "Computing SHA-256".into(),
                    completed,
                    total,
                })
            },
            |table| host::publish_table(request_id, &table),
        )
    }

    fn cancel(_request_id: u64) {}
    fn deactivate() {}
}

aether_plugin_sdk::export_plugin!(Checksum);

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn file(index: usize) -> SelectedFile {
        SelectedFile {
            token: format!("file-{index}"),
            display_name: format!("文件-{index}.txt"),
            size: Some(3),
        }
    }

    #[test]
    fn computes_real_hash_and_keeps_failures_without_losing_other_files() {
        let mut rows = Vec::new();
        calculate(
            vec![file(0), file(1), file(2)],
            |file| {
                if file.token == "file-1" {
                    Err(PluginError {
                        code: ErrorCode::FileUnavailable,
                        message: "file disappeared".into(),
                    })
                } else {
                    Ok(Cursor::new(b"abc"))
                }
            },
            |_, _| Ok(()),
            |table| {
                rows.extend(table.rows);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].cells[1], format!("{:x}", Sha256::digest(b"abc")));
        assert_eq!(rows[0].cells[2], "OK");
        assert!(rows[1].cells[1].is_empty());
        assert!(rows[1].cells[2].contains("file disappeared"));
        assert_eq!(rows[2].cells[2], "OK");
    }

    #[test]
    fn large_selection_is_published_in_contiguous_bounded_batches() {
        let mut offset = 0;
        let mut updates = 0;
        let mut complete = false;
        calculate(
            (0..129).map(file).collect(),
            |_| Ok(Cursor::new(b"")),
            |_, _| Ok(()),
            |table| {
                assert_eq!(table.offset, offset);
                assert!(table.rows.len() <= 128);
                assert_eq!(table.columns[1].id, "sha256");
                offset += table.rows.len() as u64;
                complete = table.complete;
                updates += 1;
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(offset, 129);
        assert_eq!(updates, 2);
        assert!(complete);
    }

    #[test]
    fn cancellation_stops_the_whole_invocation() {
        let mut opens = 0;
        let result = calculate(
            vec![file(0), file(1)],
            |_| -> Result<Cursor<&[u8]>, PluginError> {
                opens += 1;
                Err(PluginError {
                    code: ErrorCode::Cancelled,
                    message: "cancelled".into(),
                })
            },
            |_, _| Ok(()),
            |_| panic!("cancelled results must not complete"),
        );
        assert!(matches!(result.unwrap_err().code, ErrorCode::Cancelled));
        assert_eq!(opens, 1);
    }
}
