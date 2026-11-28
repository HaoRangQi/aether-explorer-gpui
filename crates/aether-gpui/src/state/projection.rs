use aether_core::{EntryKey, FileEntry};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    Unsorted,
    #[default]
    Name,
    Modified,
    Size,
    Kind,
    Created,
    Added,
    LastOpened,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Group {
    #[default]
    None,
    Name,
    Kind,
    Size,
    Modified,
    Created,
    Added,
    LastOpened,
    Application,
    Tags,
}
#[derive(Clone, Debug)]
pub enum Row {
    Header(String),
    Entry(usize),
}
#[derive(Clone, Debug, Default)]
pub struct Projection {
    pub rows: Vec<Row>,
    pub alternating_rows: Vec<bool>,
    pub indices: Vec<usize>,
    pub keys: Vec<EntryKey>,
}

pub fn project_entries(
    entries: &[FileEntry],
    query: &str,
    sort: Sort,
    descending: bool,
    group: Group,
) -> Projection {
    project_entries_with_metadata(
        entries,
        query,
        sort,
        descending,
        group,
        &ProjectionMetadata::default(),
    )
}
#[derive(Clone, Debug, Default)]
pub struct ProjectionMetadata {
    pub tags: std::collections::HashMap<aether_core::Location, Vec<String>>,
    pub applications: std::collections::HashMap<EntryKey, String>,
}
pub fn project_entries_with_metadata(
    entries: &[FileEntry],
    query: &str,
    sort: Sort,
    descending: bool,
    group: Group,
    metadata: &ProjectionMetadata,
) -> Projection {
    let query = query.to_lowercase();
    let mut indices: Vec<_> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.display_name.to_lowercase().contains(&query))
        .map(|(i, _)| i)
        .collect();
    if sort != Sort::Unsorted {
        indices.sort_by(|a, b| {
            let (a, b) = (&entries[*a], &entries[*b]);
            let directories = b.is_dir.cmp(&a.is_dir);
            if directories != Ordering::Equal {
                return directories;
            }
            let order = match sort {
                Sort::Unsorted => Ordering::Equal,
                Sort::Name => a
                    .display_name
                    .to_lowercase()
                    .cmp(&b.display_name.to_lowercase()),
                Sort::Modified => a.modified.cmp(&b.modified),
                Sort::Created => a.created.cmp(&b.created),
                Sort::Added => a.added.cmp(&b.added),
                Sort::LastOpened => a.last_opened.cmp(&b.last_opened),
                Sort::Size => a.size_bytes.cmp(&b.size_bytes),
                Sort::Kind => kind_label(a).cmp(&kind_label(b)),
            }
            .then_with(|| a.name.cmp(&b.name));
            if descending { order.reverse() } else { order }
        });
    }
    if group != Group::None {
        indices.sort_by_key(|i| group_label(&entries[*i], group, metadata));
    }
    let keys = indices.iter().map(|i| entries[*i].key.clone()).collect();
    let mut rows = Vec::with_capacity(indices.len());
    let mut previous = None;
    for index in &indices {
        let label = group_label(&entries[*index], group, metadata);
        if group != Group::None && previous.as_ref() != Some(&label) {
            rows.push(Row::Header(label.clone()));
            previous = Some(label);
        }
        rows.push(Row::Entry(*index));
    }
    Projection {
        alternating_rows: alternating_rows(&rows),
        rows,
        indices,
        keys,
    }
}

