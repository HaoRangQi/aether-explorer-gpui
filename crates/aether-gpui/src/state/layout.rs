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
}
