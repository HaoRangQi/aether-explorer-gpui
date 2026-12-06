use super::*;
use aether_plugin_sdk::ErrorCode;
use std::io::{self, Cursor};

fn file(index: usize) -> SelectedFile {
    SelectedFile {
        token: format!("file-{index}"),
        display_name: format!("文本-{index}.txt"),
        size: None,
    }
}

struct Fragmented<R> {
    source: R,
    maximum: usize,
}

impl<R: Read> Read for Fragmented<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let maximum = buffer.len().min(self.maximum);
        self.source.read(&mut buffer[..maximum])
    }
}

struct Failing(ErrorCode);

impl Read for Failing {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other(PluginError {
            code: self.0,
            message: "typed read failure".into(),
        }))
    }
}

#[test]
fn counts_empty_text_and_final_lines_without_newlines() {
    for (text, expected) in [
        ("", (0, 0, 0, 0, 0, 0)),
        ("abc", (3, 3, 1, 1, 0, 0)),
        ("abc\n", (4, 4, 1, 1, 1, 0)),
        ("\n\n", (2, 2, 0, 2, 2, 0)),
        ("a\r\nb\nlast", (9, 9, 3, 3, 1, 1)),
        ("one\rtwo", (7, 7, 2, 1, 0, 0)),
    ] {
        let stats = summarize(Cursor::new(text), |_| Ok(())).unwrap();
        assert_eq!(
            stats,
            Statistics {
                bytes: expected.0,
                characters: expected.1,
                words: expected.2,
                lines: expected.3,
                lf: expected.4,
                crlf: expected.5,
            },
            "input {text:?}"
        );
    }
}

#[test]
fn counts_unicode_scalars_words_and_crlf_across_one_byte_reads() {
    let text = "你好 世界\r\nRust 🦀\n末行";
    let stats = summarize(
        Fragmented {
            source: Cursor::new(text),
            maximum: 1,
        },
        |_| Ok(()),
    )
    .unwrap();
    assert_eq!(
        stats,
        Statistics {
            bytes: 31,
            characters: 16,
            words: 5,
            lines: 3,
            lf: 1,
            crlf: 1,
        }
    );
    let stats = summarize(Cursor::new("a\u{2003}b\t e\u{301}"), |_| Ok(())).unwrap();
    assert_eq!((stats.characters, stats.words), (7, 3));
}

#[test]
fn utf8_split_at_the_64_kib_boundary_is_not_rejected() {
    let text = format!("{}界\r\n tail", "a".repeat(65_535));
    let mut completed = 0;
    let stats = summarize(Cursor::new(&text), |bytes| {
        assert!(bytes > completed);
        completed = bytes;
        Ok(())
    })
    .unwrap();
    assert_eq!((stats.bytes, stats.characters), (65_545, 65_543));
    assert_eq!(
        (stats.words, stats.lines, stats.lf, stats.crlf),
        (2, 2, 0, 1)
    );
    assert_eq!(completed, text.len() as u64);
}

#[test]
fn invalid_or_truncated_utf8_is_an_explicit_error() {
    for bytes in [vec![0xff], vec![0xe4, 0xb8], vec![b'a', 0xc0, 0xaf]] {
        let error = summarize(Cursor::new(bytes), |_| Ok(())).unwrap_err();
        assert!(matches!(error.code, ErrorCode::Failed));
        assert!(error.message.contains("UTF-8"));
    }
}

#[test]
fn unknown_size_is_bounded_and_exact_limit_is_allowed() {
    let stats = summarize(io::repeat(b' ').take(MAX_TEXT_BYTES), |_| Ok(())).unwrap();
    assert_eq!(stats.bytes, MAX_TEXT_BYTES);
    assert_eq!((stats.words, stats.lines), (0, 1));
    let error = summarize(io::repeat(b' ').take(MAX_TEXT_BYTES + 1), |_| Ok(())).unwrap_err();
    assert!(matches!(error.code, ErrorCode::ResourceLimit));
}

#[test]
fn typed_reader_errors_survive_the_algorithm() {
    for code in [
        ErrorCode::Cancelled,
        ErrorCode::FileChanged,
        ErrorCode::ResourceLimit,
    ] {
        let error = summarize(Failing(code), |_| Ok(())).unwrap_err();
        assert_eq!(
            std::mem::discriminant(&error.code),
            std::mem::discriminant(&code)
        );
        assert_eq!(error.message, "typed read failure");
    }
}

