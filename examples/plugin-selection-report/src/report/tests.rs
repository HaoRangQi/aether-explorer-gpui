use super::*;
use aether_plugin_sdk::ErrorCode;

fn file(name: &str, size: Option<u64>) -> SelectedFile {
    SelectedFile {
        token: "opaque-selection-token".into(),
        display_name: name.into(),
        size,
    }
}

fn tables(files: Vec<SelectedFile>) -> Result<Vec<TableUpdate>, PluginError> {
    let mut updates = Vec::new();
    report(files, |update| {
        updates.push(update);
        Ok(())
    })?;
    Ok(updates)
}

#[test]
fn reports_unicode_extensions_unknown_sizes_and_real_summary() {
    let updates = tables(vec![
        file("报告.数据.CSV", Some(12)),
        file(".gitignore", None),
        file("README", Some(0)),
        file(".config.json", Some(7)),
        file("trailing.", None),
    ])
    .unwrap();
    let rows = &updates[0].rows;
    assert_eq!(rows[0].cells, ["报告.数据.CSV", "csv", "12", "1", "0"]);
    assert_eq!(rows[1].cells, [".gitignore", "", "未知", "1", "1"]);
    assert_eq!(rows[2].cells, ["README", "", "0", "1", "0"]);
    assert_eq!(rows[3].cells[1], "json");
    assert_eq!(rows[4].cells[1], "");
    assert_eq!(rows[5].id, "summary");
    assert_eq!(rows[5].cells, ["合计", "", "19", "5", "2"]);
    assert!(updates[0].complete);
}

#[test]
fn totals_do_not_overflow_u64_and_unknown_is_never_counted_as_zero() {
    let updates = tables(vec![
        file("one", Some(u64::MAX)),
        file("two", Some(u64::MAX)),
        file("unknown", None),
    ])
    .unwrap();
    assert_eq!(updates[0].rows[3].cells[2], "36893488147419103230");
    assert_eq!(updates[0].rows[2].cells[2], "未知");
    assert_eq!(updates[0].rows[3].cells[4], "1");
}

#[test]
fn max_selection_streams_contiguous_batches_with_a_final_summary() {
    let updates = tables(
        (0..MAX_FILES)
            .map(|index| file(&format!("文件-{index}.txt"), Some(index as u64)))
            .collect(),
    )
    .unwrap();
    let mut offset = 0;
    for update in &updates {
        assert_eq!(update.offset, offset);
        assert!(update.rows.len() <= 128);
        assert!(update.rows.iter().all(|row| row.cells.len() == 5));
        offset += update.rows.len() as u64;
    }
    assert_eq!(offset, 1025);
    assert_eq!(updates.last().unwrap().rows.last().unwrap().id, "summary");
    assert!(updates.last().unwrap().complete);
    assert!(
        updates[..updates.len() - 1]
            .iter()
            .all(|table| !table.complete)
    );
}

#[test]
fn escaping_heavy_names_stay_inside_the_frame_text_budget() {
    let name = format!("{}文.txt", "\u{0000}".repeat(MAX_CELL_BYTES - 7));
    let updates = tables((0..60).map(|_| file(&name, None)).collect()).unwrap();
    assert!(updates.len() > 1);
    for table in updates {
        let bytes = table
            .rows
            .iter()
            .flat_map(|row| &row.cells)
            .map(String::len)
            .sum::<usize>();
        assert!(bytes <= BATCH_TEXT_BYTES);
    }
}

#[test]
fn empty_or_oversized_selection_is_rejected_before_publishing() {
    let error = tables(Vec::new()).unwrap_err();
    assert!(matches!(error.code, ErrorCode::Failed));
    let error = tables((0..=MAX_FILES).map(|_| file("x", Some(1))).collect()).unwrap_err();
    assert!(matches!(error.code, ErrorCode::ResourceLimit));
}

#[test]
fn overlarge_cells_and_total_output_are_typed_resource_limits() {
    for files in [
        vec![file(&"文".repeat(MAX_CELL_BYTES / 3 + 1), None)],
        (0..MAX_FILES)
            .map(|_| file(&"x".repeat(TABLE_TEXT_BYTES / MAX_FILES + 1), None))
            .collect(),
    ] {
        let mut complete = false;
        let error = report(files, |update| {
            complete |= update.complete;
            Ok(())
        })
        .unwrap_err();
        assert!(matches!(error.code, ErrorCode::ResourceLimit));
        assert!(!complete);
    }
}

#[test]
fn publish_cancellation_is_preserved_and_stops_later_batches() {
    let mut calls = 0;
    let error = report((0..129).map(|_| file("x", None)).collect(), |_| {
        calls += 1;
        Err(PluginError {
            code: ErrorCode::Cancelled,
            message: "cancelled by user".into(),
        })
    })
    .unwrap_err();
    assert!(matches!(error.code, ErrorCode::Cancelled));
    assert_eq!(calls, 1);
}
