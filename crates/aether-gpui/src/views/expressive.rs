//! The few expressive accents shared by the workbench. Files keep their normal
//! information layout; shape changes mark selection and real task transitions.
use super::icon;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::{
    motion::{self, MotionToken},
    prelude::*,
};

// MaterialShape 按 rem 缩放，标记的容器和中心图标则使用固定像素。
fn mark_size(pixels: f32) -> f32 {
    pixels / f32::from(crate::theme::text_size(1.))
}

pub fn brand_mark() -> Div {
    div()
        .relative()
        .size(px(36.))
        .flex_none()
        .child(
            MaterialShape::new("brand-petal", ShapeKind::Cookie7Sided)
                .size(mark_size(36.))
                .color(ColorRole::PRIMARY),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    icon("orbit")
                        .size(px(22.))
                        .color(color(ColorRole::ON_PRIMARY)),
                ),
        )
}

/// A stable ID makes the library morph the selected navigation shape in place.
pub fn nav_mark(id: impl Into<ElementId>, symbol: &str, selected: bool, accent: ColorRole) -> Div {
    let foreground = if selected {
        match accent {
            ColorRole::SECONDARY => ColorRole::ON_SECONDARY,
            ColorRole::TERTIARY => ColorRole::ON_TERTIARY,
            _ => ColorRole::ON_PRIMARY,
        }
    } else {
        ColorRole::ON_SURFACE_VARIANT
    };
    div()
        .relative()
        .size(px(28.))
        .flex_none()
        .child(
            // 保留未选中时的形状状态，下一次选中仍从圆形过渡到花瓣。
            div().opacity(if selected { 1. } else { 0. }).child(
                MaterialShape::new(
                    id,
                    if selected {
                        ShapeKind::Cookie7Sided
                    } else {
                        ShapeKind::Circle
                    },
                )
                .animated(true)
                .motion(MotionToken::FastSpatial)
                .size(mark_size(28.))
                .color(accent),
            ),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(icon(symbol).size(px(18.)).color(color(foreground))),
        )
}

pub fn wave_progress(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    value: Option<f32>,
) -> LinearProgress {
    LinearProgress::new(id, label).value(value).wavy().thick()
}

pub fn task_ring(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    value: Option<f32>,
) -> CircularProgress {
    CircularProgress::new(id, label)
        .value(value)
        .wavy()
        .thick()
        .size(42.)
}

pub fn loading_mark(id: impl Into<ElementId>, label: impl Into<SharedString>) -> LoadingIndicator {
    LoadingIndicator::new(id, label).size(44.)
}

/// A completed operation has a resting flower; it does not keep requesting frames.
pub fn complete_mark(id: impl Into<ElementId>) -> Div {
    div()
        .relative()
        .size(px(44.))
        .flex_none()
        .child(
            MaterialShape::new(id, ShapeKind::Cookie7Sided)
                .animated(true)
                .size(44.)
                .color(ColorRole::PRIMARY),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    icon("check")
                        .size(px(24.))
                        .color(color(ColorRole::ON_PRIMARY)),
                ),
        )
}

#[derive(gpui_kit::IntoElement)]
pub struct SeedSwatch {
    id: ElementId,
    seed: u32,
    selected: bool,
}
impl SeedSwatch {
    pub fn new(id: impl Into<ElementId>, seed: u32, selected: bool) -> Self {
        Self {
            id: id.into(),
            seed,
            selected,
        }
    }
}
impl RenderOnce for SeedSwatch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let progress = motion::token_value(
            self.id,
            if self.selected { 1. } else { 0. },
            MotionToken::FastSpatial,
            window,
            cx,
        );
        let frame = ShapeFrame::morph(ShapeKind::Circle, ShapeKind::Cookie7Sided, progress);
        let seed = self.seed;
        let ink = gpui_kit_material::color::Color::hex(seed);
        let dark = gpui_kit_material::color::Color::hex(0x17131c);
        let check = if ink.contrast(dark) >= 4.5 {
            rgb(0x17131c)
        } else {
            rgb(0xffffff)
        };
        div()
            .relative()
            .size(px(46.))
            .flex_none()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        if let Some(path) = frame.path(bounds.center(), 44.) {
                            window.paint_path(path, rgb(seed));
                        }
                    },
                )
                .size_full(),
            )
            .when(self.selected, |view| {
                view.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon("check").size(px(24.)).color(check)),
                )
            })
    }
}

/// A paired shape motif used once in Appearance, reflecting live role colors.
pub fn palette_motif() -> Div {
    div()
        .w(px(122.))
        .flex()
        .flex_wrap()
        .gap_2()
        .child(
            MaterialShape::new("palette-flower", ShapeKind::Cookie7Sided)
                .size(54.)
                .color(ColorRole::PRIMARY),
        )
        .child(
            MaterialShape::new("palette-slant", ShapeKind::Slanted)
                .size(54.)
                .color(ColorRole::TERTIARY),
        )
        .child(
            MaterialShape::new("palette-arch", ShapeKind::Arch)
                .size(54.)
                .color(ColorRole::SECONDARY),
        )
        .child(
            MaterialShape::new("palette-gem", ShapeKind::Gem)
                .size(54.)
                .color(ColorRole::TERTIARY_CONTAINER),
        )
}
