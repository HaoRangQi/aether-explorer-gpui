//! 高级颜色使用 CSS 的 RGBA 顺序；强调色 seed 仍由原六位解析器处理。
use gpui_kit::{Rgba, rgb, rgba};

pub fn parse_rgba(value: &str) -> Option<Rgba> {
    let digits = value.strip_prefix('#')?;
    if !matches!(digits.len(), 6 | 8) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some(if digits.len() == 8 {
        rgba(value)
    } else {
        rgb(value)
    })
}

pub fn color_hex(value: impl Into<Rgba>) -> String {
    let value = value.into();
    let channel = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    let mut hex = format!(
        "#{:02X}{:02X}{:02X}",
        channel(value.r),
        channel(value.g),
        channel(value.b)
    );
    if channel(value.a) < 255 {
        hex.push_str(&format!("{:02X}", channel(value.a)));
    }
    hex
}

pub(crate) fn is_background(key: &str) -> bool {
    matches!(
        key,
        "colorSelectedBg"
            | "colorHoverBg"
            | "colorPanelBg"
            | "colorActiveIconBg"
            | "colorTagSelected"
            | "colorSearchBg"
            | "colorAppBg"
    )
}

pub(crate) fn surface_opacity(settings: &aether_core::Settings, key: Option<&str>) -> u32 {
    if key.is_some_and(|k| parse_rgba(settings.string(k)).is_some()) {
        100
    } else {
        settings.number("transparency").clamp(0.0, 100.0) as u32
    }
}

pub(crate) fn wallpaper_opacity(settings: &aether_core::Settings) -> f64 {
    1.0 - settings.number("wallpaperBlur").clamp(0.0, 100.0) / 100.0 * 0.82
}

pub(crate) fn wallpaper_surface_opacity(
    settings: &aether_core::Settings,
    key: Option<&str>,
) -> u32 {
    if key.is_some_and(|k| parse_rgba(settings.string(k)).is_some()) {
        100
    } else {
        (surface_opacity(settings, None) as f64
            * settings.number("wallpaperBlur").clamp(0.0, 100.0)
            / 100.0)
            .round() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wallpaper_blur_controls_default_tint_but_preserves_explicit_alpha() {
        let mut settings = aether_core::Settings::default();
        settings.set("transparency", 60.into()).unwrap();
        for (blur, image_alpha, surface) in [(0, 1.0, 0), (50, 0.59, 30), (100, 0.18, 60)] {
            settings.set("wallpaperBlur", blur.into()).unwrap();
            assert!((wallpaper_opacity(&settings) - image_alpha).abs() < 1e-12);
            assert_eq!(
                wallpaper_surface_opacity(&settings, Some("colorPanelBg")),
                surface
            );
        }
        settings.set("wallpaperBlur", 0.into()).unwrap();
        settings.set("colorPanelBg", "#12345680".into()).unwrap();
        assert_eq!(
            wallpaper_surface_opacity(&settings, Some("colorPanelBg")),
            100
        );
        assert_eq!(wallpaper_surface_opacity(&settings, None), 0);
        settings
            .set("colorPanelBg", serde_json::Value::Null)
            .unwrap();
        assert_eq!(
            wallpaper_surface_opacity(&settings, Some("colorPanelBg")),
            0
        );
    }
    #[test]
    fn transparency_explicit_background_alpha_overrides_global_opacity() {
        let mut settings = aether_core::Settings::default();
        settings.set("transparency", 0.into()).unwrap();
        assert_eq!(surface_opacity(&settings, Some("colorAppBg")), 0);
        settings.set("colorAppBg", "#12345680".into()).unwrap();
        assert_eq!(surface_opacity(&settings, Some("colorAppBg")), 100);
        assert_eq!(surface_opacity(&settings, None), 0);
        settings.set("colorAppBg", "#123456".into()).unwrap();
        assert_eq!(surface_opacity(&settings, Some("colorAppBg")), 100);
        settings.set("colorAppBg", serde_json::Value::Null).unwrap();
        assert_eq!(surface_opacity(&settings, Some("colorAppBg")), 0);
    }
    #[test]
    fn transparency_hex_round_trip_preserves_zero_partial_and_opaque_alpha() {
        for (text, expected) in [
            ("#123456", 0x123456ff),
            ("#12345600", 0x12345600),
            ("#12345680", 0x12345680),
            ("#abcdefFF", 0xabcdefff),
        ] {
            let color = parse_rgba(text).unwrap();
            assert_eq!(color, rgba(expected));
            assert_eq!(parse_rgba(&color_hex(color)), Some(color));
        }
        for invalid in [
            "#12345",
            "#1234567",
            "#123456GG",
            "#１２３４５６",
            "+123456",
            "123456",
        ] {
            assert!(parse_rgba(invalid).is_none());
        }
    }
}
