use aether_core::theme_plugins::ThemePackage;

fn package() -> ThemePackage {
    ThemePackage::parse(include_bytes!(
        "../../../plugins/themes/chinese-elegance-v2.json"
    ))
    .unwrap()
}

fn luminance(hex: &str) -> f64 {
    let value = u32::from_str_radix(&hex[1..], 16).unwrap();
    [16, 8, 0]
        .into_iter()
        .zip([0.2126, 0.7152, 0.0722])
        .map(|(shift, weight)| {
            let c = ((value >> shift) & 255) as f64 / 255.;
            weight
                * if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
        })
        .sum()
}

#[test]
fn elegance_v2_keeps_stable_palette_ids_and_uses_the_lightest_surface() {
    let package = package();
    assert_eq!(package.id, "official.chinese-elegance-v2");
    assert_eq!(package.version, "2.0.0");
    let ids = [
        "mist-slate",
        "bamboo-jade",
        "gold-rust-blue",
        "celestial-periwinkle",
        "tea-celadon",
        "apple-rosewood",
        "mountain-coral",
        "dawn-ash",
        "ochre-apricot",
        "star-sage",
    ];
    assert_eq!(package.contributes.palettes.len(), ids.len());
    for (palette, id) in package.contributes.palettes.iter().zip(ids) {
        assert_eq!(palette.id, id);
        let colors = palette.colors.as_ref().unwrap();
        let lightest = colors
            .swatches
            .iter()
            .max_by(|a, b| luminance(a).total_cmp(&luminance(b)))
            .unwrap();
        assert_eq!(&colors.swatches[0], lightest, "{id} surface");
        assert!(colors.exact);
        assert_eq!(
            colors.light, colors.dark,
            "{} was recolored by its theme slot",
            id
        );
        for role in ["colorAppBg", "colorPanelBg", "colorSearchBg"] {
            assert_eq!(&colors.light[role], lightest, "{id} {role}");
        }
        let ink = if id == "tea-celadon" {
            "#000000"
        } else {
            "#FFFFFF"
        };
        for role in ["colorTextPrimary", "colorTextSecondary", "colorHoverFg"] {
            assert_eq!(colors.light[role], ink, "{id} {role}");
        }
        assert_eq!(colors.light["colorSelectedFg"], "#FFFFFF");
    }
}
