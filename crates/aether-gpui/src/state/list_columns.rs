use super::projection::Sort;

pub const MAX_WIDTH: f32 = 800.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Name,
    Modified,
    Size,
    Kind,
    Created,
    Extension,
    Directory,
    Tags,
    LastOpened,
}

impl Column {
    pub const ALL: [Self; 9] = [
        Self::Name,
        Self::Modified,
        Self::Size,
        Self::Kind,
        Self::Created,
        Self::Extension,
        Self::Directory,
        Self::Tags,
        Self::LastOpened,
    ];
    pub const DEFAULT_VISIBLE: [Self; 4] = [Self::Name, Self::Modified, Self::Size, Self::Kind];

    pub fn id(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Modified => "modified",
            Self::Size => "size",
            Self::Kind => "kind",
            Self::Created => "created",
            Self::Extension => "extension",
            Self::Directory => "directory",
            Self::Tags => "tags",
            Self::LastOpened => "lastOpened",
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
            Self::Kind => ("类型", "Kind"),
            Self::Created => ("创建日期", "Created"),
            Self::Extension => ("扩展名", "Extension"),
            Self::Directory => ("所在目录", "Location"),
            Self::Tags => ("标签", "Tags"),
            Self::LastOpened => ("上次打开", "Last opened"),
        }
    }

    pub fn default_width(self) -> f32 {
        match self {
            Self::Name | Self::Modified | Self::Created => 280.,
            Self::Size | Self::Extension => 100.,
            Self::Kind => 120.,
            Self::Directory => 320.,
            Self::Tags => 180.,
            Self::LastOpened => 220.,
        }
    }

    pub fn minimum_width(self) -> f32 {
        if self == Self::Name { 160. } else { 80. }
    }

    pub fn sort(self) -> Option<Sort> {
        match self {
            Self::Name => Some(Sort::Name),
            Self::Modified => Some(Sort::Modified),
            Self::Size => Some(Sort::Size),
            Self::Kind => Some(Sort::Kind),
            Self::Created => Some(Sort::Created),
            Self::Extension => Some(Sort::Extension),
            Self::Directory => Some(Sort::Directory),
            Self::Tags => Some(Sort::Tags),
            Self::LastOpened => Some(Sort::LastOpened),
        }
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
                .all(|column| column.sort().is_some())
        );
        assert!(
            Column::ALL
                .into_iter()
                .all(|column| Column::from_id(column.id()) == Some(column))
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
