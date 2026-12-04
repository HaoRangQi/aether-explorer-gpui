/// The same geometry drives virtual rows, keyboard movement and marquee hits.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GridMetrics {
    pub columns: usize,
    pub width: f32,
    pub height: f32,
    pub gap: f32,
    pub inset: f32,
}
impl GridMetrics {
    pub fn new(available_width: f32, width: f32, height: f32, gap: f32) -> Self {
        let inset = 12.;
        let available = (available_width - inset * 2.).max(1.);
        let columns = ((available + gap) / (width + gap)).floor().max(1.) as usize;
        Self {
            columns,
            width: ((available - gap * columns.saturating_sub(1) as f32) / columns as f32).max(1.),
            height,
            gap,
            inset,
        }
    }
    pub fn pitch(self) -> f32 {
        self.height + self.gap
    }
}

#[derive(Clone, Debug)]
pub enum GridRow {
    Header(String),
    Items(std::ops::Range<usize>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridPosition {
    pub row: usize,
    pub column: usize,
}

/// 分组标题与卡片共用一个索引，供绘制、选区、键盘和滚动定位使用。
#[derive(Clone, Debug)]
pub struct GridLayout {
    pub rows: Vec<GridRow>,
    pub positions: Vec<GridPosition>,
    pub tops: Vec<f32>,
    pub height: f32,
    pub header_height: f32,
    pub grouped: bool,
}

impl GridLayout {
    pub fn new(rows: &[super::projection::Row], metrics: GridMetrics, header_height: f32) -> Self {
        let mut layout = Self {
            rows: Vec::new(),
            positions: Vec::new(),
            tops: Vec::new(),
            height: 0.,
            header_height,
            grouped: false,
        };
        let mut start = 0;
        let mut end = 0;
        for row in rows {
            match row {
                super::projection::Row::Header(label) => {
                    if start < end {
                        layout.push_items(start..end, metrics.pitch());
                        start = end;
                    }
                    layout.tops.push(layout.height);
                    layout.rows.push(GridRow::Header(label.clone()));
                    layout.height += header_height;
                    layout.grouped = true;
                }
                super::projection::Row::Entry(_) => {
                    end += 1;
                    if end - start == metrics.columns.max(1) {
                        layout.push_items(start..end, metrics.pitch());
                        start = end;
                    }
                }
            }
        }
        if start < end {
            layout.push_items(start..end, metrics.pitch());
        }
        layout
    }

    fn push_items(&mut self, range: std::ops::Range<usize>, pitch: f32) {
        self.positions
            .extend((0..range.len()).map(|column| GridPosition {
                row: self.rows.len(),
                column,
            }));
        self.tops.push(self.height);
        self.rows.push(GridRow::Items(range));
        self.height += pitch;
    }

    pub fn row_at_offset(&self, offset: f32) -> usize {
        self.tops
            .partition_point(|top| *top <= offset)
            .saturating_sub(1)
    }

    pub fn first_item_at(&self, row: usize) -> Option<usize> {
        self.rows.iter().skip(row).find_map(|row| match row {
            GridRow::Items(range) => Some(range.start),
            GridRow::Header(_) => None,
        })
    }

    pub fn navigation_index(&self, current: Option<usize>, key: &str) -> Option<usize> {
        let last = self.positions.len().checked_sub(1)?;
        if key == "end" {
            return Some(last);
        }
        if current.is_none() {
            return Some(0);
        }
        let current = current.unwrap_or(0).min(last);
        match key {
            "home" => Some(0),
            "end" => Some(last),
            "left" => Some(current.saturating_sub(1)),
            "right" => Some((current + 1).min(last)),
            "up" | "down" => {
                let position = self.positions[current];
                let target = if key == "up" {
                    self.rows[..position.row]
                        .iter()
                        .rev()
                        .find_map(|row| match row {
                            GridRow::Items(range) => Some(range),
                            GridRow::Header(_) => None,
                        })
                } else {
                    self.rows[position.row + 1..]
                        .iter()
                        .find_map(|row| match row {
                            GridRow::Items(range) => Some(range),
                            GridRow::Header(_) => None,
                        })
                };
                Some(target.map_or(current, |range| {
                    range.start + position.column.min(range.len() - 1)
                }))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_uses_actual_bounds_and_fills_the_row_without_overflow() {
        for available in [300., 628., 980.] {
            let grid = GridMetrics::new(available, 144., 152., 12.);
            let filled = grid.width * grid.columns as f32
                + grid.gap * grid.columns.saturating_sub(1) as f32
                + grid.inset * 2.;
            assert!((filled - available).abs() < 0.01);
        }
        assert_eq!(GridMetrics::new(628., 144., 152., 12.).columns, 3);
        assert_eq!(GridMetrics::new(660., 144., 152., 12.).columns, 4);
    }

    #[test]
    fn grouped_grid_keeps_short_headers_and_partial_rows_in_one_coordinate_system() {
        use super::super::projection::Row;
        let metrics = GridMetrics::new(628., 144., 152., 12.);
        let rows = vec![
            Row::Header("/one".into()),
            Row::Entry(0),
            Row::Entry(1),
            Row::Entry(2),
            Row::Entry(3),
            Row::Header("/two".into()),
            Row::Entry(4),
            Row::Entry(5),
        ];
        let layout = GridLayout::new(&rows, metrics, 32.);
        assert_eq!(layout.tops, vec![0., 32., 196., 360., 392.]);
        assert_eq!(layout.height, 556.);
        assert_eq!(layout.positions[3], GridPosition { row: 2, column: 0 });
        assert_eq!(layout.positions[4], GridPosition { row: 4, column: 0 });
        assert_eq!(layout.first_item_at(3), Some(4));
        assert_eq!(layout.row_at_offset(391.), 3);
        assert_eq!(layout.row_at_offset(392.), 4);
        assert_eq!(layout.navigation_index(Some(2), "down"), Some(3));
        assert_eq!(layout.navigation_index(Some(3), "down"), Some(4));
        assert_eq!(layout.navigation_index(Some(5), "up"), Some(3));
        assert_eq!(layout.navigation_index(Some(3), "right"), Some(4));
        assert_eq!(layout.navigation_index(Some(0), "up"), Some(0));
        assert_eq!(layout.navigation_index(Some(5), "down"), Some(5));
        assert_eq!(layout.navigation_index(None, "down"), Some(0));
    }

    #[test]
    fn grouped_grid_anchor_survives_a_new_projection_and_column_count() {
        use super::super::{
            Pane, ViewMode,
            projection::{Projection, Row},
        };
        use aether_core::{EntryKey, Location};
        use gpui_kit::{ListOffset, px};
        let keys = (0..6)
            .map(|index| EntryKey(Location::Local(format!("/file-{index}").into())))
            .collect::<Vec<_>>();
        let projection = || Projection {
            rows: vec![
                Row::Header("/one".into()),
                Row::Entry(0),
                Row::Entry(1),
                Row::Entry(2),
                Row::Entry(3),
                Row::Header("/two".into()),
                Row::Entry(4),
                Row::Entry(5),
            ],
            keys: keys.clone(),
            indices: (0..6).collect(),
            ..Default::default()
        };
        let mut pane = Pane::new(1, Location::Local("/".into()));
        pane.scroll_mode = ViewMode::Grid;
        pane.projected = projection();
        pane.prepare_grid(GridMetrics::new(628., 144., 152., 12.), 32.);
        pane.grouped_grid_scroll.scroll_to(ListOffset {
            item_ix: 4,
            offset_in_item: px(9.),
        });
        let anchor = pane.scroll_anchor().unwrap();
        assert_eq!(anchor.key, keys[4]);
        assert_eq!(anchor.offset, 9.);
        pane.set_projection(projection());
        pane.restore_scroll_anchor();
        assert!(pane.pending_anchor.is_some());
        pane.prepare_grid(GridMetrics::new(400., 144., 152., 12.), 32.);
        assert_eq!(pane.scroll_anchor().unwrap().key, keys[4]);
        assert_eq!(pane.scroll_anchor().unwrap().offset, 9.);
    }
}
