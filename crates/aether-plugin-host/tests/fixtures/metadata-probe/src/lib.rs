use std::io::Read;

use aether_plugin_sdk::{
    CommandContext, Guest, PluginError, SelectedFileReader, TableColumn, TableRow, TableUpdate,
    failed, host, reader_error,
};

pub struct SelectionMetadata;

impl Guest for SelectionMetadata {
    fn activate() -> Result<(), PluginError> {
        Ok(())
    }

    fn invoke(
        handler: String,
        request_id: u64,
        context: CommandContext,
    ) -> Result<(), PluginError> {
        if handler == "probe-read" {
            let file = context
                .selected_files
                .first()
                .ok_or_else(|| failed("select a file"))?;
            let mut reader = SelectedFileReader::new(request_id, file, 1024)?;
            reader.read_exact(&mut [0; 1]).map_err(reader_error)?;
            return Err(failed("file read unexpectedly succeeded"));
        }
        if handler != "metadata" {
            return Err(failed("unknown handler"));
        }
        host::publish_table(
            request_id,
            &TableUpdate {
                title: "Selection metadata".into(),
                columns: vec![
                    TableColumn {
                        id: "file".into(),
                        title: "File".into(),
                    },
                    TableColumn {
                        id: "bytes".into(),
                        title: "Bytes".into(),
                    },
                ],
                rows: context
                    .selected_files
                    .into_iter()
                    .enumerate()
                    .map(|(index, file)| TableRow {
                        id: format!("file-{index}"),
                        cells: vec![
                            file.display_name,
                            file.size.map(|size| size.to_string()).unwrap_or_default(),
                        ],
                    })
                    .collect(),
                offset: 0,
                complete: true,
            },
        )
    }

    fn cancel(_request_id: u64) {}
    fn deactivate() {}
}

aether_plugin_sdk::export_plugin!(SelectionMetadata);
