mod parser;

use aether_plugin_sdk::{
    CommandContext, Guest, PluginError, Progress, SelectedFileReader, failed, host,
};

pub struct DataPreview;

impl Guest for DataPreview {
    fn activate() -> Result<(), PluginError> {
        Ok(())
    }

    fn invoke(
        handler: String,
        request_id: u64,
        context: CommandContext,
    ) -> Result<(), PluginError> {
        if handler != "preview" {
            return Err(failed(format!("unknown handler: {handler}")));
        }
        if context.selected_files.len() != 1 {
            return Err(failed("select exactly one CSV or JSON file"));
        }
        let file = &context.selected_files[0];
        let extension = file
            .display_name
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let reader = SelectedFileReader::new(request_id, file, 32 * 1024 * 1024)?;
        let mut published_rows = 0;
        parser::parse(&extension, reader, &file.display_name, |table| {
            published_rows += table.rows.len() as u64;
            host::publish_table(request_id, &table)?;
            host::publish_progress(&Progress {
                request_id,
                phase: "Rows loaded".into(),
                completed: published_rows,
                total: None,
            })
        })
    }

    fn cancel(_request_id: u64) {}
    fn deactivate() {}
}

aether_plugin_sdk::export_plugin!(DataPreview);
