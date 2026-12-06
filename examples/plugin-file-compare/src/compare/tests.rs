use super::*;
use aether_plugin_sdk::ErrorCode;
use std::io::{self, Cursor};

fn file(index: usize) -> SelectedFile {
    SelectedFile {
        token: format!("file-{index}"),
        display_name: format!("文件-{index}.bin"),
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
fn empty_and_identical_binary_streams_match_without_utf8_decoding() {
    for bytes in [vec![], vec![0, 255, 128, 1, 0], vec![0xab; 2 * 65_536 + 3]] {
        let result = compare_streams(Cursor::new(&bytes), Cursor::new(&bytes), |_| Ok(())).unwrap();
        assert_eq!(
            result,
            Comparison {
                left_bytes: bytes.len() as u64,
                right_bytes: bytes.len() as u64,
                first_difference: None
            }
        );
    }
}

#[test]
fn first_difference_is_exact_on_both_sides_of_a_64_kib_boundary() {
    let original = vec![0x80; 2 * 65_536 + 1];
    for offset in [0, 65_535, 65_536, 65_537, 131_072] {
        let mut changed = original.clone();
        changed[offset] ^= 1;
        let result =
            compare_streams(Cursor::new(&original), Cursor::new(changed), |_| Ok(())).unwrap();
        assert_eq!(result.first_difference, Some(offset as u64));
        assert_eq!(result.left_bytes, original.len() as u64);
        assert_eq!(result.right_bytes, original.len() as u64);
    }
}

#[test]
fn length_mismatch_reports_the_first_missing_byte_and_actual_sizes() {
    for (left, right, offset) in [
        (vec![], vec![0], 0),
        (vec![0], vec![], 0),
        (vec![1; 65_536], vec![1; 65_539], 65_536),
        (vec![1; 65_539], vec![1; 65_536], 65_536),
    ] {
        let result = compare_streams(Cursor::new(&left), Cursor::new(&right), |_| Ok(())).unwrap();
        assert_eq!(
            result,
            Comparison {
                left_bytes: left.len() as u64,
                right_bytes: right.len() as u64,
                first_difference: Some(offset)
            }
        );
    }
    let result =
        compare_streams(Cursor::new([1, 2]), Cursor::new([1, 9, 3, 4]), |_| Ok(())).unwrap();
    assert_eq!(result.first_difference, Some(1));
    assert_eq!((result.left_bytes, result.right_bytes), (2, 4));
}

#[test]
fn unequal_reader_chunk_sizes_do_not_create_false_differences() {
    let bytes = vec![0xff; 65_549];
    let result = compare_streams(
        Fragmented {
            source: Cursor::new(&bytes),
            maximum: 3,
        },
        Fragmented {
            source: Cursor::new(&bytes),
            maximum: 7000,
        },
        |_| Ok(()),
    )
    .unwrap();
    assert_eq!(result.first_difference, None);
    assert_eq!((result.left_bytes, result.right_bytes), (65_549, 65_549));
}

#[test]
fn unknown_size_is_bounded_and_exact_limit_is_allowed() {
    let result = compare_streams(
        io::repeat(0).take(MAX_FILE_BYTES),
        io::repeat(0).take(MAX_FILE_BYTES),
        |_| Ok(()),
    )
    .unwrap();
    assert_eq!(result.first_difference, None);
    assert_eq!(result.left_bytes, MAX_FILE_BYTES);
    let error = compare_streams(
        io::repeat(0).take(MAX_FILE_BYTES + 1),
        Cursor::new([]),
        |_| Ok(()),
    )
    .unwrap_err();
    assert!(matches!(error.code, ErrorCode::ResourceLimit));
}

#[test]
fn typed_read_failures_from_either_input_survive_comparison() {
    for code in [
        ErrorCode::Cancelled,
        ErrorCode::FileChanged,
        ErrorCode::ResourceLimit,
    ] {
        let left = compare_streams(Failing(code), Cursor::new([]), |_| Ok(())).unwrap_err();
        let right = compare_streams(Cursor::new([]), Failing(code), |_| Ok(())).unwrap_err();
        assert_eq!(
            std::mem::discriminant(&left.code),
            std::mem::discriminant(&code)
        );
        assert_eq!(
            std::mem::discriminant(&right.code),
            std::mem::discriminant(&code)
        );
        assert_eq!(right.message, "typed read failure");
    }
}

#[test]
fn comparison_publishes_names_actual_bytes_result_and_zero_based_offset() {
    let mut rows = Vec::new();
    let mut reported = 0;
    compare(
        vec![file(0), file(1)],
        |file| {
            Ok(Cursor::new(if file.token == "file-0" {
                vec![1, 2]
            } else {
                vec![1, 9, 3]
            }))
        },
        |completed, total| {
            assert_eq!(total, None);
            reported = completed;
            Ok(())
        },
        |table| {
            assert!(table.complete);
            assert_eq!(table.offset, 0);
            assert_eq!(table.columns.len(), 6);
            rows.extend(table.rows);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].cells,
        ["文件-0.bin", "文件-1.bin", "2", "3", "Different", "1"]
    );
    assert_eq!(reported, 5);
}

#[test]
fn identical_summary_has_no_difference_offset_and_known_progress_total() {
    let mut selected = vec![file(0), file(1)];
    for file in &mut selected {
        file.size = Some(3);
    }
    compare(
        selected,
        |_| Ok(Cursor::new([0, 255, 0])),
        |completed, total| {
            assert_eq!((completed, total), (6, Some(6)));
            Ok(())
        },
        |table| {
            assert_eq!(&table.rows[0].cells[2..], ["3", "3", "Identical", ""]);
            Ok(())
        },
    )
    .unwrap();
}

#[test]
fn selection_and_known_size_errors_happen_before_opening() {
    let mut too_large = file(0);
    too_large.size = Some(MAX_FILE_BYTES + 1);
    for (files, code) in [
        (Vec::new(), ErrorCode::Failed),
        (vec![file(0)], ErrorCode::Failed),
        ((0..3).map(file).collect(), ErrorCode::Failed),
        (vec![too_large, file(1)], ErrorCode::ResourceLimit),
    ] {
        let error = compare(
            files,
            |_| -> Result<Cursor<&[u8]>, PluginError> {
                panic!("invalid input must not be opened")
            },
            |_, _| Ok(()),
            |_| panic!("invalid input must not publish a result"),
        )
        .unwrap_err();
        assert_eq!(
            std::mem::discriminant(&error.code),
            std::mem::discriminant(&code)
        );
    }
}

#[test]
fn progress_and_publication_errors_end_the_invocation() {
    let error = compare(
        vec![file(0), file(1)],
        |_| Ok(Cursor::new([1])),
        |_, _| {
            Err(PluginError {
                code: ErrorCode::Cancelled,
                message: "cancelled while comparing".into(),
            })
        },
        |_| panic!("cancelled invocation must not publish"),
    )
    .unwrap_err();
    assert!(matches!(error.code, ErrorCode::Cancelled));
    assert_eq!(error.message, "cancelled while comparing");
    let error = compare(
        vec![file(0), file(1)],
        |_| Ok(Cursor::new([])),
        |_, _| Ok(()),
        |_| {
            Err(PluginError {
                code: ErrorCode::Failed,
                message: "IPC transport failed".into(),
            })
        },
    )
    .unwrap_err();
    assert_eq!(error.message, "IPC transport failed");
}
