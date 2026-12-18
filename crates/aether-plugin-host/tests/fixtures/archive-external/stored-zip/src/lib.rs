use aether_plugin_sdk::v02::{
    ArchiveContext, ArchiveEntryKind, ArchiveWriter, CommandContext, EntryReader, Guest,
    PluginError, failed, host, io_error,
};
use zip::{CompressionMethod, ZipWriter, result::ZipError, write::SimpleFileOptions};

pub struct StoredZip;

fn zip_error(error: ZipError) -> PluginError {
    match error {
        ZipError::Io(error) => io_error(error),
        other => failed(other.to_string()),
    }
}

impl Guest for StoredZip {
    fn activate() -> Result<(), PluginError> {
        Ok(())
    }

    fn invoke(_: String, _: u64, _: CommandContext) -> Result<(), PluginError> {
        Err(failed("expected an archive operation"))
    }

    fn invoke_archive(
        handler: String,
        request: u64,
        context: ArchiveContext,
    ) -> Result<(), PluginError> {
        let output = ArchiveWriter::new(request, &context.output_token)?;
        let mut zip = ZipWriter::new_stream(output);
        match handler.as_str() {
            "store" => (),
            #[cfg(feature = "probes")]
            "token-probe" | "unconsumed-probe" => {
                // 仅更新版夹具：模拟组件忽略条目错误或未消费输入就返回空归档。
                if handler == "token-probe" {
                    let _ = host::next_entry(request)?;
                    let _ = host::finish_entry(request, "invalid-test-entry");
                }
                zip.finish().map_err(zip_error)?;
                return Ok(());
            }
            _ => return Err(failed("unknown encoder")),
        }
        while let Some(entry) = host::next_entry(request)? {
            let options = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Stored)
                .unix_permissions(entry.mode & 0o7777)
                .large_file(entry.size >= u64::from(u32::MAX));
            match entry.kind {
                ArchiveEntryKind::File => {
                    let mut input = EntryReader::new(request, &entry)?;
                    zip.start_file(&entry.name, options).map_err(zip_error)?;
                    std::io::copy(&mut input, &mut zip).map_err(io_error)?;
                    input.finish()?;
                    continue;
                }
                ArchiveEntryKind::Directory => zip.add_directory(&entry.name, options),
                ArchiveEntryKind::Symlink => {
                    let target = entry
                        .link_target
                        .ok_or_else(|| failed("missing link text"))?;
                    zip.add_symlink(&entry.name, target, options)
                }
            }
            .map_err(zip_error)?;
            host::finish_entry(request, &entry.token)?;
        }
        zip.finish().map_err(zip_error)?;
        Ok(())
    }

    fn cancel(_: u64) {}
    fn deactivate() {}
}

aether_plugin_sdk::export_archive_plugin!(StoredZip);
