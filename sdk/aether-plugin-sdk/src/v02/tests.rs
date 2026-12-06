use std::io;

use super::streams::{ReaderState, WriterState};
use super::{ErrorCode, PluginError, types::ReadChunk};

#[test]
fn writer_chunks_and_advances_only_after_exact_ack() {
    let mut writer = WriterState::new(7, "output-1").unwrap();
    let bytes = vec![42; 70_000];
    let mut calls = Vec::new();
    let count = writer
        .write_with(&bytes, |request, token, offset, chunk| {
            calls.push((request, token.to_owned(), offset, chunk.len()));
            Ok(offset + chunk.len() as u64)
        })
        .unwrap();
    assert_eq!(count, 65536);
    assert_eq!(calls, [(7, "output-1".into(), 0, 65536)]);
    assert!(writer.write_with(&bytes[..2], |_, _, _, _| Ok(0)).is_err());
    assert_eq!(writer.offset, 65536);
    assert_eq!(
        writer
            .write_with(&bytes[..2], |_, _, offset, _| Ok(offset + 2))
            .unwrap(),
        2
    );
}

#[test]
fn writer_propagates_typed_host_error_without_advancing() {
    let mut writer = WriterState::new(7, "output-1").unwrap();
    let error = writer
        .write_with(&[1], |_, _, _, _| {
            Err(PluginError {
                code: ErrorCode::Cancelled,
                message: "cancelled".into(),
            })
        })
        .unwrap_err();
    assert!(matches!(super::io_error(error).code, ErrorCode::Cancelled));
    assert_eq!(writer.offset, 0);
    assert_eq!(
        writer
            .write_with(&[], |_, _, _, _| panic!("empty write must not call host"))
            .unwrap(),
        0
    );
}

#[test]
fn reader_buffers_exact_offsets_and_requires_consumed_eof() {
    let mut reader = ReaderState::new(7, "entry-1", 3).unwrap();
    let mut out = [0; 2];
    let count = reader
        .read_with(&mut out, |request, token, offset, maximum| {
            assert_eq!((request, token, offset, maximum), (7, "entry-1", 0, 3));
            Ok(ReadChunk {
                bytes: vec![1, 2, 3],
                end_of_file: true,
            })
        })
        .unwrap();
    assert_eq!((count, out), (2, [1, 2]));
    assert!(!reader.complete());
    assert_eq!(
        reader
            .read_with(&mut out, |_, _, _, _| panic!("buffered"))
            .unwrap(),
        1
    );
    assert_eq!(out[0], 3);
    assert!(reader.complete());
    assert_eq!(
        reader
            .read_with(&mut out, |_, _, _, _| panic!("eof"))
            .unwrap(),
        0
    );
}

#[test]
fn reader_validates_empty_files_and_rejects_wrong_size_or_no_progress() {
    let mut empty = ReaderState::new(7, "empty", 0).unwrap();
    assert_eq!(
        empty
            .read_with(&mut [0], |_, _, _, max| {
                assert_eq!(max, 1);
                Ok(ReadChunk {
                    bytes: vec![],
                    end_of_file: true,
                })
            })
            .unwrap(),
        0
    );
    assert!(empty.complete());
    for chunk in [
        ReadChunk {
            bytes: vec![],
            end_of_file: false,
        },
        ReadChunk {
            bytes: vec![0; 4],
            end_of_file: true,
        },
        ReadChunk {
            bytes: vec![0],
            end_of_file: true,
        },
    ] {
        let mut reader = ReaderState::new(7, "entry-1", 3).unwrap();
        assert!(
            reader
                .read_with(&mut [0; 8], |_, _, _, _| Ok(chunk))
                .is_err()
        );
    }
    assert!(ReaderState::new(0, "entry-1", 1).is_err());
    assert!(WriterState::new(1, "").is_err());
    assert!(matches!(
        super::io_error(io::Error::other("bad")).code,
        ErrorCode::Failed
    ));
}
