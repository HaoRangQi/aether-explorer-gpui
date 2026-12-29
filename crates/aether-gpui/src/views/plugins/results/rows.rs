use aether_plugin_protocol::{directory::DirectoryLayout, ipc::TableRow};

pub(super) fn project(
    rows: &[TableRow],
    filter: &str,
    sort: Option<(usize, bool)>,
    layout: Option<DirectoryLayout>,
    visible: &mut Vec<usize>,
) {
    visible.clear();
    if filter.is_empty() {
        visible.extend(0..rows.len());
    } else {
        let query = filter.to_lowercase();
        // 汉字、数字等无需为每个单元格构造小写副本。ASCII 文本共用临时缓冲区。
        let fold = query.chars().any(char::is_lowercase);
        let mut scratch = String::new();
        let mut matches = |cell: &String| {
            if !fold {
                cell.contains(&query)
            } else if cell.is_ascii() {
                scratch.clear();
                scratch.push_str(cell);
                scratch.make_ascii_lowercase();
                scratch.contains(&query)
            } else {
                cell.to_lowercase().contains(&query)
            }
        };
        visible.extend(
            rows.iter()
                .enumerate()
                .filter_map(|(i, row)| row.cells.iter().any(&mut matches).then_some(i)),
        );
    }
    let Some((column, descending)) = sort else {
        return;
    };
    let cell = |i: usize| rows[i].cells.get(column);
    if layout.is_some_and(|layout| layout.is_bytes(column)) {
        // 原表的显式目录行不是子树合计。只解析已验证的字节列，每行只解析一次。
        let bytes = |&i: &usize| cell(i).and_then(|v| v.parse::<u64>().ok());
        if descending {
            visible.sort_by_cached_key(|i| std::cmp::Reverse(bytes(i)));
        } else {
            visible.sort_by_cached_key(bytes);
        }
    } else {
        visible.sort_by(|&a, &b| {
            let order = cell(a).cmp(&cell(b));
            if descending { order.reverse() } else { order }
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use aether_plugin_protocol::ipc::TableRow;

    const LAYOUT: DirectoryLayout = DirectoryLayout {
        path: 0,
        kind: 1,
        size: 3,
        packed: Some(2),
    };

    fn data() -> Vec<TableRow> {
        [
            ("文档/Note", "文件", "1", "9"),
            ("文档/100", "文件", "11", "100"),
            ("文档/", "目录", "0", "0"),
            ("résumé", "文件", "9", "20"),
            ("文档/09", "文件", "1", "009"),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (name, kind, packed, size))| TableRow {
            id: i.to_string(),
            cells: vec![name.into(), kind.into(), packed.into(), size.into()],
        })
        .collect()
    }

    #[test]
    fn byte_sort_uses_original_cells_and_keeps_ties_in_source_order() {
        let rows = data();
        let mut visible = Vec::new();
        project(&rows, "", Some((3, false)), Some(LAYOUT), &mut visible);
        assert_eq!(visible, [2, 0, 4, 3, 1]);
        project(&rows, "", Some((2, true)), Some(LAYOUT), &mut visible);
        assert_eq!(visible, [1, 3, 0, 4, 2]);
        project(&rows, "文档", Some((3, true)), Some(LAYOUT), &mut visible);
        assert_eq!(visible, [1, 0, 4, 2]);
        project(&rows, "", Some((3, false)), None, &mut visible);
        assert_eq!(visible, [2, 4, 1, 3, 0]);
    }

    #[test]
    fn filtering_reuses_indices_and_matches_across_scripts() {
        let rows = data();
        let mut visible = Vec::with_capacity(rows.len());
        let buffer = visible.as_ptr();
        for (filter, row) in [
            ("noTE", 0),
            ("100", 1),
            ("目录", 2),
            ("RÉSUMÉ", 3),
            ("/09", 4),
        ] {
            project(&rows, filter, None, Some(LAYOUT), &mut visible);
            assert_eq!(visible, [row]);
            assert_eq!(visible.as_ptr(), buffer);
        }
        project(&rows, "missing", None, Some(LAYOUT), &mut visible);
        assert!(visible.is_empty());
    }
}
