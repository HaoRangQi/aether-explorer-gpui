use super::*;
use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};
use serde_json::json;

#[test]
fn elegance_v2_uses_its_lightest_surface_and_keeps_every_accent_readable() {
    let package = ThemePackage::parse(include_bytes!(
        "../../../../plugins/themes/chinese-elegance-v2.json"
    ))
    .unwrap();
    assert_eq!(package.id, "official.chinese-elegance-v2");
    assert_eq!(package.version, "2.0.0");
    assert!(supports_theme_plugin(&package.id));
    assert!(!supports_theme_plugin("official.chinese-colors"));
    for palette in &package.contributes.palettes {
        let colors = palette.colors.as_ref().unwrap();
        for (mode, roles) in [("light", &colors.light), ("dark", &colors.dark)] {
            let ink = if palette.id == "tea-celadon" {
                "#000000"
            } else {
                "#FFFFFF"
            };
            for role in ["colorTextPrimary", "colorTextSecondary", "colorHoverFg"] {
                assert_eq!(roles[role], ink, "{} {mode} {role}", palette.id);
            }
            assert_eq!(
                roles["colorSelectedFg"], "#FFFFFF",
                "{} {mode}: deep accent controls keep readable ink",
                palette.id
            );
            assert_eq!(
                roles["colorSelectedBg"], colors.swatches[2],
                "{} {mode}: white ink sits on the deepest swatch",
                palette.id
            );
        }
    }
    check_package(package);
}

fn check_package(package: ThemePackage) {
    let mut registry = ThemeRegistry::default();
    registry.install(package.clone(), true).unwrap();
    for candidate in package
        .contributes
        .palettes
        .iter()
        .filter(|p| p.colors.is_some())
    {
        registry.select(&package.id, &candidate.id).unwrap();
        let mut settings = Settings::default();
        settings
            .set("themePlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();
        for dark in [false, true] {
            let colors = candidate.colors.as_ref().unwrap();
            let source = if dark { &colors.dark } else { &colors.light };
            let preview = preview_theme_tokens(candidate, dark, &settings);
            assert_eq!(
                preview.app,
                parse_rgba(&source["colorAppBg"]).unwrap(),
                "{} dark={dark}",
                candidate.id
            );
            assert_eq!(
                preview.text,
                parse_rgba(&source["colorTextPrimary"]).unwrap()
            );
            assert_eq!(
                preview.secondary,
                parse_rgba(&source["colorTextSecondary"]).unwrap()
            );
            assert_eq!(
                preview.hover_fg,
                parse_rgba(&source["colorHoverFg"]).unwrap()
            );
            assert_eq!(
                preview.selected_fg,
                parse_rgba(&source["colorSelectedFg"]).unwrap()
            );
            if candidate.id != "tea-celadon" {
                assert_ne!(
                    preview.panel, preview.app,
                    "{} needs a white-text backing",
                    candidate.id
                );
                assert_ne!(preview.hover_bg, preview.panel);
            } else {
                assert_eq!(preview.panel, parse_rgba(&source["colorPanelBg"]).unwrap());
                assert_eq!(preview.icon, parse_rgba(&source["colorIcon"]).unwrap());
            }
            let scheme = scheme_for_settings(seed(&settings), dark, &settings);
            assert_eq!(preview.panel, theme::rgba(scheme.get(ColorRole::SURFACE)));
            assert_eq!(preview.text, theme::rgba(scheme.get(ColorRole::ON_SURFACE)));
            let c = |c: Rgba| Color {
                r: c.r,
                g: c.g,
                b: c.b,
                a: c.a,
            };
            for role in [
                ColorRole::SURFACE,
                ColorRole::SURFACE_DIM,
                ColorRole::SURFACE_BRIGHT,
                ColorRole::SURFACE_CONTAINER_LOWEST,
                ColorRole::SURFACE_CONTAINER_LOW,
                ColorRole::SURFACE_CONTAINER,
                ColorRole::SURFACE_CONTAINER_HIGH,
                ColorRole::SURFACE_CONTAINER_HIGHEST,
            ] {
                assert!(
                    c(preview.text).contrast(scheme.get(role)) >= 4.5,
                    "{} dark={dark} {role:?}: unreadable container text",
                    candidate.id
                );
            }
            for (ink, paper) in [
                (preview.text, preview.workspace),
                (preview.text, preview.panel),
                (preview.secondary, preview.panel),
                (preview.text, preview.search),
                (preview.selected_fg, preview.selected_bg),
                (preview.hover_fg, preview.hover_bg),
            ] {
                assert!(
                    c(ink).contrast(c(paper)) >= 4.5,
                    "{} dark={dark} contrast={}",
                    candidate.id,
                    c(ink).contrast(c(paper))
                );
            }
        }
        settings.set("colorIcon", json!("#12345680")).unwrap();
        settings.set("colorAppBg", json!("#123456")).unwrap();
        for dark in [false, true] {
            let preview = preview_theme_tokens(candidate, dark, &settings);
            let colors = candidate.colors.as_ref().unwrap();
            let source = if dark { &colors.dark } else { &colors.light };
            let plain = preview_theme_tokens(candidate, dark, &Settings::default());
            assert_eq!(preview, plain);
            assert_eq!(preview.app, parse_rgba(&source["colorAppBg"]).unwrap());
        }
        assert_eq!(settings.string("colorIcon"), "#12345680");
        assert_eq!(settings.string("colorAppBg"), "#123456");
    }
}
