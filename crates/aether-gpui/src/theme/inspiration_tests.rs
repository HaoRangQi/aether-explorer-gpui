use super::*;
use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};
use serde_json::json;

#[test]
fn elegance_uses_only_reference_colors_and_keeps_the_first_color_on_every_surface() {
    let package = ThemePackage::parse(include_bytes!(
        "../../../../plugins/themes/chinese-elegance.json"
    ))
    .unwrap();
    let mut registry = ThemeRegistry::default();
    registry.install(package.clone(), true).unwrap();
    for candidate in &package.contributes.palettes {
        registry.select(&package.id, &candidate.id).unwrap();
        let mut settings = Settings::default();
        settings
            .set("themePlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();
        let colors = candidate.colors.as_ref().unwrap();
        let main = parse_hex(&colors.swatches[0]).unwrap();
        let allowed = colors
            .swatches
            .iter()
            .map(|s| parse_hex(s).unwrap())
            .chain([0, 0xffffff])
            .collect::<Vec<_>>();
        for dark in [false, true] {
            let scheme = scheme_for_settings(seed(&settings), dark, &settings);
            for role in [
                ColorRole::SURFACE,
                ColorRole::SURFACE_DIM,
                ColorRole::SURFACE_BRIGHT,
                ColorRole::SURFACE_CONTAINER_LOWEST,
                ColorRole::SURFACE_CONTAINER_LOW,
                ColorRole::SURFACE_CONTAINER,
                ColorRole::SURFACE_CONTAINER_HIGH,
                ColorRole::SURFACE_CONTAINER_HIGHEST,
                ColorRole::SURFACE_VARIANT,
                ColorRole::INSET,
            ] {
                assert_eq!(
                    scheme.get(role).to_argb() & 0xffffff,
                    main,
                    "{} dark={dark} {role:?} must use the main reference color",
                    candidate.id
                );
            }
            for role in ColorRole::ALL {
                let value = scheme.get(*role).to_argb() & 0xffffff;
                assert!(
                    allowed.contains(&value),
                    "{} dark={dark} {role:?}: unexpected #{value:06X}",
                    candidate.id
                );
            }
        }
    }
}

#[test]
fn inspiration_defaults_reach_preview_application_and_remain_readable() {
    let package = ThemePackage::parse(include_bytes!(
        "../../../../plugins/themes/chinese-elegance.json"
    ))
    .unwrap();
    assert!(supports_theme_plugin(&package.id));
    assert!(!supports_theme_plugin("official.chinese-colors"));
    check_package(package);
}

#[test]
fn elegance_v2_uses_its_lightest_surface_and_keeps_every_accent_readable() {
    let package = ThemePackage::parse(include_bytes!(
        "../../../../plugins/themes/chinese-elegance-v2.json"
    ))
    .unwrap();
    assert_eq!(package.id, "official.chinese-elegance-v2");
    assert_eq!(package.version, "2.0.0");
    assert!(supports_theme_plugin(&package.id));
    for palette in &package.contributes.palettes {
        let colors = palette.colors.as_ref().unwrap();
        for (mode, roles) in [("light", &colors.light), ("dark", &colors.dark)] {
            let selected_ink = if palette.id == "dawn-ash" {
                "#000000"
            } else {
                "#FFFFFF"
            };
            assert_eq!(
                roles["colorSelectedFg"], selected_ink,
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
            assert_eq!(preview.panel, parse_rgba(&source["colorPanelBg"]).unwrap());
            assert_eq!(preview.icon, parse_rgba(&source["colorIcon"]).unwrap());
            let scheme = scheme_for_settings(seed(&settings), dark, &settings);
            if candidate.id == "sea-moonstone" {
                // 青蓝底色必须覆盖整套容器，不能只改根背景而漏出米色种子的棕黄。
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
                    let color = scheme.get(role);
                    assert!(
                        color.b > color.r && color.g > color.r,
                        "sea-moonstone dark={dark} {role:?} lost its cool reference base: {color:?}"
                    );
                }
            }
            assert_eq!(preview.app, theme::rgba(scheme.get(ColorRole::SURFACE)));
            assert_eq!(preview.text, theme::rgba(scheme.get(ColorRole::ON_SURFACE)));
            let c = |c: Rgba| Color {
                r: c.r,
                g: c.g,
                b: c.b,
                a: c.a,
            };
            for role in [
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
                (preview.text, preview.app),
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
            assert_eq!(preview.icon, parse_rgba(&source["colorIcon"]).unwrap());
            assert_eq!(preview.app, parse_rgba(&source["colorAppBg"]).unwrap());
        }
        assert_eq!(settings.string("colorIcon"), "#12345680");
        assert_eq!(settings.string("colorAppBg"), "#123456");
    }
}
