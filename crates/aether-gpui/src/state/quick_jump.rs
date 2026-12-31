//! Ephemeral matching and keyboard selection for known-location navigation.

// 只识别开头的完整前缀，避免把文件名或路径中的冒号当成命令。
pub(crate) fn settings_query(value: &str) -> Option<&str> {
    let value = value.trim_start();
    let rest = value.strip_prefix(['s', 'S'])?;
    let rest = if let Some(rest) = rest.strip_prefix([':', '：']) {
        rest
    } else {
        rest.strip_prefix(['e', 'E'])?.strip_prefix(['t', 'T'])?
    };
    Some(rest.strip_prefix([':', '：'])?.trim())
}

pub(crate) fn partial_settings_prefix(value: &str) -> bool {
    matches!(
        value.trim_start().to_ascii_lowercase().as_str(),
        "s" | "s:" | "s：" | "se" | "set"
    )
}

#[cfg(test)]
#[test]
fn settings_prefix_is_explicit_and_ime_friendly() {
    for value in [
        "s::字体",
        " S：： 字体 ",
        "s:：字体",
        "set:字体",
        "SET：字体",
    ] {
        assert_eq!(settings_query(value), Some("字体"));
    }
    assert_eq!(settings_query("s:: "), Some(""));
    for value in ["s", "s:", "Se", "set", "s："] {
        assert!(partial_settings_prefix(value));
        assert_eq!(settings_query(value), None);
    }
    for value in ["foo/s::字体", "s:test", "noteset:文档", "设置", "s ::", ""] {
        assert!(!partial_settings_prefix(value));
        assert_eq!(settings_query(value), None);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickJumpSearchText {
    pub title: String,
    pub detail: String,
    pub source: String,
    folded_search_text: String,
}

impl QuickJumpSearchText {
    pub fn new(
        title: impl Into<String>,
        detail: impl Into<String>,
        source: impl Into<String>,
    ) -> Self {
        let title = title.into();
        let detail = detail.into();
        let source = source.into();
        let folded_search_text = format!("{title}\n{detail}\n{source}").to_lowercase();
        Self {
            title,
            detail,
            source,
            folded_search_text,
        }
    }
}

pub fn visible_indices(entries: &[QuickJumpSearchText], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            (query.is_empty() || entry.folded_search_text.contains(&query)).then_some(index)
        })
        .collect()
}

pub fn move_selection(current: usize, count: usize, direction: isize) -> usize {
    if count == 0 {
        return 0;
    }
    (current as isize + direction).rem_euclid(count as isize) as usize
}
