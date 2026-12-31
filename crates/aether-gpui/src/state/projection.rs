use aether_core::{EntryKey, FileEntry, Location};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    Unsorted,
    #[default]
    Name,
    Modified,
    Size,
    Packed,
    Kind,
    Created,
    Added,
    LastOpened,
    Extension,
    Directory,
    Tags,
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
    Directory,
}
impl Sort {
    pub(crate) fn supported(self, location: &Location) -> bool {
        match location {
            Location::Snapshot(folder) => match self {
                Self::Packed => folder.packed_size().is_some(),
                Self::Unsorted | Self::Name | Self::Size | Self::Kind | Self::Extension => true,
                _ => false,
            },
            _ => self != Self::Packed,
        }
    }
}

impl Group {
    pub(crate) fn supported(self, location: &Location) -> bool {
        !matches!(location, Location::Snapshot(_))
            || matches!(self, Self::None | Self::Name | Self::Size | Self::Kind)
    }
}

pub(crate) fn packed_bytes(entry: &FileEntry) -> Option<u64> {
    match &entry.key.0 {
        Location::Snapshot(item) => item.packed_size(),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub enum Row {
    Header(String),
    Entry(usize),
}
#[derive(Clone, Debug, Default)]
pub struct Projection {
    pub category_counts: super::categories::Counts,
    pub has_media: bool,
    pub rows: Vec<Row>,
    pub alternating_rows: Vec<bool>,
    pub(crate) headers: Vec<usize>,
    pub indices: Vec<usize>,
    pub keys: Vec<EntryKey>,
}

impl Projection {
    /// 分组标题不占序号，树形展开也不改变根目录的次序。
    pub(crate) fn ordinal(&self, row: usize) -> usize {
        row + 1 - self.headers.partition_point(|header| *header < row)
    }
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
    pub file_view: Option<std::sync::Arc<aether_plugin_protocol::file_view::FileView>>,
    pub category_filter: Option<super::categories::Filter>,
    pub directory_groups: bool,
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
    project_references(
        &entries.iter().collect::<Vec<_>>(),
        query,
        sort,
        descending,
        group,
        metadata,
    )
}

/// 在后台任务中建立连续的引用索引，不复制快照内的文件条目。
pub fn project_directory_entries(
    entries: &super::directory_entries::DirectoryEntries,
    query: &str,
    sort: Sort,
    descending: bool,
    group: Group,
    metadata: &ProjectionMetadata,
) -> Projection {
    entries.prepare_typeahead();
    project_references(
        &entries.iter().collect::<Vec<_>>(),
        query,
        sort,
        descending,
        group,
        metadata,
    )
}

fn project_references(
    entries: &[&FileEntry],
    query: &str,
    sort: Sort,
    descending: bool,
    group: Group,
    metadata: &ProjectionMetadata,
) -> Projection {
    let query = aether_core::NameQuery::new(query);
    let group = if metadata.directory_groups {
        Group::Directory
    } else {
        group
    };
    // Derived strings belong to this snapshot, not the O(n log n) comparator.
    let names = (sort == Sort::Name).then(|| {
        entries
            .iter()
            .map(|entry| entry.display_name.to_lowercase())
            .collect::<Vec<_>>()
    });
    // 全量类别计数、筛选、类型排序和媒体视图共用一次分类。
    let mut category_counts = super::categories::Counts::default();
    let kinds = entries
        .iter()
        .map(|entry| {
            let kind = super::categories::classify(entry);
            category_counts.add_kind(kind);
            kind
        })
        .collect::<Vec<_>>();
    let mut indices: Vec<_> = entries
        .iter()
        .enumerate()
        .filter(|(index, entry)| {
            query.matches(entry, names.as_ref().map(|keys| keys[*index].as_str()))
        })
        .filter(|(index, _)| {
            metadata
                .category_filter
                .is_none_or(|filter| filter.matches_kind(kinds[*index]))
        })
        .map(|(i, _)| i)
        .collect();
    if sort != Sort::Unsorted {
        let text_keys = matches!(sort, Sort::Extension | Sort::Directory | Sort::Tags).then(|| {
            entries
                .iter()
                .map(|entry| match sort {
                    Sort::Extension => entry
                        .extension()
                        .map(|value| value.to_string_lossy().to_lowercase())
                        .unwrap_or_default(),
                    Sort::Directory => entry
                        .display_parent()
                        .map(|value| value.to_lowercase())
                        .unwrap_or_default(),
                    Sort::Tags => {
                        let mut tags = metadata.tags.get(&entry.key.0).cloned().unwrap_or_default();
                        tags.sort();
                        tags.join("\0").to_lowercase()
                    }
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>()
        });
        indices.sort_by(|&a, &b| {
            let (left, right) = (entries[a], entries[b]);
            let directories = if matches!(
                sort,
                Sort::Modified
                    | Sort::Created
                    | Sort::Added
                    | Sort::LastOpened
                    | Sort::Size
                    | Sort::Packed
            ) {
                Ordering::Equal
            } else {
                right.is_dir.cmp(&left.is_dir)
            };
            if directories != Ordering::Equal {
                return directories;
            }
            let missing = match sort {
                Sort::Modified => left.modified.is_none().cmp(&right.modified.is_none()),
                Sort::Created => left.created.is_none().cmp(&right.created.is_none()),
                Sort::Added => left.added.is_none().cmp(&right.added.is_none()),
                Sort::LastOpened => left.last_opened.is_none().cmp(&right.last_opened.is_none()),
                Sort::Size => left.size_bytes.is_none().cmp(&right.size_bytes.is_none()),
                Sort::Packed => packed_bytes(left)
                    .is_none()
                    .cmp(&packed_bytes(right).is_none()),
                _ => Ordering::Equal,
            };
            if missing != Ordering::Equal {
                return missing;
            }
            let order = match sort {
                Sort::Unsorted => Ordering::Equal,
                Sort::Name => names.as_ref().unwrap()[a].cmp(&names.as_ref().unwrap()[b]),
                Sort::Modified => left.modified.cmp(&right.modified),
                Sort::Created => left.created.cmp(&right.created),
                Sort::Added => left.added.cmp(&right.added),
                Sort::LastOpened => left.last_opened.cmp(&right.last_opened),
                Sort::Size => left.size_bytes.cmp(&right.size_bytes),
                Sort::Packed => packed_bytes(left).cmp(&packed_bytes(right)),
                Sort::Kind => kinds[a].info().label.zh.cmp(kinds[b].info().label.zh),
                Sort::Extension | Sort::Directory | Sort::Tags => {
                    text_keys.as_ref().unwrap()[a].cmp(&text_keys.as_ref().unwrap()[b])
                }
            }
            .then_with(|| left.name.cmp(&right.name));
            if descending { order.reverse() } else { order }
        });
    }
    let view = metadata
        .file_view
        .as_deref()
        .filter(|_| group == Group::None);
    if let Some(view) = view {
        // 只重排宿主筛选后的索引，组内保持已选排序。标题不能成为选区或操作目标。
        indices.sort_by_cached_key(|i| view.group(&entries[*i].display_name).0);
    } else if group != Group::None {
        indices.sort_by_cached_key(|i| group_label(entries[*i], group, metadata));
    }
    let has_media = indices.iter().any(|index| {
        matches!(
            kinds[*index],
            super::categories::Kind::Images | super::categories::Kind::Video
        )
    });
    let keys = indices.iter().map(|i| entries[*i].key.clone()).collect();
    let mut rows = Vec::with_capacity(indices.len());
    let mut headers = Vec::new();
    let mut previous = None;
    let mut previous_bucket = None;
    for index in &indices {
        if let Some(view) = view {
            let (bucket, label) = view.group(&entries[*index].display_name);
            if previous_bucket != Some(bucket) {
                headers.push(rows.len());
                rows.push(Row::Header(label.into()));
                previous_bucket = Some(bucket);
            }
        } else if group != Group::None {
            let label = group_label(entries[*index], group, metadata);
            if previous.as_ref() != Some(&label) {
                headers.push(rows.len());
                rows.push(Row::Header(label.clone()));
                previous = Some(label);
            }
        }
        rows.push(Row::Entry(*index));
    }
    Projection {
        category_counts,
        has_media,
        alternating_rows: alternating_rows(&rows),
        headers,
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
    let label = &super::categories::classify(entry).info().label;
    crate::i18n::text(label.zh, label.en)
}
pub fn icon_name(entry: &FileEntry) -> &'static str {
    super::categories::classify(entry).info().label.icon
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

pub fn format_entry_size(entry: &FileEntry) -> String {
    let value = format_size(entry.size_bytes);
    if entry.size_is_approximate && entry.size_bytes.is_some() {
        format!("≥ {value}")
    } else {
        value
    }
}
fn group_label(entry: &FileEntry, group: Group, metadata: &ProjectionMetadata) -> String {
    match group {
        Group::Directory => entry.display_parent().unwrap_or_else(|| "/".into()),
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
    fn ordinal_excludes_headers_even_after_the_first_group() {
        let projection = Projection {
            headers: vec![0, 3],
            ..Default::default()
        };
        assert_eq!([1, 2, 4, 5].map(|i| projection.ordinal(i)), [1, 2, 3, 4]);
        assert_eq!(Projection::default().ordinal(0), 1);
    }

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
