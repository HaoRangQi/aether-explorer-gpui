use super::projection::Sort;

pub const MAX_WIDTH: f32 = 800.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Name,
    Modified,
    Size,
    Packed,
    Kind,
    Created,
    Extension,
    Directory,
    Tags,
    LastOpened,
    Ordinal,
}

impl Column {
    pub const ALL: [Self; 10] = [
        Self::Name,
        Self::Modified,
        Self::Size,
        Self::Kind,
        Self::Created,
        Self::Extension,
        Self::Directory,
        Self::Tags,
        Self::LastOpened,
        Self::Ordinal,
    ];
    pub const DEFAULT_VISIBLE: [Self; 4] = [Self::Name, Self::Modified, Self::Size, Self::Kind];

    pub fn id(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Modified => "modified",
            Self::Size => "size",
            Self::Packed => "packed",
            Self::Kind => "kind",
            Self::Created => "created",
            Self::Extension => "extension",
            Self::Directory => "directory",
            Self::Tags => "tags",
            Self::LastOpened => "lastOpened",
            Self::Ordinal => "ordinal",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|column| column.id() == id)
    }

    pub fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Name => ("名称", "Name"),
            Self::Modified => ("修改日期", "Modified"),
            Self::Size => ("大小", "Size"),
            Self::Packed => ("压缩后", "Packed"),
            Self::Kind => ("类型", "Kind"),
            Self::Created => ("创建日期", "Created"),
            Self::Extension => ("扩展名", "Extension"),
            Self::Directory => ("所在目录", "Location"),
            Self::Tags => ("标签", "Tags"),
            Self::LastOpened => ("上次打开", "Last opened"),
            Self::Ordinal => ("序号", "No."),
        }
    }

    pub fn default_width(self) -> f32 {
        match self {
            Self::Name | Self::Modified | Self::Created => 280.,
            Self::Size | Self::Packed | Self::Extension => 100.,
            Self::Kind => 120.,
            Self::Directory => 320.,
            Self::Tags => 180.,
            Self::LastOpened => 220.,
            Self::Ordinal => 64.,
        }
    }

    pub fn minimum_width(self) -> f32 {
        match self {
            Self::Name => 160.,
            Self::Ordinal => 40.,
            _ => 80.,
        }
    }

    pub fn sort(self) -> Option<Sort> {
        match self {
            Self::Name => Some(Sort::Name),
            Self::Modified => Some(Sort::Modified),
            Self::Size => Some(Sort::Size),
            Self::Packed => Some(Sort::Packed),
            Self::Kind => Some(Sort::Kind),
            Self::Created => Some(Sort::Created),
            Self::Extension => Some(Sort::Extension),
            Self::Directory => Some(Sort::Directory),
            Self::Tags => Some(Sort::Tags),
            Self::LastOpened => Some(Sort::LastOpened),
            Self::Ordinal => None,
        }
    }

    /// 窄栏优先文件名与大小，保留横向滚动可达的其余默认列。
    pub(crate) fn split(available: f32) -> Vec<(Self, f32)> {
        let date = 156.;
        let size = 92.;
        let name = Self::Name.minimum_width();
        let mut columns = if available >= name + size + date {
            vec![
                (Self::Name, available - date - size),
                (Self::Modified, date),
                (Self::Size, size),
            ]
        } else {
            vec![
                (Self::Name, (available - size).max(name)),
                (Self::Size, size),
                (Self::Modified, date),
            ]
        };
        columns.push((Self::Kind, Self::Kind.default_width()));
        columns
    }

    /// 快照列跟随每栏的可用宽度，不读取或写入本地列表的列配置。
    pub fn snapshot(available: f32, scale: f32, packed: bool) -> Vec<(Self, f32)> {
        let name = 132. * scale;
        let size = 92. * scale;
        let compressed = 102. * scale;
        let kind = 116. * scale;
        let mut free = available - size;
        let mut columns = vec![(Self::Name, name), (Self::Size, size)];
        if packed && free >= name + compressed {
            columns.push((Self::Packed, compressed));
            free -= compressed;
        }
        if free >= name + kind {
            columns.push((Self::Kind, kind));
            free -= kind;
        }
        columns[0].1 = free.max(name);
        columns
    }

    pub fn visible(settings: &aether_core::Settings) -> Vec<Self> {
        settings
            .values
            .get("listColumns")
            .and_then(serde_json::Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_str().and_then(Self::from_id))
                    .collect()
            })
            .unwrap_or_else(|| Self::DEFAULT_VISIBLE.to_vec())
    }

    pub fn width(self, settings: &aether_core::Settings) -> f32 {
        settings
            .values
            .get("listColumnWidths")
            .and_then(|value| value.get(self.id()))
            .and_then(serde_json::Value::as_f64)
            .map(|value| value as f32)
            .unwrap_or_else(|| self.default_width())
            .clamp(self.minimum_width(), MAX_WIDTH)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ColumnResize {
    pub column: Column,
    pub start_x: f32,
    pub initial_width: f32,
    pub preview_width: f32,
    pub scale: f32,
}

impl ColumnResize {
    pub fn update(&mut self, pointer_x: f32) {
        self.preview_width = (self.initial_width + (pointer_x - self.start_x) / self.scale)
            .clamp(self.column.minimum_width(), MAX_WIDTH);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_preserves_columns_and_keeps_size_visible_before_dates() {
        for width in [0., 300., 408., 620.] {
            let columns = Column::split(width);
            assert!(
                Column::DEFAULT_VISIBLE
                    .iter()
                    .all(|c| columns.iter().any(|(col, _)| col == c))
            );
            assert!(columns.iter().all(|(c, w)| *w >= c.minimum_width()));
            assert_eq!(
                columns[1].0,
                if width < 408. {
                    Column::Size
                } else {
                    Column::Modified
                }
            );
        }
    }

    #[test]
    fn columns_keep_requested_order_and_known_sort_contracts() {
        let mut settings = aether_core::Settings::default();
        settings.values.insert(
            "listColumns".into(),
            serde_json::json!(["size", "name", "tags"]),
        );
        assert_eq!(
            Column::visible(&settings),
            vec![Column::Size, Column::Name, Column::Tags]
        );
        assert_eq!(Column::Created.sort(), Some(Sort::Created));
        assert_eq!(Column::Directory.sort(), Some(Sort::Directory));
        assert_eq!(Column::LastOpened.sort(), Some(Sort::LastOpened));
        assert!(
            Column::ALL
                .into_iter()
                .all(|column| column.sort().is_some() == (column != Column::Ordinal))
        );
        assert!(
            Column::ALL
                .into_iter()
                .all(|column| Column::from_id(column.id()) == Some(column))
        );
    }

    #[test]
    fn snapshot_columns_prioritize_bytes_and_never_change_local_settings() {
        let columns = |w, packed| {
            Column::snapshot(w, 1., packed)
                .into_iter()
                .map(|v| v.0)
                .collect::<Vec<_>>()
        };
        use Column::*;
        assert_eq!(columns(280., true), [Name, Size]);
        assert_eq!(columns(390., true), [Name, Size, Packed]);
        assert_eq!(columns(550., true), [Name, Size, Packed, Kind]);
        assert_eq!(columns(390., false), [Name, Size, Kind]);
        assert_eq!(
            Column::snapshot(550., 1., true)
                .iter()
                .map(|c| c.1)
                .sum::<f32>(),
            550.
        );
        assert_eq!(Packed.sort(), Some(Sort::Packed));
        assert_eq!(Column::from_id(Packed.id()), None);
        assert_eq!(
            Column::visible(&aether_core::Settings::default()),
            Column::DEFAULT_VISIBLE
        );
    }

    #[test]
    fn resizing_uses_unscaled_width_and_clamps_before_persisting() {
        let mut resize = ColumnResize {
            column: Column::Name,
            start_x: 300.,
            initial_width: 280.,
            preview_width: 280.,
            scale: 2.,
        };
        resize.update(500.);
        assert_eq!(resize.preview_width, 380.);
        resize.update(-800.);
        assert_eq!(resize.preview_width, 160.);
        resize.update(3000.);
        assert_eq!(resize.preview_width, MAX_WIDTH);
        let mut settings = aether_core::Settings::default();
        settings
            .values
            .insert("listColumnWidths".into(), serde_json::json!({"name": 380}));
        assert_eq!(Column::Name.width(&settings), 380.);
        assert_eq!(Column::Tags.width(&settings), 180.);
    }
}
