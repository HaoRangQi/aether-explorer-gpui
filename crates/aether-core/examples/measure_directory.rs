//! Explicit local benchmark. This only reads the directory supplied by the caller.
use aether_core::{CancelToken, DirectoryEvent, RequestKey, fs::scan_local_directory};
use std::{path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: measure_directory <synthetic-directory>")?;
    let started = Instant::now();
    let mut first = None;
    let mut count = 0usize;
    let key = RequestKey {
        tab_id: 1,
        pane_id: 1,
        generation: 1,
    };
    scan_local_directory(&path, false, key, &CancelToken::new(), |event| {
        if let DirectoryEvent::Batch { entries, .. } = event {
            first.get_or_insert_with(|| started.elapsed());
            count += entries.len();
        }
        true
    })?;
    println!("entry_count,first_batch_ms,total_scan_ms");
    println!(
        "{count},{:.3},{:.3}",
        first.unwrap_or_default().as_secs_f64() * 1000.,
        started.elapsed().as_secs_f64() * 1000.
    );
    Ok(())
}
