mod compare;

use aether_plugin_sdk::{
    CommandContext, Guest, PluginError, Progress, SelectedFileReader, failed, host,
};

pub struct FileCompare;

impl Guest for FileCompare {
    fn activate() -> Result<(), PluginError> {
        Ok(())
    }

    fn invoke(
        handler: String,
        request_id: u64,
        context: CommandContext,
    ) -> Result<(), PluginError> {
        if handler != "compare" {
            return Err(failed(format!("unknown handler: {handler}")));
        }
        compare::compare(
            context.selected_files,
            |file| SelectedFileReader::new(request_id, file, compare::MAX_FILE_BYTES),
            |completed, total| {
                host::publish_progress(&Progress {
                    request_id,
                    phase: "Comparing file bytes".into(),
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

aether_plugin_sdk::export_plugin!(FileCompare);