fn alternating_rows(rows: &[Row]) -> Vec<bool> {
    let mut entry_index = 0;
    rows.iter()
        .map(|row| match row {
            Row::Header(_) => false,
            Row::Entry(_) => {
                let alternate = entry_index % 2 == 1;
                entry_index += 1;
                alternate
            }
        })
        .collect()
}
pub fn kind_label(entry: &FileEntry) -> String {
    if entry.is_dir {
        return "文件夹".into();
    }
    let ext = entry
        .path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "heic" | "svg" => "图片".into(),
        "mp4" | "mov" | "mkv" | "webm" => "视频".into(),
        "mp3" | "wav" | "m4a" | "flac" => "音频".into(),
        "pdf" => "PDF 文档".into(),
        "zip" | "tar" | "gz" | "7z" => "压缩文件".into(),
        "app" => "应用程序".into(),
        "" => "文件".into(),
        _ => format!("{} 文件", ext.to_uppercase()),
    }
}
pub fn icon_name(entry: &FileEntry) -> &'static str {
    if entry.is_dir {
        "folder"
    } else {
        match kind_label(entry).as_str() {
            "图片" => "image",
            "视频" => "movie",
            "音频" => "music_note",
            "PDF 文档" => "picture_as_pdf",
            "压缩文件" => "folder_zip",
            "应用程序" => "apps",
            _ => "description",
        }
    }
}
pub fn format_size(size: Option<u64>) -> String {
    match size {
        None => "—".into(),
        Some(n) if n < 1024 => format!("{n} B"),
        Some(n) if n < 1_048_576 => format!("{:.1} KB", n as f64 / 1024.),
        Some(n) if n < 1_073_741_824 => format!("{:.1} MB", n as f64 / 1_048_576.),
        Some(n) => format!("{:.1} GB", n as f64 / 1_073_741_824.),
    }
}
fn group_label(entry: &FileEntry, group: Group, metadata: &ProjectionMetadata) -> String {
    match group {
        Group::None => String::new(),
        Group::Name => entry
            .display_name
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or("#".into()),
        Group::Kind => kind_label(entry),
        Group::Application => {
            if entry.is_dir {
                "文件夹".into()
            } else {
                metadata
                    .applications
                    .get(&entry.key)
                    .cloned()
                    .unwrap_or_else(|| "无默认应用".into())
            }
        }
        Group::Size => match entry.size_bytes {
            None => "未知大小",
            Some(n) if n < 10_485_760 => "小于 10 MB",
            Some(n) if n < 104_857_600 => "10–100 MB",
            Some(n) if n < 1_073_741_824 => "100 MB–1 GB",
            _ => "1 GB 以上",
        }
        .into(),
        Group::Tags => metadata
            .tags
            .get(&entry.key.0)
            .and_then(|tags| tags.first())
            .cloned()
            .unwrap_or_else(|| "未标记".into()),
        _ => {
            let timestamp = match group {
                Group::Created => entry.created,
                Group::Added => entry.added,
                Group::LastOpened => entry.last_opened,
                _ => entry.modified,
            };
            timestamp
                .and_then(|t| chrono::DateTime::from_timestamp((t.0 / 1_000_000_000) as i64, 0))
                .map(|t| {
                    t.with_timezone(&chrono::Local)
                        .format("%Y-%m-%d")
                        .to_string()
                })
                .unwrap_or_else(|| "未知日期".into())
        }
    }
}
pub fn format_date(date: Option<aether_core::Timestamp>) -> String {
    date.and_then(timestamp_date)
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string()
        })
        .unwrap_or_else(|| "—".into())
}

fn timestamp_date(date: aether_core::Timestamp) -> Option<chrono::DateTime<chrono::Utc>> {
    let seconds = i64::try_from(date.0.div_euclid(1_000_000_000)).ok()?;
    chrono::DateTime::from_timestamp(seconds, 0)
}

pub fn format_relative_date(date: Option<aether_core::Timestamp>, english: bool) -> String {
    let Some(date) = date.and_then(timestamp_date) else {
        return String::new();
    };
    let now = chrono::Local::now();
    let age_seconds = now.signed_duration_since(date).num_seconds();
    let calendar_days = now
        .date_naive()
        .signed_duration_since(date.with_timezone(&chrono::Local).date_naive())
        .num_days();
    relative_date_label(age_seconds, calendar_days, english)
}

fn relative_date_label(age_seconds: i64, calendar_days: i64, english: bool) -> String {
    if age_seconds < 0 || calendar_days < 0 {
        return String::new();
    }
    match (age_seconds, calendar_days, english) {
        (0..60, 0, false) => "刚刚".into(),
        (0..60, 0, true) => "Just now".into(),
        (_, 0, false) => "今天".into(),
        (_, 0, true) => "Today".into(),
        (_, 1, false) => "昨天".into(),
        (_, 1, true) => "Yesterday".into(),
        (_, days @ 2..=7, false) => format!("{days} 天前"),
        (_, days @ 2..=7, true) => format!("{days} days ago"),
        _ => String::new(),
    }
}

#[cfg(test)]
mod date_tests {
    use super::*;

    #[test]
    fn dates_include_seconds_and_missing_dates_stay_empty() {
        let text = format_date(Some(aether_core::Timestamp(1_700_000_005_000_000_000)));
        assert_eq!(text.len(), 19);
        assert!(text.ends_with(":25"));
        assert_eq!(format_date(None), "—");
        assert_eq!(format_relative_date(None, false), "");
    }

    #[test]
    fn relative_dates_use_calendar_boundaries_and_do_not_label_future_times() {
        assert_eq!(relative_date_label(30, 0, false), "刚刚");
        assert_eq!(relative_date_label(3_600, 0, false), "今天");
        assert_eq!(relative_date_label(120, 1, false), "昨天");
        assert_eq!(relative_date_label(172_800, 2, false), "2 天前");
        assert_eq!(relative_date_label(604_800, 7, true), "7 days ago");
        assert_eq!(relative_date_label(691_200, 8, true), "");
        assert_eq!(relative_date_label(-30, 0, false), "");
    }
}

#[cfg(test)]
mod alternating_row_tests {
    use super::*;

    #[test]
    fn group_headers_do_not_change_file_row_alternation() {
        let rows = [
            Row::Entry(4),
            Row::Header("Images".into()),
            Row::Entry(2),
            Row::Entry(3),
            Row::Header("Documents".into()),
            Row::Entry(0),
        ];

        assert_eq!(
            alternating_rows(&rows),
            [false, false, true, false, false, true]
        );
    }
}
