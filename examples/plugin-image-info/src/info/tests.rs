use super::*;
use aether_plugin_sdk::ErrorCode;
use std::io::{self, Cursor};

fn file(index: usize) -> SelectedFile {
    SelectedFile {
        token: format!("file-{index}"),
        display_name: format!("图片-{index}.bin"),
        size: None,
    }
}

fn image_bytes(format: image::ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(13, 7)
        .write_to(&mut bytes, format)
        .unwrap();
    bytes.into_inner()
}

fn tables(files: Vec<SelectedFile>, bytes: &[u8]) -> Vec<TableUpdate> {
    let mut updates = Vec::new();
    inspect(
        files,
        |_| Ok(Cursor::new(bytes)),
        |_, _| Ok(()),
        |table| {
            updates.push(table);
            Ok(())
        },
    )
    .unwrap();
    updates
}

#[test]
fn detects_five_formats_from_content_not_the_filename() {
    for (format, name) in [
        (image::ImageFormat::Png, "PNG"),
        (image::ImageFormat::Jpeg, "JPEG"),
        (image::ImageFormat::Gif, "GIF"),
        (image::ImageFormat::WebP, "WebP"),
        (image::ImageFormat::Bmp, "BMP"),
    ] {
        let bytes = image_bytes(format);
        let updates = tables(vec![file(0)], &bytes);
        assert_eq!(updates.len(), 1);
        assert!(updates[0].complete);
        assert_eq!(updates[0].columns.len(), 7);
        assert_eq!(
            updates[0].rows[0].cells,
            [
                "图片-0.bin",
                name,
                "13",
                "7",
                "91",
                &bytes.len().to_string(),
                "OK",
            ]
        );
    }
}

