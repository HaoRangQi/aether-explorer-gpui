use super::ViewMode;
use aether_core::settings::{
    FILE_GRID_ZOOM_MIN, FILE_LIST_ZOOM_MIN, FILE_ZOOM_MAX, FILE_ZOOM_MIN, FILE_ZOOM_STEP,
};
use gpui_kit::ScrollDelta;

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

    pub fn zoom_factor(self, percent: f64) -> f32 {
        let scale = percent / 100.;
        if self != Self::List {
            return scale as f32;
        }
        // 标准列表 100% 为 32 点。下半段缓降至最小行高 24 点，避免多档缩放挤在下限。
        if scale < 1. {
            (0.8 - (1. - scale) * 0.4) as f32
        } else {
            (scale * 0.8) as f32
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
    pub fn consume(&mut self, mode: ViewMode, delta: ScrollDelta) -> i32 {
        const PIXELS_PER_STEP: f32 = 16.;
        let pixels = match delta {
            // 普通滚轮可能上报不足一行，也可能被系统加速；一次事件只走一档。
            ScrollDelta::Lines(lines) => {
                self.reset();
                return if lines.y.is_finite() && lines.y != 0. {
                    lines.y.signum() as i32
                } else {
                    0
                };
            }
            ScrollDelta::Pixels(delta) => f32::from(delta.y),
        };
        if !pixels.is_finite() {
            self.reset();
            return 0;
        }
        if self.mode != Some(mode) || self.remainder * pixels < 0. {
            self.remainder = 0.;
        }
        self.mode = Some(mode);
        self.remainder += pixels;
        if self.remainder.abs() < PIXELS_PER_STEP {
            return 0;
        }
        let direction = self.remainder.signum() as i32;
        self.remainder %= PIXELS_PER_STEP;
        direction
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{point, px};

    fn pixels(y: f32) -> ScrollDelta {
        ScrollDelta::Pixels(point(px(0.), px(y)))
    }

    #[test]
    fn view_zoom_only_rebases_the_list() {
        assert_eq!(ViewMode::List.zoom_factor(100.), 0.8);
        assert_eq!(ViewMode::List.zoom_factor(50.), 0.6);
        assert_eq!(ViewMode::List.zoom_factor(90.), 0.76);
        assert_eq!(ViewMode::List.zoom_factor(200.), 1.6);
        assert_eq!(ViewMode::Grid.zoom_factor(100.), 1.);
        assert_eq!(ViewMode::Columns.zoom_factor(100.), 1.);
    }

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
        assert_eq!(wheel.consume(ViewMode::List, pixels(6.)), 0);
        assert_eq!(wheel.consume(ViewMode::List, pixels(10.)), 1);
        assert_eq!(wheel.consume(ViewMode::List, pixels(-80.)), -1);
        assert_eq!(wheel.consume(ViewMode::List, pixels(12.)), 0);
        assert_eq!(wheel.consume(ViewMode::List, pixels(-10.)), 0);
        assert_eq!(wheel.consume(ViewMode::Grid, pixels(-9.)), 0);
        assert_eq!(wheel.consume(ViewMode::Grid, pixels(-9.)), -1);
        assert_eq!(wheel.consume(ViewMode::Grid, pixels(-14.)), -1);
        assert_eq!(wheel.consume(ViewMode::Grid, pixels(f32::NAN)), 0);
        assert_eq!(wheel.consume(ViewMode::Grid, pixels(f32::INFINITY)), 0);
        wheel.consume(ViewMode::Grid, pixels(12.));
        wheel.reset();
        assert_eq!(wheel.consume(ViewMode::Grid, pixels(10.)), 0);
    }

    #[test]
    fn view_zoom_one_wheel_tick_is_one_step_even_for_fractional_lines() {
        let mut wheel = WheelZoom::default();
        let lines = |y| ScrollDelta::Lines(point(1., y));
        assert_eq!(wheel.consume(ViewMode::List, pixels(12.)), 0);
        assert_eq!(wheel.consume(ViewMode::List, lines(0.1)), 1);
        assert_eq!(wheel.consume(ViewMode::List, pixels(4.)), 0);
        assert_eq!(wheel.consume(ViewMode::List, lines(-3.)), -1);
        assert_eq!(wheel.consume(ViewMode::List, lines(0.)), 0);
        assert_eq!(wheel.consume(ViewMode::List, lines(f32::NAN)), 0);
    }
}
