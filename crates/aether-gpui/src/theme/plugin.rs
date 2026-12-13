//! 主题插件的双色合成与灵感默认颜色；预览和真实应用使用同一组角色。
use super::*;
use aether_core::theme_plugins::{ThemePalette, ThemeRegistry};
use std::borrow::Cow;

pub(crate) const ENABLED_THEME_PLUGIN_ID: &str = "official.chinese-elegance";
pub(crate) const ELEGANCE_V2_ID: &str = "official.chinese-elegance-v2";

pub(crate) fn supports_theme_plugin(id: &str) -> bool {
    matches!(id, ENABLED_THEME_PLUGIN_ID | ELEGANCE_V2_ID)
}

pub(crate) fn active_palette(settings: &Settings) -> Option<ThemePalette> {
    let registry = ThemeRegistry::from_settings(settings);
    let active = registry.active.as_ref()?;
    supports_theme_plugin(&active.plugin_id)
        .then(|| registry.active_palette().cloned())
        .flatten()
}

// 非精确色板允许用户细节色覆盖包内默认颜色。
fn palette_settings<'a>(
    palette: &ThemePalette,
    settings: &'a Settings,
    _dark: bool,
) -> Cow<'a, Settings> {
    let Some(colors) = &palette.colors else {
        return Cow::Borrowed(settings);
    };
    let appearance = &colors.light;
    let mut effective = settings.clone();
    effective
        .values
        .insert("exactPaletteColors".into(), colors.exact.into());
    for (key, value) in appearance {
        if colors.exact
            || !effective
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
    match active_palette(settings) {
        Some(palette) => palette_settings(&palette, settings, dark),
        None => Cow::Borrowed(settings),
    }
}

pub(crate) fn exact_palette_colors(settings: &Settings) -> bool {
    active_palette(settings)
        .as_ref()
        .and_then(|palette| palette.colors.as_ref())
        .map_or_else(
            || settings.bool("exactPaletteColors"),
            |colors| colors.exact,
        )
}

