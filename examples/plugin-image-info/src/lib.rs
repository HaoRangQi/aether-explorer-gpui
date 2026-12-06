mod info;

use aether_plugin_sdk::{
    CommandContext, Guest, PluginError, Progress, SelectedFileReader, failed, host,
};

pub struct ImageInfo;

impl Guest for ImageInfo {
    fn activate() -> Result<(), PluginError> {
        Ok(())
    }

    fn invoke(
        handler: String,
        request_id: u64,
        context: CommandContext,
    ) -> Result<(), PluginError> {
        if handler != "inspect" {
            return Err(failed(format!("unknown handler: {handler}")));
        }
        info::inspect(
            context.selected_files,
            |file| SelectedFileReader::new(request_id, file, info::MAX_FILE_BYTES),
            |completed, total| {
                host::publish_progress(&Progress {
                    request_id,
                    phase: "Inspecting image headers (files)".into(),
                    completed,
                    total: Some(total),
                })
            },
            |table| host::publish_table(request_id, &table),
        )
    }

    fn cancel(_request_id: u64) {}
    fn deactivate() {}
}

aether_plugin_sdk::export_plugin!(ImageInfo);
