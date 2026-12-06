use super::*;
use aether_plugin_sdk::ErrorCode;
use std::io::{self, Cursor};

struct Entry<'a> {
    name: &'a str,
    size: u32,
    method: u16,
    mode: u32,
}

fn entry(name: &str) -> Entry<'_> {
    Entry {
        name,
        size: 3,
        method: 0,
        mode: 0o100644,
    }
}

fn fixture(entries: &[Entry<'_>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut central = Vec::new();
    for entry in entries {
        let offset = bytes.len() as u32;
        bytes.extend_from_slice(b"PK\x03\x04");
        for value in [20_u16, 0x800, entry.method, 0, 0] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        for value in [0_u32, 3, entry.size] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&(entry.name.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(entry.name.as_bytes());
        bytes.extend_from_slice(b"abc");

        central.extend_from_slice(b"PK\x01\x02");
        for value in [0x0314_u16, 20, 0x800, entry.method, 0, 0] {
            central.extend_from_slice(&value.to_le_bytes());
        }
        for value in [0_u32, 3, entry.size] {
            central.extend_from_slice(&value.to_le_bytes());
        }
        for value in [entry.name.len() as u16, 0, 0, 0, 0] {
            central.extend_from_slice(&value.to_le_bytes());
        }
        central.extend_from_slice(&(entry.mode << 16).to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(entry.name.as_bytes());
    }
    let offset = bytes.len() as u32;
    let central_size = central.len() as u32;
    bytes.extend_from_slice(&central);
    bytes.extend_from_slice(b"PK\x05\x06");
    for value in [0_u16, 0, entries.len() as u16, entries.len() as u16] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes.extend_from_slice(&central_size.to_le_bytes());
    bytes.extend_from_slice(&offset.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes
}

fn tables(bytes: &[u8]) -> Result<Vec<TableUpdate>, PluginError> {
    let mut updates = Vec::new();
    preview(Cursor::new(bytes), |update| {
        updates.push(update);
        Ok(())
    })?;
    Ok(updates)
}

fn file(name: &str, size: Option<u64>) -> SelectedFile {
    SelectedFile {
        token: "opaque-file-token".into(),
        display_name: name.into(),
        size,
    }
}

#[test]
fn only_one_selected_zip_is_allowed_and_known_oversize_is_typed() {
    assert_eq!(
        selected_zip(&[file("档案.ZIP", None)])
            .unwrap()
            .display_name,
        "档案.ZIP"
    );
    for files in [
        vec![],
        vec![file("text.txt", None)],
        vec![file(".zip", None)],
        vec![file("a.zip", None), file("b.zip", None)],
    ] {
        assert!(matches!(
            selected_zip(&files).unwrap_err().code,
            ErrorCode::Failed
        ));
    }
    let files = [file("large.zip", Some(MAX_ARCHIVE_BYTES + 1))];
    assert!(matches!(
        selected_zip(&files).unwrap_err().code,
        ErrorCode::ResourceLimit
    ));
}

#[test]
fn lists_unicode_directories_symlinks_and_paths_as_literal_text() {
    let mut directory = entry("目录/");
    directory.mode = 0o040755;
    directory.size = 0;
    let mut link = entry("符号链接");
    link.mode = 0o120777;
    let updates = tables(&fixture(&[
        entry("目录/报告.txt"),
        directory,
        link,
        entry("../../外部.txt"),
    ]))
    .unwrap();
    let rows = &updates[0].rows;
    assert_eq!(rows[0].cells, ["目录/报告.txt", "文件", "3", "3", "Stored"]);
    assert_eq!(rows[1].cells[1], "目录");
    assert_eq!(rows[2].cells[1], "符号链接");
    assert_eq!(rows[3].cells[0], "../../外部.txt");
    assert!(updates[0].complete);
}

#[test]
fn duplicate_names_keep_every_entry_and_stable_index_ids() {
    let updates = tables(&fixture(&[entry("same.txt"), entry("same.txt")])).unwrap();
    assert_eq!(updates[0].rows.len(), 2);
    assert_eq!(updates[0].rows[0].id, "entry-0");
    assert_eq!(updates[0].rows[1].id, "entry-1");
    assert_eq!(updates[0].rows[0].cells[0], updates[0].rows[1].cells[0]);
}

#[test]
fn large_declared_uncompressed_size_does_not_trigger_decompression() {
    let mut compressed = entry("huge.bin");
    compressed.size = u32::MAX;
    compressed.method = 8;
    let updates = tables(&fixture(&[compressed])).unwrap();
    assert_eq!(updates[0].rows[0].cells[2], u32::MAX.to_string());
    assert_eq!(updates[0].rows[0].cells[3], "3");
    assert_eq!(updates[0].rows[0].cells[4], "Deflated");
}

#[test]
fn empty_archive_has_columns_and_a_complete_empty_table() {
    let updates = tables(&fixture(&[])).unwrap();
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].columns.len(), 5);
    assert!(updates[0].rows.is_empty());
    assert!(updates[0].complete);
}

#[test]
fn invalid_archives_and_broken_central_metadata_are_rejected() {
    for bytes in [vec![], b"not a zip".to_vec(), {
        let mut bytes = fixture(&[entry("file.txt")]);
        let central = bytes
            .windows(4)
            .position(|window| window == b"PK\x01\x02")
            .unwrap();
        bytes[central] = 0;
        bytes
    }] {
        assert!(matches!(
            tables(&bytes).unwrap_err().code,
            ErrorCode::Failed
        ));
    }
}

#[test]
fn ten_thousand_entries_publish_contiguous_bounded_batches() {
    let names = (0..MAX_ENTRIES)
        .map(|index| format!("文件-{index}.txt"))
        .collect::<Vec<_>>();
    let entries = names.iter().map(|name| entry(name)).collect::<Vec<_>>();
    let updates = tables(&fixture(&entries)).unwrap();
    let mut offset = 0;
    for update in &updates {
        assert_eq!(update.offset, offset);
        assert!(update.rows.len() <= 128);
        assert!(
            update
                .rows
                .iter()
                .flat_map(|row| &row.cells)
                .map(String::len)
                .sum::<usize>()
                <= BATCH_TEXT_BYTES
        );
        offset += update.rows.len() as u64;
    }
    assert_eq!(offset, 10_000);
    assert_eq!(
        updates.last().unwrap().rows.last().unwrap().id,
        "entry-9999"
    );
    assert!(updates.last().unwrap().complete);
}

#[test]
fn entry_cell_and_total_output_limits_are_typed_and_never_complete() {
    let long_name = "x".repeat(MAX_CELL_BYTES + 1);
    let total_name = "x".repeat(16 * 1024);
    for entries in [
        (0..=MAX_ENTRIES).map(|_| entry("x")).collect(),
        vec![entry(&long_name)],
        (0..(TABLE_TEXT_BYTES / total_name.len() + 1))
            .map(|_| entry(&total_name))
            .collect::<Vec<_>>(),
    ] {
        let mut complete = false;
        let error = preview(Cursor::new(fixture(&entries)), |table| {
            complete |= table.complete;
            Ok(())
        })
        .unwrap_err();
        assert!(matches!(error.code, ErrorCode::ResourceLimit));
        assert!(!complete);
    }
}

#[test]
fn unknown_input_size_cannot_read_past_the_bounded_probe() {
    let mut reader = io::repeat(0).take(MAX_ARCHIVE_BYTES + 100);
    let error = preview(&mut reader, |_| panic!("oversize input must not publish")).unwrap_err();
    assert!(matches!(error.code, ErrorCode::ResourceLimit));
    assert_eq!(reader.limit(), 99);
}

#[test]
fn typed_reader_and_publisher_errors_are_preserved() {
    struct Broken(ErrorCode);
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other(PluginError {
                code: self.0,
                message: "host stopped the read".into(),
            }))
        }
    }
    for code in [ErrorCode::Cancelled, ErrorCode::FileChanged] {
        let error = preview(Broken(code), |_| Ok(())).unwrap_err();
        assert_eq!(format!("{:?}", error.code), format!("{code:?}"));
    }
    let mut calls = 0;
    let error = preview(Cursor::new(fixture(&[entry("x")])), |_| {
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
