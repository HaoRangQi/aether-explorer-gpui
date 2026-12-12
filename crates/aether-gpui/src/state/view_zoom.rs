use super::ViewMode;
use aether_core::settings::{
    FILE_GRID_ZOOM_MIN, FILE_LIST_ZOOM_MIN, FILE_ZOOM_MAX, FILE_ZOOM_MIN, FILE_ZOOM_STEP,
};

impl ViewMode {
    pub fn zoom_key(self) -> &'static str {
        match self {
            Self::List => "listZoom",
            Self::Grid => "gridZoom",
            Self::Columns => "columnZoom",
        }
    }

    pub fn minimum_zoom_percent(self) -> i32 {
        match self {
            Self::Grid => FILE_GRID_ZOOM_MIN,
            Self::List => FILE_LIST_ZOOM_MIN,
            Self::Columns => FILE_ZOOM_MIN,
        }
    }
}

pub fn next_percent(mode: ViewMode, current: i32, steps: i32) -> i32 {
    current
        .saturating_add(steps.saturating_mul(FILE_ZOOM_STEP))
        .clamp(mode.minimum_zoom_percent(), FILE_ZOOM_MAX)
}

pub fn key_step(key: &str, shift: bool) -> Option<i32> {
    match key {
        "+" | "add" | "numpad_add" => Some(1),
        "=" if shift => Some(1),
        "-" | "subtract" | "numpad_subtract" => Some(-1),
        _ => None,
    }
}

#[derive(Default)]
pub struct WheelZoom {
    remainder: f32,
    mode: Option<ViewMode>,
}
impl WheelZoom {
    pub fn reset(&mut self) {
        self.remainder = 0.;
        self.mode = None;
    }
    pub fn consume(&mut self, mode: ViewMode, pixels: f32) -> i32 {
        if !pixels.is_finite() {
            self.reset();
            return 0;
        }
        if self.mode != Some(mode) || self.remainder * pixels < 0. {
            self.remainder = 0.;
        }
        self.mode = Some(mode);
        self.remainder += pixels / 40.;
        let steps = self.remainder.trunc() as i32;
        self.remainder -= steps as f32;
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ViewMode;

    #[test]
    fn view_zoom_modes_have_independent_settings() {
        assert_eq!(ViewMode::List.zoom_key(), "listZoom");
        assert_eq!(ViewMode::Grid.zoom_key(), "gridZoom");
        assert_eq!(ViewMode::Columns.zoom_key(), "columnZoom");
    }

    #[test]
    fn view_zoom_steps_clamp_without_overflow() {
        assert_eq!(ViewMode::Grid.minimum_zoom_percent(), 50);
        assert_eq!(ViewMode::List.minimum_zoom_percent(), 50);
        assert_eq!(ViewMode::Columns.minimum_zoom_percent(), 70);
        assert_eq!(next_percent(ViewMode::Grid, 100, 1), 110);
        assert_eq!(next_percent(ViewMode::Grid, 100, -1), 90);
        assert_eq!(next_percent(ViewMode::Grid, 200, 1), 200);
        assert_eq!(next_percent(ViewMode::Grid, 70, -1), 60);
        assert_eq!(next_percent(ViewMode::Grid, 50, -1), 50);
        assert_eq!(next_percent(ViewMode::List, 70, -1), 60);
        assert_eq!(next_percent(ViewMode::List, 60, -1), 50);
        assert_eq!(next_percent(ViewMode::List, 50, -1), 50);
        assert_eq!(next_percent(ViewMode::Columns, 70, -1), 70);
        assert_eq!(next_percent(ViewMode::Grid, 100, i32::MAX), 200);
        assert_eq!(next_percent(ViewMode::Grid, 100, i32::MIN), 50);
        assert_eq!(key_step("+", false), Some(1));
        assert_eq!(key_step("=", true), Some(1));
        assert_eq!(key_step("=", false), None);
        assert_eq!(key_step("-", false), Some(-1));
        assert_eq!(key_step("a", false), None);
    }

    #[test]
    fn view_zoom_wheel_accumulates_precise_motion_and_resets_direction_and_mode() {
        let mut wheel = WheelZoom::default();
        assert_eq!(wheel.consume(ViewMode::List, 18.), 0);
        assert_eq!(wheel.consume(ViewMode::List, 22.), 1);
        assert_eq!(wheel.consume(ViewMode::List, -80.), -2);
        assert_eq!(wheel.consume(ViewMode::List, 30.), 0);
        assert_eq!(wheel.consume(ViewMode::List, -10.), 0);
        assert_eq!(wheel.consume(ViewMode::Grid, -30.), 0);
        assert_eq!(wheel.consume(ViewMode::Grid, -10.), -1);
        assert_eq!(wheel.consume(ViewMode::Grid, f32::NAN), 0);
        assert_eq!(wheel.consume(ViewMode::Grid, f32::INFINITY), 0);
        wheel.consume(ViewMode::Grid, 30.);
        wheel.reset();
        assert_eq!(wheel.consume(ViewMode::Grid, 10.), 0);
    }
}