#[test]
fn changed_files_are_error_rows_and_other_files_are_still_analyzed() {
    let mut rows = Vec::new();
    analyze(
        (0..3).map(file).collect(),
        |file| {
            if file.token == "file-1" {
                Err(PluginError {
                    code: ErrorCode::FileChanged,
                    message: "selected file changed".into(),
                })
            } else {
                Ok(Cursor::new("你好 世界\r\nRust 🦀\n末行"))
            }
        },
        |_, _| Ok(()),
        |table| {
            assert_eq!(table.columns.len(), 8);
            rows.extend(table.rows);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(
        rows[0].cells,
        ["文本-0.txt", "31", "16", "5", "3", "1", "1", "OK"]
    );
    assert_eq!(&rows[1].cells[1..7], ["", "", "", "", "", ""]);
    assert!(rows[1].cells[7].contains("FileChanged"));
    assert_eq!(rows[2].cells[7], "OK");
}

#[test]
fn cancellation_and_progress_transport_failure_end_the_invocation() {
    let mut opened = 0;
    let error = analyze(
        vec![file(0), file(1)],
        |_| -> Result<Cursor<&[u8]>, PluginError> {
            opened += 1;
            Err(PluginError {
                code: ErrorCode::Cancelled,
                message: "cancelled".into(),
            })
        },
        |_, _| Ok(()),
        |_| panic!("cancelled invocation cannot publish completion"),
    )
    .unwrap_err();
    assert!(matches!(error.code, ErrorCode::Cancelled));
    assert_eq!(opened, 1);

    let error = analyze(
        vec![file(0), file(1)],
        |_| Ok(Cursor::new("text")),
        |_, _| {
            Err(PluginError {
                code: ErrorCode::Failed,
                message: "IPC transport failed".into(),
            })
        },
        |_| panic!("failed reporting cannot continue"),
    )
    .unwrap_err();
    assert_eq!(error.message, "IPC transport failed");
}

#[test]
fn known_oversize_is_reported_without_opening_and_selection_is_bounded() {
    let mut selected = file(0);
    selected.size = Some(MAX_TEXT_BYTES + 1);
    analyze(
        vec![selected],
        |_| -> Result<Cursor<&[u8]>, PluginError> { panic!("known oversize must not be opened") },
        |_, _| Ok(()),
        |table| {
            assert!(table.rows[0].cells[7].contains("ResourceLimit"));
            Ok(())
        },
    )
    .unwrap();
    for (files, code) in [
        (Vec::new(), ErrorCode::Failed),
        (
            (0..MAX_FILES + 1).map(file).collect(),
            ErrorCode::ResourceLimit,
        ),
    ] {
        let error = analyze(
            files,
            |_| -> Result<Cursor<&[u8]>, PluginError> {
                panic!("invalid selection must not be opened")
            },
            |_, _| Ok(()),
            |_| panic!("invalid selection must not publish"),
        )
        .unwrap_err();
        assert_eq!(
            std::mem::discriminant(&error.code),
            std::mem::discriminant(&code)
        );
    }
}

#[test]
fn rows_are_published_in_contiguous_128_row_batches() {
    let mut batches = Vec::new();
    analyze(
        (0..129).map(file).collect(),
        |_| Ok(Cursor::new("")),
        |_, _| Ok(()),
        |table| {
            batches.push((table.offset, table.rows.len(), table.complete));
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(batches, [(0, 128, false), (128, 1, true)]);
}

#[test]
fn escaped_names_and_long_unicode_cells_stay_inside_frame_limits() {
    let mut files: Vec<_> = (0..16).map(file).collect();
    for (index, file) in files.iter_mut().enumerate() {
        file.display_name = if index % 2 == 0 {
            "\0".repeat(16 * 1024)
        } else {
            "界".repeat(6000)
        };
    }
    let mut offset = 0;
    let mut batches = 0;
    analyze(
        files,
        |_| Ok(Cursor::new("text")),
        |_, _| Ok(()),
        |table| {
            assert_eq!(table.offset, offset);
            for row in &table.rows {
                assert!(row.cells.iter().all(|cell| cell.len() <= 16 * 1024));
                assert!(row.cells[0].is_char_boundary(row.cells[0].len()));
            }
            let frame = serde_json::json!({
                "protocolVersion": 1, "instanceId": "text-test", "epoch": 1, "sequence": 1,
                "message": {"direction": "plugin", "payload": {
                    "kind": "table_update", "title": table.title, "offset": table.offset, "complete": table.complete,
                    "columns": table.columns.iter().map(|column| serde_json::json!({"id": column.id, "title": column.title})).collect::<Vec<_>>(),
                    "rows": table.rows.iter().map(|row| serde_json::json!({"id": row.id, "cells": row.cells})).collect::<Vec<_>>(),
                }}
            });
            assert!(serde_json::to_vec(&frame).unwrap().len() < 1024 * 1024);
            offset += table.rows.len() as u64;
            batches += 1;
            Ok(())
        },
    ).unwrap();
    assert_eq!(offset, 16);
    assert!(batches > 1);
}

#[test]
fn publisher_errors_are_not_replaced_or_retried() {
    let mut published = 0;
    let error = analyze(
        vec![file(0)],
        |_| Ok(Cursor::new("text")),
        |_, _| Ok(()),
        |_| {
            published += 1;
            Err(PluginError {
                code: ErrorCode::Cancelled,
                message: "publication cancelled".into(),
            })
        },
    )
    .unwrap_err();
    assert_eq!(published, 1);
    assert!(matches!(error.code, ErrorCode::Cancelled));
    assert_eq!(error.message, "publication cancelled");
}
