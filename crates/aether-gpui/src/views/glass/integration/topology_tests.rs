use super::*;

fn rect(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
}

fn layout() -> Layout {
    let strip = rect(239., 0., 300., 48.);
    Layout {
        viewport: rect(0., 0., 600., 400.),
        scale: 2.,
        slots: [
            None,
            None,
            Some(Placement::new(42, rect(210., 7., 120., 34.), strip)),
        ],
        tab_foregrounds: [Some(Placement::new(42, rect(260., 15., 17., 17.), strip)); 3],
        components: Vec::new(),
        panel: None,
    }
}

#[::core::prelude::v1::test]
fn component_lenses_use_the_actual_clip_and_release_hidden_or_excess_regions() {
    let mut layout = layout();
    let bounds = rect(15., 20., 100., 40.);
    let mut lens = ComponentLens {
        path: 12,
        bounds,
        mask: bounds,
        radius: 8,
        base: rgb(0x123456),
        foreground: Some([rgb(0xede7fa), rgb(0xbbb3d2)]),
    };
    assert_eq!(layout.register(lens), Some(super::super::HOST_SLOTS));
    assert_eq!(layout.register(lens), Some(super::super::HOST_SLOTS));
    let before = layout.geometry_key();
    lens.mask = rect(15., 35., 100., 25.);
    layout.register(lens);
    assert_ne!(before, layout.geometry_key());
    assert_eq!(layout.components.len(), 1);
    let fixture = super::super::pipeline::tests::Fixture::new();
    let mut ui = ui(&fixture.source);
    ui.update_layout(layout.clone());
    let request = ui.take_request().unwrap();
    let slot = request.slots.last().unwrap().unwrap();
    assert_eq!(slot.radius, 8.);
    assert_eq!(slot.grade.tint, material::rgb(lens.base));
    let mut palette = ui.inputs.as_ref().unwrap().palette;
    palette.tokens.text = rgb(0xede7fa);
    palette.tokens.secondary = rgb(0xbbb3d2);
    assert_eq!(
        slot.foregrounds,
        palette.foregrounds(Surface::Toolbar).auto_contrast(true)
    );
    assert_eq!(slot.bounds.size.y, 40.);
    let mut hidden = layout.clone();
    hidden.components.clear();
    lens.mask = rect(0., 0., 0., 0.);
    assert!(hidden.register(lens).is_none());
    lens.mask = bounds;
    lens.bounds = rect(0., 0., 4096., 4096.);
    assert!(hidden.register(lens).is_none());
    ui.update_layout(hidden);
    assert_eq!(
        ui.take_request().unwrap().slots.len(),
        super::super::HOST_SLOTS
    );
    lens.bounds = bounds;
    for path in 100..130 {
        lens.path = path;
        layout.register(lens);
    }
    assert_eq!(layout.components.len(), super::super::MAX_COMPONENTS);
}

fn ui(source: &WallpaperSource) -> GlassUi {
    let tokens = crate::theme::preview_tokens(0x78d7c1, false, &Default::default());
    GlassUi {
        revision: 1,
        inputs: Some(Inputs {
            style: Some((
                SurfaceGrade {
                    saturation: 110,
                    brightness: 102,
                    rim_light: 18,
                },
                3,
            )),
            wallpaper_mode: true,
            permitted: true,
            source: Some(source.clone()),
            wallpaper_revision: source.revision(),
            wallpaper_opacity: 0.18,
            palette: Palette {
                tokens,
                gradient: tokens.app,
                tab_close: tokens.secondary,
                dark: false,
            },
            gradient: false,
            range: 60,
            opacities: [20; 3],
            auto_contrast: true,
        }),
        ..GlassUi::default()
    }
}

