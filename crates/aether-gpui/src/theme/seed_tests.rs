use super::*;

#[test]
fn workbench_surfaces_separate_page_paper_controls_and_tracks() {
    for &(name, seed) in SEEDS {
        let scheme = palette(seed, false);
        let roles = [
            ColorRole::SURFACE,
            ColorRole::SURFACE_CONTAINER_LOWEST,
            ColorRole::SURFACE_CONTAINER_LOW,
            ColorRole::SURFACE_CONTAINER_HIGHEST,
        ];
        let [page, paper, block, track] = roles.map(|role| {
            let surface = scheme.get(role);
            for ink in [ColorRole::ON_SURFACE, ColorRole::ON_SURFACE_VARIANT] {
                assert!(
                    scheme.get(ink).contrast(surface) >= 4.5,
                    "{name}: {ink:?} on {role:?}"
                );
            }
            Hct::from_argb(surface.to_argb())
        });
        assert!(
            paper.tone() - page.tone() >= 3.5,
            "{name}: paper merges with page"
        );
        let direction = if palette_is_dark(seed) { 1. } else { -1. };
        assert!(
            (block.tone() - paper.tone()) * direction >= 3.5,
            "{name}: control merges with paper"
        );
        assert!(
            (track.tone() - block.tone()) * direction >= 5.,
            "{name}: track merges with control"
        );
        assert!(
            paper.chroma() <= 5. && block.chroma() <= 6.,
            "{name}: reading surfaces compete with accents"
        );
    }
}

#[test]
fn every_base_palette_is_identical_in_both_theme_slots_and_readable() {
    for (name, seed) in SEEDS {
        let light = palette(*seed, false);
        let dark = palette(*seed, true);
        assert_eq!(
            light, dark,
            "{name}: theme slots must not recolor a palette"
        );
        assert!(
            light
                .get(ColorRole::ON_SURFACE)
                .contrast(light.get(ColorRole::SURFACE))
                >= 4.5,
            "{name}"
        );
    }
}

#[test]
fn new_choices_precede_all_original_colors_without_changing_the_default() {
    assert_eq!(
        &SEEDS[..3],
        &[("白色", 0xFFFFFF), ("黑色", 0x000000), ("豆芽绿", 0xC7EDCC)]
    );
    assert_eq!(
        &SEEDS[3..],
        &[
            ("薄荷", 0x78D7C1),
            ("鸢尾", 0xCFB8F4),
            ("樱粉", 0xE8B2CD),
            ("晴空", 0x91CBF7),
            ("蜜桃", 0xFFB98C),
            ("鼠尾草", 0x789262),
            ("天空", 0x5B8FB9),
            ("紫藤", 0x9A86B7),
            ("玫瑰", 0xBC7C8F),
            ("琥珀", 0xC39B56),
            ("石墨", 0x73817A),
            ("青瓷", 0x6EAAA0),
            ("海盐", 0x83B3BD),
            ("胭脂", 0xB86372),
            ("秋香", 0xA9A45E),
            ("黛蓝", 0x586F91),
            ("杏仁", 0xC9A78A),
            ("藤萝", 0xA894BE),
            ("松烟", 0x59756A),
            ("月白", 0xA6BBC2),
        ]
    );
    assert_eq!(seed(&Settings::default()), 0xFFFFFF);
}

#[test]
fn white_and_black_use_neutral_surfaces_text_and_selection_in_both_modes() {
    for seed in [0xFFFFFF, 0x000000] {
        for dark in [false, true] {
            let scheme = palette(seed, dark);
            for role in [
                ColorRole::SURFACE,
                ColorRole::SURFACE_CONTAINER_LOWEST,
                ColorRole::SURFACE_CONTAINER_LOW,
                ColorRole::SURFACE_CONTAINER_HIGH,
                ColorRole::ON_SURFACE,
                ColorRole::ON_SURFACE_VARIANT,
                ColorRole::PRIMARY,
                ColorRole::ON_PRIMARY,
                ColorRole::PRIMARY_CONTAINER,
                ColorRole::ON_PRIMARY_CONTAINER,
                ColorRole::SECONDARY_CONTAINER,
                ColorRole::ON_SECONDARY_CONTAINER,
                ColorRole::TERTIARY_CONTAINER,
                ColorRole::OUTLINE,
                ColorRole::OUTLINE_VARIANT,
            ] {
                let color = scheme.get(role).to_argb();
                let (r, g, b) = ((color >> 16) & 255, (color >> 8) & 255, color & 255);
                assert_eq!((r, g), (g, b), "seed={seed:06X} dark={dark} role={role:?}");
            }
        }
    }
}

#[test]
fn sprout_green_keeps_its_green_surface_and_saved_preview_in_both_modes() {
    let mut settings = Settings::default();
    settings.set("accentColor", "#C7EDCC".into()).unwrap();
    for dark in [false, true] {
        let scheme = scheme_for_settings(seed(&settings), dark, &settings);
        let surface = scheme.get(ColorRole::SURFACE);
        assert!(surface.g > surface.r && surface.g > surface.b);
        assert_eq!(
            preview_tokens(0xC7EDCC, dark, &settings),
            resolve_with(&settings, |role| theme::rgba(scheme.get(role)))
        );
    }
}
