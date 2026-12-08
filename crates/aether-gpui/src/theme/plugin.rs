//! 主题插件的双色合成与灵感默认颜色；预览和真实应用使用同一组角色。
use super::*;
use aether_core::theme_plugins::{ThemePalette, ThemeRegistry};
use std::borrow::Cow;

// 包内颜色作为默认值，用户后来设置的细节颜色继续优先。
fn palette_settings<'a>(
    palette: &ThemePalette,
    settings: &'a Settings,
    dark: bool,
) -> Cow<'a, Settings> {
    let Some(colors) = &palette.colors else {
        return Cow::Borrowed(settings);
    };
    let appearance = if dark { &colors.dark } else { &colors.light };
    let mut effective = settings.clone();
    for (key, value) in appearance {
        if !effective
            .values
            .get(key)
            .is_some_and(|value| value.is_string())
        {
            effective.values.insert(key.clone(), value.clone().into());
        }
    }
    Cow::Owned(effective)
}

pub(super) fn effective_settings(settings: &Settings, dark: bool) -> Cow<'_, Settings> {
    let registry = ThemeRegistry::from_settings(settings);
    match registry.active_palette() {
        Some(palette) => palette_settings(palette, settings, dark),
        None => Cow::Borrowed(settings),
    }
}

pub fn surface_seed(settings: &Settings) -> Option<u32> {
    let registry = ThemeRegistry::from_settings(settings);
    match registry.active_palette() {
        Some(palette) => palette.surface_seed.as_deref().and_then(parse_hex),
        None => parse_hex(settings.string("surfaceSeed")),
    }
}

pub fn scheme_for_settings(seed: u32, dark: bool, settings: &Settings) -> Scheme {
    let scheme = cached_scheme(seed, surface_seed(settings), dark);
    with_overrides(scheme, &effective_settings(settings, dark))
}

pub fn preview_theme_tokens(
    candidate: &ThemePalette,
    dark: bool,
    settings: &Settings,
) -> WorkbenchTokens {
    let seed = parse_hex(&candidate.seed).unwrap_or(DEFAULT_SEED);
    let surface = candidate.surface_seed.as_deref().and_then(parse_hex);
    let effective = palette_settings(candidate, settings, dark);
    let scheme = with_overrides(cached_scheme(seed, surface, dark), &effective);
    resolve_with(&effective, |role| theme::rgba(scheme.get(role)))
}

pub(super) fn cached_scheme(seed: u32, surface: Option<u32>, dark: bool) -> Scheme {
    PREVIEW_SCHEMES.with(|schemes| {
        let mut schemes = schemes.borrow_mut();
        if let Some((_, _, _, scheme)) = schemes
            .iter()
            .find(|(s, b, d, _)| *s == seed && *b == surface && *d == dark)
        {
            return *scheme;
        }
        let scheme = match surface {
            None => palette(seed, dark),
            Some(surface) => contrast_scheme(seed, surface, dark),
        };
        if schemes.len() == 128 {
            schemes.remove(0);
        }
        schemes.push((seed, surface, dark, scheme));
        scheme
    })
}

fn contrast_scheme(seed: u32, surface_seed: u32, dark: bool) -> Scheme {
    let accent = palette(seed, dark);
    let mut scheme = palette(surface_seed, dark);
    if dark {
        let surface = Hct::from_argb(0xff00_0000 | surface_seed);
        for (role, tone) in [
            (ColorRole::SURFACE, 16.),
            (ColorRole::SURFACE_DIM, 14.),
            (ColorRole::SURFACE_BRIGHT, 28.),
            (ColorRole::SURFACE_CONTAINER_LOWEST, 16.),
            (ColorRole::SURFACE_CONTAINER_LOW, 19.),
            (ColorRole::SURFACE_CONTAINER, 22.),
            (ColorRole::SURFACE_CONTAINER_HIGH, 25.),
            (ColorRole::SURFACE_CONTAINER_HIGHEST, 29.),
        ] {
            scheme = scheme.with_role(
                role,
                Color::argb(Hct::from_hct(surface.hue(), 14., tone).argb()),
            );
        }
    }
    for role in [
        ColorRole::PRIMARY,
        ColorRole::ON_PRIMARY,
        ColorRole::PRIMARY_CONTAINER,
        ColorRole::ON_PRIMARY_CONTAINER,
        ColorRole::SECONDARY,
        ColorRole::ON_SECONDARY,
        ColorRole::SECONDARY_CONTAINER,
        ColorRole::ON_SECONDARY_CONTAINER,
        ColorRole::TERTIARY,
        ColorRole::ON_TERTIARY,
        ColorRole::TERTIARY_CONTAINER,
        ColorRole::ON_TERTIARY_CONTAINER,
    ] {
        scheme = scheme.with_role(role, accent.get(role));
    }
    scheme
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn traditional_choices_have_distinct_reading_surfaces_in_both_modes() {
        let package = aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
            "../../../../plugins/themes/chinese-colors.json"
        ))
        .unwrap();
        let choices = package
            .contributes
            .palettes
            .iter()
            .filter(|p| p.category == aether_core::theme_plugins::ThemeCategory::Traditional)
            .collect::<Vec<_>>();
        let mut failures = Vec::new();
        for dark in [false, true] {
            for (i, a) in choices.iter().enumerate() {
                let a_tokens = preview_theme_tokens(a, dark, &Settings::default());
                for b in choices.iter().skip(i + 1) {
                    let b_tokens = preview_theme_tokens(b, dark, &Settings::default());
                    let delta = |a: Rgba, b: Rgba| {
                        ((a.r - b.r).powi(2) + (a.g - b.g).powi(2) + (a.b - b.b).powi(2)).sqrt()
                            * 255.
                    };
                    if delta(a_tokens.app, b_tokens.app) < 12. {
                        failures.push(format!(
                            "{} / {} dark={dark}: surface distance {}",
                            a.id,
                            b.id,
                            delta(a_tokens.app, b_tokens.app)
                        ));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn active_traditional_palette_overrides_saved_surface_and_clearing_restores_it() {
        let package = aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
            "../../../../plugins/themes/chinese-colors.json"
        ))
        .unwrap();
        let mut settings = Settings::default();
        settings
            .values
            .insert("surfaceSeed".into(), json!("#425066"));
        for dark in [false, true] {
            let expected = contrast_scheme(DEFAULT_SEED, 0x425066, dark);
            assert_eq!(scheme_for_settings(DEFAULT_SEED, dark, &settings), expected);
            assert_eq!(
                preview_tokens(DEFAULT_SEED, dark, &settings),
                resolve_with(&settings, |role| theme::rgba(expected.get(role)))
            );
        }
        let mut registry = ThemeRegistry::default();
        registry.install(package.clone(), true).unwrap();
        registry.set_enabled(&package.id, true).unwrap();
        registry.select(&package.id, "zhuqing").unwrap();
        settings.values.insert(
            "themePlugins".into(),
            serde_json::to_value(&registry).unwrap(),
        );
        for dark in [false, true] {
            assert_eq!(
                scheme_for_settings(seed(&settings), dark, &settings),
                palette(0x257552, dark)
            );
        }
        registry.clear();
        settings.values.insert(
            "themePlugins".into(),
            serde_json::to_value(&registry).unwrap(),
        );
        assert_eq!(
            scheme_for_settings(seed(&settings), false, &settings),
            contrast_scheme(DEFAULT_SEED, 0x425066, false)
        );
    }
}
