//! 液态玻璃材质参数只从当前实际主题快照派生。
use super::WorkbenchTokens;
use crate::views::glass::optics::Grade;
use crate::views::glass::pipeline::Foregrounds;
use gpui_kit::Rgba;

use aether_core::material_plugins::SurfaceGrade;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Surface {
    Sidebar,
    Toolbar,
    ActiveTab,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Palette {
    pub tokens: WorkbenchTokens,
    pub gradient: Rgba,
    pub tab_close: Rgba,
    pub dark: bool,
}

impl Palette {
    pub fn current(dark: bool) -> Self {
        Self {
            tokens: super::tokens(),
            gradient: super::color(gpui_kit_material::color::ColorRole::SURFACE_CONTAINER_LOW),
            tab_close: super::color(gpui_kit_material::color::ColorRole::ON_SURFACE_VARIANT),
            dark,
        }
    }
    pub fn grade(self, surface: Surface, opacity: u32, style: SurfaceGrade) -> Grade {
        let mut grade = surface_grade(self.tokens, style, opacity, surface == Surface::ActiveTab);
        if surface == Surface::Toolbar {
            grade.tint = rgb(self.tokens.panel);
            grade.alpha = self.tokens.panel.a as f64 * opacity.min(100) as f64 / 100.0;
        }
        grade
    }
    pub fn foregrounds(self, surface: Surface) -> Foregrounds {
        let colors = if surface == Surface::ActiveTab {
            vec![
                rgba(self.tokens.selected_fg),
                rgba(self.tokens.selected_fg),
                rgba(self.tab_close),
            ]
        } else {
            vec![rgba(self.tokens.text), rgba(self.tokens.secondary)]
        };
        Foregrounds::new(&colors).expect("theme colors are finite sRGB")
    }
}
pub(crate) fn rgb(color: Rgba) -> [f64; 3] {
    [color.r as f64, color.g as f64, color.b as f64]
}
fn rgba(color: Rgba) -> [f64; 4] {
    [
        color.r as f64,
        color.g as f64,
        color.b as f64,
        color.a as f64,
    ]
}

fn surface_grade(
    tokens: WorkbenchTokens,
    style: SurfaceGrade,
    opacity: u32,
    active: bool,
) -> Grade {
    let tint = if active {
        tokens.selected_bg
    } else {
        tokens.workspace
    };
    Grade {
        tint: [tint.r as f64, tint.g as f64, tint.b as f64],
        alpha: tint.a as f64 * opacity.min(100) as f64 / 100.0,
        saturation: f64::from(style.saturation) / 100.,
        brightness: f64::from(style.brightness) / 100.,
        rim_light: f64::from(style.rim_light) / 100.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grade(tokens: WorkbenchTokens, dark: bool, opacity: u32, active: bool) -> Grade {
        let field = aether_core::material_plugins::MaterialPackage::parse(include_bytes!(
            "../../../../plugins/materials/wallpaper-refraction.json"
        ))
        .unwrap()
        .contributes
        .material
        .surface_field
        .unwrap();
        surface_grade(
            tokens,
            if dark { field.dark } else { field.light },
            opacity,
            active,
        )
    }

    #[test]
    fn transparency_zero_has_no_forced_tint_in_either_theme() {
        let tokens = super::super::preview_tokens(0x78d7c1, false, &Default::default());
        for dark in [false, true] {
            assert_eq!(grade(tokens, dark, 0, false).alpha, 0.0);
            assert_eq!(grade(tokens, dark, 100, false).alpha, 1.0);
        }
    }

    #[test]
    fn glass_active_foregrounds_include_the_close_buttons_independent_material_ink() {
        let tokens = super::super::preview_tokens(0x78d7c1, false, &Default::default());
        let palette = Palette {
            tokens,
            gradient: tokens.app,
            tab_close: gpui_kit::rgb(0x123456),
            dark: false,
        };
        assert_eq!(
            palette.foregrounds(Surface::ActiveTab),
            Foregrounds::new(&[
                rgba(tokens.selected_fg),
                rgba(tokens.selected_fg),
                rgba(palette.tab_close)
            ])
            .unwrap()
        );
    }

    #[test]
    fn glass_grade_preserves_opacity_direction_and_frozen_art_constants() {
        let tokens = super::super::preview_tokens(0x78d7c1, false, &Default::default());
        for (dark, saturation, brightness, rim) in
            [(false, 1.10, 1.02, 0.18), (true, 1.05, 0.92, 0.12)]
        {
            let clear = grade(tokens, dark, 0, false);
            let dense = grade(tokens, dark, 100, false);
            assert_eq!(clear.saturation, saturation);
            assert_eq!(clear.brightness, brightness);
            assert_eq!(clear.alpha, 0.0);
            assert_eq!(clear.rim_light, rim);
            assert_eq!(dense.alpha, 1.0);
            assert!((grade(tokens, dark, 20, false).alpha - 0.2).abs() < 1e-12);
        }
    }

    #[test]
    fn glass_tint_uses_current_token_overrides_and_selected_tab_token() {
        let mut settings = aether_core::Settings::default();
        settings
            .values
            .insert("colorAppBg".into(), "#123456".into());
        settings
            .values
            .insert("colorSelectedBg".into(), "#abcdef".into());
        let tokens = super::super::preview_tokens(0x78d7c1, false, &settings);
        assert_eq!(
            grade(tokens, false, 20, false).tint,
            [
                tokens.app.r as f64,
                tokens.app.g as f64,
                tokens.app.b as f64
            ]
        );
        assert_eq!(
            grade(tokens, false, 20, true).tint,
            [
                tokens.selected_bg.r as f64,
                tokens.selected_bg.g as f64,
                tokens.selected_bg.b as f64
            ]
        );
    }
}