pub fn surface_seed(settings: &Settings) -> Option<u32> {
    match active_palette(settings) {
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

pub(super) fn with_overrides(mut scheme: Scheme, settings: &Settings) -> Scheme {
    if settings.bool("exactPaletteColors") {
        return super::exact::scheme(scheme, settings);
    }
    for (key, role) in [
        ("colorTextPrimary", ColorRole::ON_SURFACE),
        ("colorTextSecondary", ColorRole::ON_SURFACE_VARIANT),
        ("colorAppBg", ColorRole::SURFACE),
        ("colorSearchBg", ColorRole::SURFACE_CONTAINER_HIGH),
    ] {
        if let Some(value) = settings
            .values
            .get(key)
            .and_then(|v| v.as_str())
            .and_then(parse_rgba)
        {
            scheme = scheme.with_role(
                role,
                Color {
                    r: value.r,
                    g: value.g,
                    b: value.b,
                    a: value.a,
                },
            );
        }
    }
    if let Some(panel) = settings
        .values
        .get("colorPanelBg")
        .and_then(|value| value.as_str())
        .and_then(parse_rgba)
    {
        let panel = Color {
            r: panel.r,
            g: panel.g,
            b: panel.b,
            a: panel.a,
        };
        if !settings
            .values
            .get("colorTextPrimary")
            .is_some_and(serde_json::Value::is_string)
        {
            let dark = Color::hex(0);
            let light = Color::hex(0xffffff);
            let ink = if dark.contrast(panel) >= light.contrast(panel) {
                dark
            } else {
                light
            };
            scheme = scheme.with_role(ColorRole::ON_SURFACE, ink);
            if !settings
                .values
                .get("colorTextSecondary")
                .is_some_and(serde_json::Value::is_string)
            {
                scheme = scheme.with_role(ColorRole::ON_SURFACE_VARIANT, ink);
            }
        }
        // 显式正文改变明暗时，只替换无法承载正文的派生容器；原有可读层次继续保留。
        for role in [
            ColorRole::SURFACE_DIM,
            ColorRole::SURFACE_BRIGHT,
            ColorRole::SURFACE_CONTAINER_LOWEST,
            ColorRole::SURFACE_CONTAINER_LOW,
            ColorRole::SURFACE_CONTAINER,
            ColorRole::SURFACE_CONTAINER_HIGHEST,
        ] {
            if scheme.get(ColorRole::ON_SURFACE).contrast(scheme.get(role)) < 4.5 {
                scheme = scheme.with_role(role, panel);
            }
        }
    }
    if !settings
        .values
        .get("colorTextPrimary")
        .is_some_and(serde_json::Value::is_string)
    {
        let background = scheme.get(ColorRole::SURFACE);
        if scheme.get(ColorRole::ON_SURFACE).contrast(background) < 4.5 {
            let dark = Color::hex(0);
            let light = Color::hex(0xffffff);
            let ink = if dark.contrast(background) >= light.contrast(background) {
                dark
            } else {
                light
            };
            scheme = scheme.with_role(ColorRole::ON_SURFACE, ink);
        }
    }
    scheme
}

pub(super) fn cached_scheme(seed: u32, surface: Option<u32>, _dark: bool) -> Scheme {
    let dark = palette_is_dark(surface.unwrap_or(seed));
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

fn contrast_scheme(seed: u32, surface_seed: u32, _dark: bool) -> Scheme {
    let dark = palette_is_dark(surface_seed);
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
    fn runtime_ignores_other_installed_theme_plugins_without_removing_their_data() {
        let legacy = aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
            "../../../../plugins/themes/chinese-colors.json"
        ))
        .unwrap();
        let supported = aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
            "../../../../plugins/themes/chinese-elegance.json"
        ))
        .unwrap();
        let mut registry = ThemeRegistry::default();
        registry.install(legacy.clone(), true).unwrap();
        registry.install(supported.clone(), true).unwrap();
        registry.select(&legacy.id, "zhuqing").unwrap();
        let mut settings = Settings::default();
        settings
            .set("themePlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();
        assert!(active_palette(&settings).is_none());
        assert_eq!(crate::theme::seed(&settings), 0xFFFFFF);
        registry
            .select(&supported.id, "star-sage")
            .expect("the enabled theme remains selectable");
        settings
            .set("themePlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();
        assert_eq!(active_palette(&settings).unwrap().id, "star-sage");
        assert_eq!(registry.packages.len(), 2, "old settings are retained");
    }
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
                    if delta(a_tokens.app, b_tokens.app) < 4. {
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
    fn active_elegance_palette_overrides_saved_surface_and_clearing_restores_it() {
        let package = aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
            "../../../../plugins/themes/chinese-elegance.json"
        ))
        .unwrap();
        let candidate = package
            .contributes
            .palettes
            .iter()
            .find(|palette| palette.id == "star-sage")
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
        registry.select(&package.id, &candidate.id).unwrap();
        settings.values.insert(
            "themePlugins".into(),
            serde_json::to_value(&registry).unwrap(),
        );
        for dark in [false, true] {
            let colors = candidate.colors.as_ref().unwrap();
            let mode = if dark { &colors.dark } else { &colors.light };
            assert_eq!(
                scheme_for_settings(seed(&settings), dark, &settings)
                    .get(ColorRole::SURFACE)
                    .to_argb()
                    & 0xffffff,
                parse_hex(&mode["colorAppBg"]).unwrap()
            );
        }
        registry.clear();
        settings.values.insert(
            "themePlugins".into(),
            serde_json::to_value(&registry).unwrap(),
        );
        assert_eq!(
            scheme_for_settings(seed(&settings), false, &settings),
            contrast_scheme(seed(&settings), 0x425066, false)
        );
    }

    #[test]
    fn exact_elegance_roles_override_saved_color_details_without_deleting_them() {
        let package = aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
            "../../../../plugins/themes/chinese-elegance.json"
        ))
        .unwrap();
        let palette = package
            .contributes
            .palettes
            .iter()
            .find(|palette| palette.id == "mist-slate")
            .unwrap();
        let mut registry = ThemeRegistry::default();
        registry.install(package.clone(), true).unwrap();
        registry.set_enabled(&package.id, true).unwrap();
        registry.select(&package.id, &palette.id).unwrap();
        let mut settings = Settings::default();
        settings
            .set("themePlugins", serde_json::to_value(registry).unwrap())
            .unwrap();
        settings.set("colorTextPrimary", "#ff0000".into()).unwrap();
        settings.set("colorPanelBg", "#00ff00".into()).unwrap();

        let effective = effective_settings(&settings, false);
        assert_eq!(effective.string("colorTextPrimary"), "#36434A");
        assert_eq!(effective.string("colorPanelBg"), "#BFC9CE");
        assert_eq!(settings.string("colorTextPrimary"), "#ff0000");
        assert_eq!(settings.string("colorPanelBg"), "#00ff00");
    }
}
