mod encode;

use aether_plugin_sdk::v02::{
    ArchiveContext, ArchiveEntryKind, ArchiveWriter, CommandContext, EntryReader,
    Guest, PluginError, failed, host, types::Progress,
};

pub struct ZipArchive;

impl Guest for ZipArchive {
    fn activate() -> Result<(), PluginError> { Ok(()) }

    fn invoke(_: String, _: u64, _: CommandContext) -> Result<(), PluginError> {
        Err(failed("ZIP encoding requires a reviewed archive operation"))
    }

    fn invoke_archive(handler: String, request_id: u64, context: ArchiveContext) -> Result<(), PluginError> {
        if handler != "zip" { return Err(failed("unknown archive encoder handler")); }
        let output = ArchiveWriter::new(request_id, &context.output_token)?;
        let mut zip = zip::ZipWriter::new_stream(output);
        let mut completed = 0_u64;
        while let Some(entry) = host::next_entry(request_id)? {
            if entry.kind == ArchiveEntryKind::File {
                let mut reader = EntryReader::new(request_id, &entry)?;
                encode::write_entry(&mut zip, &entry, &mut reader)?;
                reader.finish()?;
                completed = completed.checked_add(entry.size).ok_or_else(|| failed("archive size overflow"))?;
            } else {
                encode::write_entry(&mut zip, &entry, &mut std::io::empty())?;
                host::finish_entry(request_id, &entry.token)?;
            }
            host::publish_progress(&Progress { request_id, phase: "编码 ZIP".into(), completed, total: None })?;
        }
        zip.finish().map_err(encode::codec_error)?;
        Ok(())
    }

    fn cancel(_: u64) {}
    fn deactivate() {}
}

aether_plugin_sdk::export_archive_plugin!(ZipArchive);

#[cfg(test)]
mod tests;
