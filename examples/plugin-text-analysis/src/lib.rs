mod analysis;

use aether_plugin_sdk::{
    CommandContext, Guest, PluginError, Progress, SelectedFileReader, failed, host,
};

pub struct TextAnalysis;

impl Guest for TextAnalysis {
    fn activate() -> Result<(), PluginError> {
        Ok(())
    }

    fn invoke(
        handler: String,
        request_id: u64,
        context: CommandContext,
    ) -> Result<(), PluginError> {
        if handler != "analyze" {
            return Err(failed(format!("unknown handler: {handler}")));
        }
        analysis::analyze(
            context.selected_files,
            |file| SelectedFileReader::new(request_id, file, analysis::MAX_TEXT_BYTES),
            |completed, total| {
                host::publish_progress(&Progress {
                    request_id,
                    phase: "Analyzing UTF-8 text".into(),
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

aether_plugin_sdk::export_plugin!(TextAnalysis);