fn assert_cohort_changes_only_across_empty(
    source: &WallpaperSource,
    [empty, empty_jitter, visible, visible_jitter]: [Layout; 4],
) {
    for (before, jitter, after) in [
        (&empty, &empty_jitter, &visible),
        (&visible, &visible_jitter, &empty),
    ] {
        for candidate in [jitter, after] {
            for (a, b) in before
                .slots
                .iter()
                .chain(&before.tab_foregrounds)
                .zip(candidate.slots.iter().chain(&candidate.tab_foregrounds))
            {
                assert_eq!(
                    a.map(|p| p.quantized(1.)),
                    b.map(|p| p.quantized(1.)),
                    "the numerical raster keys deliberately remain identical"
                );
            }
        }
        let mut ui = ui(source);
        ui.update_layout(before.clone());
        let request = ui.take_request().unwrap();
        let accepted_geometry = ui.geometry.clone();
        ui.update_layout(jitter.clone());
        assert_eq!(ui.geometry, accepted_geometry);
        assert!(
            ui.take_request().is_none(),
            "jitter within the same empty/nonempty state must reuse the cohort"
        );
        ui.update_layout(after.clone());
        assert_ne!(
            ui.geometry, accepted_geometry,
            "crossing empty must reject the previously accepted paint geometry"
        );
        let changed = ui
            .take_request()
            .expect("crossing empty freezes a new request");
        assert_ne!(changed.key.geometry, request.key.geometry);
        assert!(
            !request.matches(&changed),
            "an old cohort cannot pass the new key"
        );
    }
}

#[::core::prelude::v1::test]
fn geometry_key_preserves_each_slots_empty_to_fractional_mask_transition() {
    let fixture = super::super::pipeline::tests::Fixture::new();
    for slot in 0..3 {
        let layouts = [0., -0.05, 0.1, 0.15].map(|offset| {
            let mut layout = layout();
            layout.slots[slot] = Some(Placement::new(
                if slot == Slot::ActiveTab as usize {
                    42
                } else {
                    0
                },
                rect(210. + offset, 7., 29., 34.),
                rect(239., 0., 300., 48.),
            ));
            layout
        });
        assert_eq!(layouts[0].slots[slot].unwrap().mask.size.width, px(0.));
        let visible_width = layouts[2].slots[slot].unwrap().mask.size.width;
        assert!(visible_width > px(0.) && visible_width < px(0.2));
        assert_cohort_changes_only_across_empty(&fixture.source, layouts);
    }
}

#[::core::prelude::v1::test]
fn geometry_key_preserves_each_foregrounds_empty_to_fractional_scroll_transition() {
    let fixture = super::super::pipeline::tests::Fixture::new();
    for foreground in 0..3 {
        let layouts = [0., -0.05, 0.1, 0.15].map(|offset| {
            let mut layout = layout();
            let strip = rect(239., 0., 300., 48.);
            layout.slots[2] = Some(Placement::new(
                42,
                rect(210. + offset, 7., 120., 34.),
                strip,
            ));
            layout.tab_foregrounds[foreground] = Some(Placement::new(
                42,
                rect(222. + offset, 15., 17., 17.),
                strip,
            ));
            layout
        });
        assert_eq!(
            layouts[0].tab_foregrounds[foreground]
                .unwrap()
                .mask
                .size
                .width,
            px(0.)
        );
        let visible_width = layouts[2].tab_foregrounds[foreground]
            .unwrap()
            .mask
            .size
            .width;
        assert!(visible_width > px(0.) && visible_width < px(0.2));
        assert_cohort_changes_only_across_empty(&fixture.source, layouts);
    }
}

#[::core::prelude::v1::test]
fn geometry_key_uses_the_final_foreground_intersection_with_the_active_slot() {
    let fixture = super::super::pipeline::tests::Fixture::new();
    for foreground in 0..3 {
        let layouts = [0., -0.05, 0.1, 0.15].map(|offset| {
            let mut layout = layout();
            layout.slots[2] = Some(Placement::new(
                42,
                rect(210., 7., 120., 34.),
                rect(239. - offset, 0., 300., 48.),
            ));
            layout.tab_foregrounds[foreground] = Some(Placement::new(
                42,
                rect(222., 15., 17., 17.),
                layout.viewport,
            ));
            layout
        });
        let final_width = |layout: &Layout| {
            let mask = layout.tab_foregrounds[foreground].unwrap().mask;
            assert_eq!(
                mask.size.width,
                px(17.),
                "the registered mask stays nonempty"
            );
            mask.intersect(&layout.slots[2].unwrap().mask).size.width
        };
        assert_eq!(final_width(&layouts[0]), px(0.));
        assert!(final_width(&layouts[2]) > px(0.) && final_width(&layouts[2]) < px(0.2));
        assert_cohort_changes_only_across_empty(&fixture.source, layouts);
    }
}
