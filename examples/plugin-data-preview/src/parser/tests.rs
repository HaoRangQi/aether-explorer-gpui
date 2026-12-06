use super::*;
use aether_plugin_sdk::{ErrorCode, PluginError};

fn parse_tables(format: &str, bytes: &[u8]) -> Result<Vec<TableUpdate>, PluginError> {
    let mut updates = Vec::new();
    parse(format, bytes, "fixture", |update| {
        updates.push(update);
        Ok(())
    })?;
    Ok(updates)
}

fn cells(updates: &[TableUpdate]) -> Vec<Vec<String>> {
    updates
        .iter()
        .flat_map(|update| update.rows.iter().map(|row| row.cells.clone()))
        .collect()
}

#[test]
fn csv_preserves_quoted_commas_newlines_escaped_quotes_and_utf8() {
    let updates = parse_tables(
        "csv",
        "name,note\r\n\"张三\",\"a,b\n\"\"quoted\"\"\"\r\n".as_bytes(),
    )
    .unwrap();
    assert_eq!(updates[0].columns[0].title, "name");
    assert_eq!(cells(&updates), vec![vec!["张三", "a,b\n\"quoted\""]]);
    assert!(updates.last().unwrap().complete);
}

#[test]
fn csv_accepts_utf8_bom_before_quoted_header_even_across_reads() {
    struct Bytewise<'a>(&'a [u8]);
    impl Read for Bytewise<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            let length = buffer.len().min(1);
            self.0.read(&mut buffer[..length])
        }
    }
    let bytes = "\u{feff}\"名称\",\"note\"\r\n\"甲\",\"a,b\"\r\n".as_bytes();
    for bytewise in [false, true] {
        let reader: Box<dyn Read> = if bytewise {
            Box::new(Bytewise(bytes))
        } else {
            Box::new(bytes)
        };
        let mut tables = Vec::new();
        parse("csv", reader, "Excel export", |update| {
            tables.push(update);
            Ok(())
        })
        .unwrap();
        assert_eq!(tables[0].columns[0].title, "名称");
        assert_eq!(cells(&tables), vec![vec!["甲", "a,b"]]);
        assert!(tables.last().unwrap().complete);
    }
}

#[test]
fn csv_bom_handling_keeps_invalid_quotes_and_utf8_invalid() {
    for input in [
        b"\xef\xbb\xbf\"a\"x\n1\n".as_slice(),
        b"\xef\xbb\xbf\"a\n1\n",
        b"\xef\xbb\"a\"\n1\n",
        b"a\n\xef\xbb\xbf\"x\"\n",
    ] {
        assert!(parse_tables("csv", input).is_err());
    }
    let updates = parse_tables("csv", "a\n\u{feff}x\n".as_bytes()).unwrap();
    assert_eq!(cells(&updates), vec![vec!["\u{feff}x"]]);
}

#[test]
fn csv_bad_width_utf8_and_unclosed_quotes_return_errors() {
    for data in [b"a,b\n1\n".as_slice(), b"a\n\xff\n", b"a\n\"unterminated"] {
        assert!(parse_tables("csv", data).is_err());
    }
    assert!(parse_tables("csv", b"").is_err());
}

