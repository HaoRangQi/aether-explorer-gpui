mod preview;

use aether_plugin_sdk::{
    CommandContext, Guest, PluginError, Progress, SelectedFileReader, failed, host,
};

pub struct ArchivePreview;

impl Guest for ArchivePreview {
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
        let file = preview::selected_zip(&context.selected_files)?;
        // 未知大小最多多探测 1 字节，解析器仍只接受 32 MiB 以内的输入。
        let reader = SelectedFileReader::new(request_id, file, preview::MAX_ARCHIVE_BYTES + 1)?;
        let mut completed = 0;
        preview::preview(reader, |table| {
            completed += table.rows.len() as u64;
            let total = table.complete.then_some(completed);
            host::publish_progress(&Progress {
                request_id,
                phase: "读取 ZIP 目录".into(),
                completed,
                total,
            })?;
            host::publish_table(request_id, &table)
        })
    }

    fn cancel(_request_id: u64) {}
    fn deactivate() {}
}

aether_plugin_sdk::export_plugin!(ArchivePreview);
