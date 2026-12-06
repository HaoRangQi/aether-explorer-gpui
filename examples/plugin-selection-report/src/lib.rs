mod report;

use aether_plugin_sdk::{CommandContext, Guest, PluginError, failed, host};

pub struct SelectionReport;

impl Guest for SelectionReport {
    fn activate() -> Result<(), PluginError> {
        Ok(())
    }

    fn invoke(
        handler: String,
        request_id: u64,
        context: CommandContext,
    ) -> Result<(), PluginError> {
        if handler != "report" {
            return Err(failed(format!("unknown handler: {handler}")));
        }
        report::report(context.selected_files, |table| {
            host::publish_table(request_id, &table)
        })
    }

    fn cancel(_request_id: u64) {}
    fn deactivate() {}
}

aether_plugin_sdk::export_plugin!(SelectionReport);
