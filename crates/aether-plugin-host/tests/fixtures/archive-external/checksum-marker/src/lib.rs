use std::io::Read;

use aether_plugin_sdk::{
    CommandContext, Guest, PluginError, SelectedFileReader, TableColumn, TableRow, TableUpdate,
    failed, host, reader_error,
};

pub struct Fingerprint;

impl Guest for Fingerprint {
    fn activate() -> Result<(), PluginError> {
        Ok(())
    }

    fn invoke(handler: String, request: u64, context: CommandContext) -> Result<(), PluginError> {
        let [file] = context.selected_files.as_slice() else {
            return Err(failed("select exactly one file"));
        };
        if handler != "fnv1a" {
            return Err(failed("unknown handler"));
        }
        let mut reader = SelectedFileReader::new(request, file, u64::MAX)?;
        let mut buffer = [0; 8192];
        let mut value = 0xcbf29ce484222325_u64;
        loop {
            let count = reader.read(&mut buffer).map_err(reader_error)?;
            if count == 0 {
                break;
            }
            for byte in &buffer[..count] {
                value = (value ^ u64::from(*byte)).wrapping_mul(0x100000001b3);
            }
        }
        host::publish_table(
            request,
            &TableUpdate {
                title: "Independent FNV-1a / third-party-executed".into(),
                columns: ["file", "fingerprint", "provider"]
                    .into_iter()
                    .map(|id| TableColumn {
                        id: id.into(),
                        title: id.into(),
                    })
                    .collect(),
                rows: vec![TableRow {
                    id: "result".into(),
                    cells: vec![
                        file.display_name.clone(),
                        format!("{value:016x}"),
                        "independent.checksum-marker".into(),
                    ],
                }],
                offset: 0,
                complete: true,
            },
        )
    }

    fn cancel(_: u64) {}
    fn deactivate() {}
}

aether_plugin_sdk::export_plugin!(Fingerprint);
