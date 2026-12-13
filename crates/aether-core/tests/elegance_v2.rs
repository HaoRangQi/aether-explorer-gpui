use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};

fn original() -> ThemePackage {
    ThemePackage::parse(include_bytes!(
        "../../../plugins/themes/chinese-elegance.json"
    ))
    .unwrap()
}

fn revised() -> ThemePackage {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../plugins/themes/chinese-elegance-v2.json");
    ThemePackage::parse(&std::fs::read(path).expect("bundled Elegance 2.0 package")).unwrap()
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
fn elegance_v2_keeps_all_original_swatches_and_uses_the_lightest_as_its_surface() {
    let old = original();
    let new = revised();
    assert_eq!(new.id, "official.chinese-elegance-v2");
    assert_eq!(new.version, "2.0.0");
    assert_eq!(
        new.contributes.palettes.len(),
        old.contributes.palettes.len()
    );
    for (before, after) in old
        .contributes
        .palettes
        .iter()
        .zip(&new.contributes.palettes)
    {
        assert_eq!(before.id, after.id);
        let mut old_swatches = before.colors.as_ref().unwrap().swatches.clone();
        let colors = after.colors.as_ref().unwrap();
        let mut new_swatches = colors.swatches.clone();
        old_swatches.sort();
        new_swatches.sort();
        assert_eq!(
            old_swatches, new_swatches,
            "{} changed original colors",
            after.id
        );
        let lightest = colors
            .swatches
            .iter()
            .max_by(|a, b| luminance(a).total_cmp(&luminance(b)))
            .unwrap();
        assert_eq!(&colors.swatches[0], lightest, "{} surface", after.id);
        assert!(colors.exact);
        assert_eq!(
            colors.light, colors.dark,
            "{} was recolored by its theme slot",
            after.id
        );
        for role in ["colorAppBg", "colorPanelBg", "colorSearchBg"] {
            assert_eq!(&colors.light[role], lightest, "{} {role}", after.id);
        }
        // The lightest swatch is the continuous reading surface; dark ink stays readable
        // there while selected/deep-accent controls retain white foreground separately.
        let ink = "#000000";
        for role in ["colorTextPrimary", "colorTextSecondary", "colorHoverFg"] {
            assert_eq!(colors.light[role], ink, "{} {role}", after.id);
        }
        let selected_ink = if after.id == "dawn-ash" {
            "#000000"
        } else {
            "#FFFFFF"
        };
        assert_eq!(colors.light["colorSelectedFg"], selected_ink);
    }
}

#[test]
fn elegance_v2_installs_and_switches_without_replacing_or_recoloring_the_original() {
    let old = original();
    let new = revised();
    let mut registry = ThemeRegistry::default();
    registry.install(old.clone(), true).unwrap();
    registry.set_enabled(&old.id, true).unwrap();
    registry.select(&old.id, "star-sage").unwrap();
    registry.install(new.clone(), true).unwrap();
    registry.set_enabled(&new.id, true).unwrap();
    assert_eq!(registry.active.as_ref().unwrap().plugin_id, old.id);
    let original_install = registry
        .packages
        .iter()
        .find(|p| p.package.id == old.id)
        .unwrap()
        .clone();
    registry.select(&new.id, "star-sage").unwrap();
    assert_eq!(
        registry
            .active_palette()
            .unwrap()
            .colors
            .as_ref()
            .unwrap()
            .light["colorAppBg"],
        "#F7EAE2"
    );
    assert_eq!(
        registry.packages.iter().find(|p| p.package.id == old.id),
        Some(&original_install)
    );
    registry.select(&old.id, "star-sage").unwrap();
    assert_eq!(
        registry.active_palette().unwrap(),
        &old.contributes.palettes[9]
    );
    assert_eq!(
        registry.packages.iter().find(|p| p.package.id == old.id),
        Some(&original_install)
    );
}
