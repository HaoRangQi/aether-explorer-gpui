use aether_plugin_sdk::{
    CommandContext, Guest, PluginError, Progress, TableColumn, TableRow, TableUpdate, failed, host,
};

pub struct StreamRecovery;

fn table(rows: usize, cell_bytes: usize) -> TableUpdate {
    TableUpdate {
        title: "Selection report".into(),
        columns: vec![TableColumn {
            id: "value".into(),
            title: "Value".into(),
        }],
        offset: 0,
        rows: (0..rows)
            .map(|index| TableRow {
                id: format!("row-{index}"),
                cells: vec!["x".repeat(cell_bytes)],
            })
            .collect(),
        complete: true,
    }
}

impl Guest for StreamRecovery {
    fn activate() -> Result<(), PluginError> {
        Ok(())
    }

    fn invoke(
        handler: String,
        request_id: u64,
        _context: CommandContext,
    ) -> Result<(), PluginError> {
        let rejected = match handler.as_str() {
            "rows" => host::publish_table(request_id, &table(129, 1)),
            "cell" => host::publish_table(request_id, &table(1, 16 * 1024 + 1)),
            "frame" => host::publish_table(request_id, &table(128, 9000)),
            "progress" => host::publish_progress(&Progress {
                request_id,
                phase: "Preparing report".into(),
                completed: 2,
                total: Some(1),
            }),
            _ => return Err(failed("unknown handler")),
        };
        if rejected.is_ok() {
            return Err(failed("invalid output was unexpectedly accepted"));
        }
        host::publish_progress(&Progress {
            request_id,
            phase: "Corrected report".into(),
            completed: 1,
            total: Some(1),
        })?;
        let mut corrected = table(128, 1);
        corrected.complete = false;
        host::publish_table(request_id, &corrected)?;
        let mut final_batch = table(1, 1);
        final_batch.offset = 128;
        final_batch.rows[0].id = "row-128".into();
        final_batch.rows[0].cells[0] = format!("Recovered after {handler} rejection");
        host::publish_table(request_id, &final_batch)
    }

    fn cancel(_request_id: u64) {}
    fn deactivate() {}
}

aether_plugin_sdk::export_plugin!(StreamRecovery);