#[test]
fn bad_image_is_a_per_file_error_and_later_images_still_work() {
    let bytes = image_bytes(image::ImageFormat::Png);
    let mut rows = Vec::new();
    inspect(
        vec![file(0), file(1)],
        |file| {
            Ok(Cursor::new(if file.token == "file-0" {
                vec![0, 1, 2]
            } else {
                bytes.clone()
            }))
        },
        |_, _| Ok(()),
        |table| {
            rows.extend(table.rows);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows[0].cells[1..6].iter().all(String::is_empty));
    assert!(rows[0].cells[6].contains("Failed:"));
    assert_eq!(rows[1].cells[6], "OK");
}

#[test]
fn truncated_headers_never_claim_success() {
    for bytes in [
        b"\x89PNG\r\n\x1a\n".as_slice(),
        b"GIF89a",
        b"BM\0\0",
        b"\xff\xd8\xff",
    ] {
        let updates = tables(vec![file(0)], bytes);
        assert!(updates[0].rows[0].cells[6].contains("Failed:"));
    }
}

#[test]
fn known_oversize_is_rejected_before_opening() {
    let mut selected = file(0);
    selected.size = Some(MAX_FILE_BYTES + 1);
    let mut updates = Vec::new();
    inspect(
        vec![selected],
        |_| -> Result<Cursor<Vec<u8>>, PluginError> { panic!("oversize must not open") },
        |_, _| Ok(()),
        |table| {
            updates.push(table);
            Ok(())
        },
    )
    .unwrap();
    assert!(updates[0].rows[0].cells[6].contains("ResourceLimit:"));
}

#[test]
fn unknown_size_has_a_finite_read_budget() {
    let mut updates = Vec::new();
    inspect(
        vec![file(0)],
        |_| Ok(io::repeat(0).take(MAX_FILE_BYTES + 2)),
        |_, _| Ok(()),
        |table| {
            updates.push(table);
            Ok(())
        },
    )
    .unwrap();
    assert!(updates[0].rows[0].cells[6].contains("ResourceLimit:"));
}

#[test]
fn typed_cancel_and_permission_denial_stop_before_later_files() {
    for code in [ErrorCode::Cancelled, ErrorCode::PermissionDenied] {
        let mut opens = 0;
        let error = inspect(
            vec![file(0), file(1)],
            |_| -> Result<Cursor<Vec<u8>>, PluginError> {
                opens += 1;
                Err(PluginError {
                    code,
                    message: "typed host failure".into(),
                })
            },
            |_, _| Ok(()),
            |_| panic!("must not complete"),
        )
        .unwrap_err();
        assert_eq!(
            std::mem::discriminant(&error.code),
            std::mem::discriminant(&code)
        );
        assert_eq!(opens, 1);
    }
}

#[test]
fn file_change_during_read_keeps_its_typed_status() {
    struct Changed;
    impl Read for Changed {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other(PluginError {
                code: ErrorCode::FileChanged,
                message: "selected file changed".into(),
            }))
        }
    }
    let mut updates = Vec::new();
    inspect(
        vec![file(0)],
        |_| Ok(Changed),
        |_, _| Ok(()),
        |table| {
            updates.push(table);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(
        updates[0].rows[0].cells[6],
        format!("{:?}: selected file changed", ErrorCode::FileChanged)
    );
}

#[test]
fn selection_bounds_are_checked_before_opening_or_publication() {
    for files in [Vec::new(), (0..1025).map(file).collect()] {
        assert!(
            inspect(
                files,
                |_| -> Result<Cursor<Vec<u8>>, PluginError> { panic!("invalid selection") },
                |_, _| Ok(()),
                |_| panic!("invalid selection")
            )
            .is_err()
        );
    }
}

#[test]
fn multi_batch_rows_have_stable_ids_contiguous_offsets_and_file_progress() {
    let bytes = image_bytes(image::ImageFormat::Png);
    let mut offset = 0;
    let mut count = 0;
    let mut progress = Vec::new();
    inspect(
        (0..129).map(file).collect(),
        |_| Ok(Cursor::new(&bytes)),
        |done, total| {
            progress.push((done, total));
            Ok(())
        },
        |table| {
            assert_eq!(table.offset, offset);
            assert!(table.rows.len() <= 128);
            for row in &table.rows {
                assert_eq!(row.id, format!("file-{offset}"));
                offset += 1;
            }
            assert_eq!(table.complete, offset == 129);
            count += 1;
            Ok(())
        },
    )
    .unwrap();
    assert_eq!((offset, count), (129, 2));
    assert_eq!(progress.first(), Some(&(0, 129)));
    assert_eq!(progress.last(), Some(&(129, 129)));
}

#[test]
fn progress_and_publication_errors_propagate_without_completion() {
    let bytes = image_bytes(image::ImageFormat::Png);
    let error = inspect(
        vec![file(0)],
        |_| Ok(Cursor::new(&bytes)),
        |_, _| Err(aether_plugin_sdk::failed("progress failed")),
        |_| panic!("failed progress"),
    )
    .unwrap_err();
    assert_eq!(error.message, "progress failed");
    let error = inspect(
        vec![file(0)],
        |_| Ok(Cursor::new(&bytes)),
        |_, _| Ok(()),
        |_| Err(aether_plugin_sdk::failed("publication failed")),
    )
    .unwrap_err();
    assert_eq!(error.message, "publication failed");
}

#[test]
fn output_text_budgets_bound_batches_and_reject_excess_without_completion() {
    let bytes = image_bytes(image::ImageFormat::Png);
    let mut selected = file(0);
    selected.display_name = "图".repeat(5000);
    let updates = tables(vec![selected.clone(); 10], &bytes);
    assert_eq!(updates.len(), 2);
    assert!(updates.iter().all(|table| {
        table
            .rows
            .iter()
            .flat_map(|row| &row.cells)
            .map(String::len)
            .sum::<usize>()
            <= 96 * 1024
    }));
    selected.display_name = "x".repeat(16 * 1024 + 1);
    let mut completed = false;
    for files in [
        vec![selected],
        (0..1024)
            .map(|i| {
                let mut f = file(i);
                f.display_name = "x".repeat(16 * 1024);
                f
            })
            .collect(),
    ] {
        let error = inspect(
            files,
            |_| Ok(Cursor::new(&bytes)),
            |_, _| Ok(()),
            |table| {
                completed |= table.complete;
                Ok(())
            },
        )
        .unwrap_err();
        assert!(matches!(error.code, ErrorCode::ResourceLimit));
        assert!(!completed);
    }
}