#[test]
fn json_arrays_have_stable_columns_and_missing_values_are_blank() {
    let updates = parse_tables("json", br#"[{"name":"one","n":1},{"n":2}]"#).unwrap();
    assert_eq!(
        updates[0]
            .columns
            .iter()
            .map(|column| column.title.as_str())
            .collect::<Vec<_>>(),
        ["n", "name"]
    );
    assert_eq!(cells(&updates), vec![vec!["1", "one"], vec!["2", ""]]);
}

#[test]
fn json_root_objects_and_arrays_of_arrays_or_scalars_work() {
    for (input, expected) in [
        (
            r#"{"first":[1,2],"second":null}"#,
            vec![vec!["first", "[1,2]"], vec!["second", "null"]],
        ),
        (r#"[[1,"x"],[2,"y"]]"#, vec![vec!["1", "x"], vec!["2", "y"]]),
        (
            r#"[true,null,"text"]"#,
            vec![vec!["true"], vec!["null"], vec!["text"]],
        ),
    ] {
        assert_eq!(
            cells(&parse_tables("json", input.as_bytes()).unwrap()),
            expected
        );
    }
}

#[test]
fn empty_json_containers_still_publish_complete_tables() {
    for input in [b"[]".as_slice(), b"{}"] {
        let updates = parse_tables("json", input).unwrap();
        assert!(updates.last().unwrap().complete);
        assert!(!updates[0].columns.is_empty());
        assert!(cells(&updates).is_empty());
    }
}

#[test]
fn json_rejects_bad_syntax_trailing_data_changed_shape_and_duplicate_keys() {
    for input in [
        "[1,]",
        "[] true",
        "1",
        "[{\"a\":1},{\"b\":2}]",
        "[[1],[2,3]]",
        "[{},1]",
        "[{\"a\":1,\"a\":2}]",
        "{\"a\":1,\"a\":2}",
    ] {
        assert!(parse_tables("json", input.as_bytes()).is_err(), "{input}");
    }
}

#[test]
fn large_cells_and_too_many_columns_are_typed_resource_errors() {
    let large = "x".repeat(MAX_CELL_BYTES + 1);
    for (format, input) in [
        ("csv", format!("a\n{large}\n")),
        ("json", format!("[\"{large}\"]")),
        (
            "csv",
            format!(
                "{}\n",
                (0..65)
                    .map(|i| format!("c{i}"))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        ),
        (
            "json",
            format!(
                "[{{{}}}]",
                (0..65)
                    .map(|i| format!("\"c{i}\":{i}"))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        ),
    ] {
        let error = parse_tables(format, input.as_bytes()).unwrap_err();
        assert!(matches!(error.code, ErrorCode::ResourceLimit), "{error}");
    }
}

#[test]
fn csv_and_json_stream_ten_thousand_rows_in_contiguous_bounded_updates() {
    for (format, input) in [
        (
            "csv",
            format!(
                "id,name\n{}",
                (0..MAX_ROWS)
                    .map(|i| format!("{i},item {i}\n"))
                    .collect::<String>()
            ),
        ),
        (
            "json",
            format!(
                "[{}]",
                (0..MAX_ROWS)
                    .map(|i| format!("{{\"id\":{i},\"name\":\"item {i}\"}}"))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        ),
    ] {
        let updates = parse_tables(format, input.as_bytes()).unwrap();
        let mut offset = 0;
        for update in &updates {
            assert_eq!(update.offset, offset);
            assert!(update.rows.len() <= 128);
            offset += update.rows.len() as u64;
        }
        assert_eq!(offset, MAX_ROWS as u64);
        assert!(updates.last().unwrap().complete);
        assert_eq!(cells(&updates).last().unwrap()[0], "9999");
    }
}

#[test]
fn row_and_total_text_budgets_reject_excess_without_marking_complete() {
    let too_many = format!("a\n{}", "1\n".repeat(MAX_ROWS + 1));
    let error = parse_tables("csv", too_many.as_bytes()).unwrap_err();
    assert!(matches!(error.code, ErrorCode::ResourceLimit));
    let too_large = format!("a\n{}", format!("{}\n", "x".repeat(16 * 1024)).repeat(513));
    let error = parse_tables("csv", too_large.as_bytes()).unwrap_err();
    assert!(matches!(error.code, ErrorCode::ResourceLimit));
}

#[test]
fn publish_failure_and_reader_cancellation_preserve_error_codes() {
    let error = parse("json", b"[1]".as_slice(), "test", |_| {
        Err(PluginError {
            code: ErrorCode::Cancelled,
            message: "cancelled".into(),
        })
    })
    .unwrap_err();
    assert!(matches!(error.code, ErrorCode::Cancelled));
    struct Cancelled;
    impl Read for Cancelled {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other(PluginError {
                code: ErrorCode::Cancelled,
                message: "cancelled".into(),
            }))
        }
    }
    for format in ["csv", "json"] {
        let error = parse(format, Cancelled, "test", |_| Ok(())).unwrap_err();
        assert!(matches!(error.code, ErrorCode::Cancelled));
    }
}
