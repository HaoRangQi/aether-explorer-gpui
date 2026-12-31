//! 同帧工具栏底板，与原控件的布局、命中和焦点保持分离。
use crate::views::glass::integration::PaintOutcome;
use gpui_apple::backdrop_glass::{GlassLook, GlassPane};
use gpui_kit::{prelude::*, *};
use std::{cell::RefCell, rc::Rc};

type PaneOwner = Rc<RefCell<PaneState>>;

#[derive(Default)]
struct PaneState {
    pane: Option<(Size<DevicePixels>, GlassLook, bool, GlassPane)>,
    failed: bool,
}

/// 在绘制控件前决定是否使用完整的原材质，避免丢失选区、圆角或阴影。
pub fn available(id: &'static str, window: &mut Window, cx: &mut App) -> bool {
    let viewport = window.viewport_size();
    let scale = window.scale_factor();
    let pixels =
        (f32::from(viewport.width) * scale).ceil() * (f32::from(viewport.height) * scale).ceil();
    if pixels > 8_388_608. {
        return false;
    }
    let state = window.use_keyed_state(id, cx, |_, _| PaneOwner::default());
    let mut owned = state.read(cx).borrow_mut();
    if owned
        .pane
        .as_ref()
        .is_some_and(|(_, _, _, pane)| pane.failed())
    {
        owned.failed = true;
        owned.pane = None;
    }
    !owned.failed
}

/// 独立对照窗口使用的默认底板。
pub fn underlay(
    id: &'static str,
    refractive: bool,
    dark: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    underlay_with_fallback(
        id,
        refractive,
        dark,
        rgb(if dark { 0x243131 } else { 0xe5eee8 }).into(),
        window,
        cx,
    )
}

/// 只绘制底板；失败回到材质包原表面，前景和事件仍属于原控件。
pub fn underlay_with_fallback(
    id: &'static str,
    refractive: bool,
    dark: bool,
    fallback: Background,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = window.use_keyed_state(id, cx, |_, _| PaneOwner::default());
    let owner = state.read(cx).clone();
    let look = if refractive {
        GlassLook::Refractive
    } else {
        GlassLook::Frosted
    };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            if !draw(&owner, bounds, look, dark, None, window, cx) {
                window.paint_quad(
                    fill(bounds, fallback)
                        .corner_radii(bounds.size.width.min(bounds.size.height) / 2.),
                );
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

// 每个控件都需要截取一次当前场景；既限制次数，也限制输出设备像素。
#[derive(Clone, Default)]
pub(crate) struct ControlBudget(Rc<std::cell::Cell<(usize, i64)>>);

impl ControlBudget {
    pub fn control(&self, path: u128, window: &mut Window, cx: &mut App) -> Control {
        let state = window.use_keyed_state(format!("canvas-glass-{path}"), cx, |_, _| {
            PaneOwner::default()
        });
        Control {
            owner: state.read(cx).clone(),
            budget: self.clone(),
        }
    }
    fn admit(&self, pixels: i64) -> bool {
        let (count, used) = self.0.get();
        if count >= 4 || pixels <= 0 || pixels > 262_144 || used + pixels > 524_288 {
            return false;
        }
        self.0.set((count + 1, used + pixels));
        true
    }
}

pub(crate) struct Control {
    owner: PaneOwner,
    budget: ControlBudget,
}

impl Control {
    pub fn paint(
        &self,
        bounds: Bounds<Pixels>,
        radius: Pixels,
        base: Rgba,
        window: &mut Window,
        cx: &mut App,
    ) -> PaintOutcome {
        let visible = window.content_mask().bounds.intersect(&bounds).size;
        let size = device_size(bounds, window.scale_factor());
        if !crate::views::glass::integration::glass_window_visible(window)
            || visible.width <= px(0.)
            || visible.height <= px(0.)
        {
            self.owner.borrow_mut().pane = None;
            return PaintOutcome::Hidden;
        }
        let viewport = device_size(
            Bounds::new(Point::default(), window.viewport_size()),
            window.scale_factor(),
        );
        if i64::from(viewport.width.0) * i64::from(viewport.height.0) > 8_388_608
            || !self
                .budget
                .admit(i64::from(size.width.0) * i64::from(size.height.0))
        {
            self.owner.borrow_mut().pane = None;
            return PaintOutcome::Budget;
        }
        if draw(
            &self.owner,
            bounds,
            GlassLook::Refractive,
            gpui_kit_material::theme::is_dark(),
            Some((radius, base)),
            window,
            cx,
        ) {
            PaintOutcome::Painted
        } else {
            PaintOutcome::Failed
        }
    }
}

fn device_size(bounds: Bounds<Pixels>, scale: f32) -> Size<DevicePixels> {
    size(
        DevicePixels((f32::from(bounds.size.width) * scale).ceil() as i32),
        DevicePixels((f32::from(bounds.size.height) * scale).ceil() as i32),
    )
}

fn draw(
    owner: &PaneOwner,
    bounds: Bounds<Pixels>,
    look: GlassLook,
    dark: bool,
    component: Option<(Pixels, Rgba)>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let scale = window.scale_factor();
    let size = device_size(bounds, scale);
    let viewport = device_size(Bounds::new(Point::default(), window.viewport_size()), scale);
    let mut owned = owner.borrow_mut();
    if size.width.0 <= 0
        || size.height.0 <= 0
        || i64::from(viewport.width.0) * i64::from(viewport.height.0) > 8_388_608
        || i64::from(size.width.0) * i64::from(size.height.0) > 2_097_152
    {
        owned.pane = None;
        return false;
    }
    if owned.failed {
        return false;
    }
    if owned
        .pane
        .as_ref()
        .is_none_or(|(current, current_look, current_dark, _)| {
            *current != size || *current_look != look || *current_dark != dark
        })
    {
        match GlassPane::new(size, look, dark) {
            Ok(mut pane) => {
                let notification = pane.take_failure_notification().unwrap();
                let handle = window.window_handle();
                cx.spawn(async move |cx| {
                    if notification.await.is_ok() {
                        let _ = handle.update(cx, |_, window, _| window.refresh());
                    }
                })
                .detach();
                owned.pane = Some((size, look, dark, pane));
            }
            Err(error) => {
                eprintln!("Glass backdrop: {error:#}");
                owned.pane = None;
                owned.failed = true;
                window.on_next_frame(|window, _| window.refresh());
                return false;
            }
        }
    }
    let pane = &owned.pane.as_ref().unwrap().3;
    if pane.failed() {
        owned.pane = None;
        owned.failed = true;
        return false;
    }
    if let Some((radius, base)) = component {
        pane.set_component_style(
            f32::from(radius) * scale,
            scale,
            [base.r, base.g, base.b, base.a],
        );
    }
    let texture = pane.texture();
    let mut success = true;
    window.paint_layer(bounds, |window| {
        if let Err(error) = window.paint_dynamic_texture(bounds, texture) {
            eprintln!("Glass backdrop paint: {error:#}");
            owned.pane = None;
            owned.failed = true;
            success = false;
            window.on_next_frame(|window, _| window.refresh());
        }
    });
    success
}

#[cfg(test)]
#[::core::prelude::v1::test]
fn control_budget_caps_captures_and_area_per_frame() {
    let budget = ControlBudget::default();
    assert!(!budget.admit(262_145));
    assert!(budget.admit(262_144) && budget.admit(262_144));
    assert!(!budget.admit(1));
    let budget = ControlBudget::default();
    for _ in 0..4 {
        assert!(budget.admit(1));
    }
    assert!(!budget.admit(1));
}

#[cfg(test)]
mod tests {
    use gpui_apple::{
        backdrop_glass::{GlassLook, GlassPane},
        metal_renderer::MetalRenderer,
    };
    use gpui_kit::{
        AtlasTextureId, AtlasTextureKind, AtlasTile, Bounds, ContentMask, Corners, DevicePixels,
        LayerFrame, LayerKey, PolychromeSprite, Quad, ScaledPixels, Scene, TileId, point, rgb,
        rgba, size,
    };
    use std::sync::Arc;

    fn bounds(x: f32, y: f32, w: f32, h: f32) -> Bounds<ScaledPixels> {
        Bounds::new(
            point(ScaledPixels(x), ScaledPixels(y)),
            size(ScaledPixels(w), ScaledPixels(h)),
        )
    }

    fn fixture(pane: &GlassPane, foreground: bool) -> Scene {
        let mut scene = Scene::default();
        let mask = ContentMask {
            bounds: bounds(0., 0., 240., 120.),
        };
        scene.insert_primitive(Quad {
            bounds: mask.bounds,
            content_mask: mask,
            background: rgb(0x207060).into(),
            ..Default::default()
        });
        for x in (0..240).step_by(12) {
            scene.insert_primitive(Quad {
                bounds: bounds(x as f32, 0., 3., 120.),
                content_mask: mask,
                background: rgb(0xf0b050).into(),
                ..Default::default()
            });
        }
        scene.insert_primitive(PolychromeSprite {
            order: 0,
            pad: 0,
            tile: AtlasTile {
                texture_id: pane.texture().id().atlas_texture_id(),
                tile_id: TileId(0),
                padding: 0,
                bounds: Bounds::new(
                    point(DevicePixels(0), DevicePixels(0)),
                    size(DevicePixels(160), DevicePixels(48)),
                ),
            },
            grayscale: false.into(),
            opacity: 1.,
            bounds: bounds(40., 36., 160., 48.),
            content_mask: mask,
            corner_radii: Corners::default(),
        });
        if foreground {
            scene.insert_primitive(Quad {
                bounds: bounds(104., 48., 20., 20.),
                content_mask: mask,
                background: rgb(0xff00ff).into(),
                ..Default::default()
            });
        }
        scene.finish();
        scene
    }

    #[test]
    fn glass_pilot_execution_failure_releases_output_and_stops_retrying() -> anyhow::Result<()> {
        let mut pane = GlassPane::new(
            size(DevicePixels(160), DevicePixels(48)),
            GlassLook::Refractive,
            false,
        )?;
        let mut renderer = MetalRenderer::new_headless(Arc::new(Default::default()))?;
        let scene = fixture(&pane, true);
        let viewport = size(DevicePixels(240), DevicePixels(120));
        renderer.render_scene_to_image(&scene, viewport)?;
        assert!(!pane.pending() && !pane.failed());
        let mut notification = pane.take_failure_notification().unwrap();
        assert!(notification.try_recv()?.is_none());
        assert!(pane.take_failure_notification().is_none());
        pane.simulate_execution_failure();
        assert_eq!(notification.try_recv()?, Some(()));
        assert!(pane.failed());
        assert!(!pane.pending());
        let image = renderer.render_scene_to_image(&scene, viewport)?;
        assert_eq!(&image.get_pixel(112, 56).0[..3], &[255, 0, 255]);
        assert!(pane.failed(), "failed pane must not be retried");
        assert_eq!(gpui_apple::backdrop_glass::residency().1, 0);
        Ok(())
    }

    #[test]
    fn glass_pilot_samples_ancestor_background_inside_nested_rounded_clips() -> anyhow::Result<()> {
        let pane = GlassPane::new(
            size(DevicePixels(160), DevicePixels(48)),
            GlassLook::Refractive,
            false,
        )?;
        let mut root = fixture(&pane, false);
        let mut child = Scene::default();
        child.polychrome_sprites = std::mem::take(&mut root.polychrome_sprites);
        child.layers.frames.push(LayerFrame {
            key: LayerKey(u32::MAX),
            generation: 0,
            background: rgba(0x14141414),
            tile_size: 0,
            content: Default::default(),
            dirty_tiles: Vec::new(),
        });
        let clip = PolychromeSprite {
            tile: AtlasTile {
                texture_id: AtlasTextureId {
                    index: 0xf1000000,
                    kind: AtlasTextureKind::Polychrome,
                },
                ..child.polychrome_sprites[0].tile
            },
            bounds: bounds(0., 0., 240., 120.),
            content_mask: ContentMask {
                bounds: bounds(0., 0., 240., 120.),
            },
            ..child.polychrome_sprites[0]
        };
        root.layers.frames.push(LayerFrame {
            key: LayerKey(0x01000000),
            generation: 0,
            background: Default::default(),
            tile_size: 0,
            content: child.into(),
            dirty_tiles: Vec::new(),
        });
        root.polychrome_sprites.push(clip);
        let mut renderer = MetalRenderer::new_headless(Arc::new(Default::default()))?;
        let image =
            renderer.render_scene_to_image(&root, size(DevicePixels(240), DevicePixels(120)))?;
        assert!(
            !pane.pending(),
            "nested pane must receive an output texture"
        );
        for quad in &mut root.quads {
            quad.background = rgb(0x1020d0).into();
        }
        let blue =
            renderer.render_scene_to_image(&root, size(DevicePixels(240), DevicePixels(120)))?;
        let green = image.get_pixel(94, 60).0;
        let blue = blue.get_pixel(94, 60).0;
        assert!(
            green[1] > blue[1].saturating_add(20) && blue[2] > green[2].saturating_add(20),
            "nested lens must change with ancestor background: green={green:?}, blue={blue:?}"
        );
        assert_eq!(
            image.get_pixel(4, 60).0,
            [32, 112, 96, 255],
            "outside lens must be unchanged"
        );
        Ok(())
    }

    #[test]
    fn glass_pilot_backdrop_failure_does_not_abort_the_main_frame() -> anyhow::Result<()> {
        let pane = GlassPane::new(
            size(DevicePixels(160), DevicePixels(48)),
            GlassLook::Refractive,
            false,
        )?;
        let mut renderer = MetalRenderer::new_headless(Arc::new(Default::default()))?;
        let image = renderer.render_scene_to_image(
            &fixture(&pane, true),
            size(DevicePixels(3000), DevicePixels(3000)),
        )?;
        assert_eq!(
            &image.get_pixel(112, 56).0[..3],
            &[255, 0, 255],
            "a failed backdrop must not hide foreground controls"
        );
        Ok(())
    }

    #[test]
    fn glass_pilot_translucent_background_preserves_checker_cells() -> anyhow::Result<()> {
        let mut scene = Scene::default();
        let viewport = ContentMask {
            bounds: bounds(0., 0., 912., 660.),
        };
        scene.insert_primitive(Quad {
            bounds: viewport.bounds,
            content_mask: viewport,
            background: rgb(0x808080).into(),
            ..Default::default()
        });
        let mask = ContentMask {
            bounds: bounds(32., 198., 272., 264.),
        };
        for row in 0..9 {
            for x in 0..10 {
                let color = if (x + row) % 2 == 0 {
                    rgba(0xffffff80)
                } else {
                    rgba(0x00000080)
                };
                scene.insert_primitive(Quad {
                    bounds: bounds(
                        32. + x as f32 * 32. - 32.,
                        198. + row as f32 * 32.,
                        32.,
                        32.,
                    ),
                    content_mask: mask,
                    background: color.into(),
                    ..Default::default()
                });
            }
        }
        scene.finish();
        let mut renderer = MetalRenderer::new_headless(Arc::new(Default::default()))?;
        let image =
            renderer.render_scene_to_image(&scene, size(DevicePixels(912), DevicePixels(660)))?;
        assert!(
            image.get_pixel(80, 210).0[0] > 180,
            "light checker cell must remain light"
        );
        assert!(
            image.get_pixel(48, 210).0[0] < 80,
            "dark checker cell must remain dark"
        );
        assert_eq!(
            image.get_pixel(16, 210).0[0],
            128,
            "checker must respect its mask"
        );
        Ok(())
    }

    #[test]
    fn glass_pilot_crops_at_window_edges_and_releases_capture() -> anyhow::Result<()> {
        let pane = GlassPane::new(
            size(DevicePixels(160), DevicePixels(48)),
            GlassLook::Refractive,
            false,
        )?;
        pane.set_component_style(12., 1., [0.; 4]);
        let mut renderer = MetalRenderer::new_headless(Arc::new(Default::default()))?;
        let pixels = size(DevicePixels(240), DevicePixels(120));
        let mut scene = fixture(&pane, false);
        // 两次相差四个条纹周期。右下贴边时底板原点被限制，中心采样仍应一致。
        scene.polychrome_sprites[0].bounds = bounds(32., 24., 160., 48.);
        let center = renderer.render_scene_to_image(&scene, pixels)?;
        assert_eq!(renderer.glass_capture_size(), Some((183, 71)));
        scene.polychrome_sprites[0].bounds = bounds(80., 72., 160., 48.);
        let edge = renderer.render_scene_to_image(&scene, pixels)?;
        for x in 16..144 {
            for y in 12..36 {
                let a = center.get_pixel(x + 32, y + 24).0;
                let b = edge.get_pixel(x + 80, y + 72).0;
                assert!(
                    a.into_iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1),
                    "{x},{y}: {a:?} != {b:?}"
                );
            }
        }
        scene.polychrome_sprites.clear();
        renderer.render_scene_to_image(&scene, pixels)?;
        assert_eq!(renderer.glass_capture_size(), None);
        Ok(())
    }

    #[test]
    fn glass_pilot_samples_background_and_keeps_foreground_out_of_lens() -> anyhow::Result<()> {
        let pane = GlassPane::new(
            size(DevicePixels(160), DevicePixels(48)),
            GlassLook::Refractive,
            false,
        )?;
        let pool = Arc::new(Default::default());
        let mut renderer = MetalRenderer::new_headless(pool)?;
        let pixels = size(DevicePixels(240), DevicePixels(120));
        let image = renderer.render_scene_to_image(&fixture(&pane, true), pixels)?;
        assert_eq!(
            &image.get_pixel(112, 56).0[..3],
            &[255, 0, 255],
            "foreground must stay sharp"
        );
        let inside = image.get_pixel(95, 39).0;
        assert_ne!(
            &inside[..3],
            &[32, 112, 96],
            "the lens must bend/light the background, not disappear"
        );
        let before = renderer.render_scene_to_image(&fixture(&pane, false), pixels)?;
        let mut plain = fixture(&pane, false);
        plain.polychrome_sprites.clear();
        let plain = renderer.render_scene_to_image(&plain, pixels)?;
        for y in 0..120 {
            for x in 0..240 {
                if !(40..200).contains(&x) || !(36..84).contains(&y) {
                    assert_eq!(
                        before.get_pixel(x, y),
                        plain.get_pixel(x, y),
                        "glass changed background outside pane at {x},{y}"
                    );
                }
            }
        }
        let after = renderer.render_scene_to_image(&fixture(&pane, true), pixels)?;
        for y in 38..46 {
            for x in 72..166 {
                assert_eq!(
                    before.get_pixel(x, y),
                    after.get_pixel(x, y),
                    "foreground leaked into backdrop at {x},{y}"
                );
            }
        }
        let repeated = renderer.render_scene_to_image(&fixture(&pane, true), pixels)?;
        assert_eq!(
            after, repeated,
            "the next frame must not feed glass back into itself"
        );
        assert_eq!(
            before.get_pixel(40, 36),
            before.get_pixel(39, 36),
            "rounded corner must preserve backdrop"
        );
        let mut shifted = fixture(&pane, false);
        for stripe in shifted.quads.iter_mut().skip(1) {
            stripe.bounds.origin.x.0 += 6.;
        }
        let shifted = renderer.render_scene_to_image(&shifted, pixels)?;
        assert_ne!(
            before.get_pixel(94, 60),
            shifted.get_pixel(94, 60),
            "moving background must update in the same frame"
        );
        let (count, bytes) = gpui_apple::backdrop_glass::residency();
        assert_eq!(bytes, 160 * 48 * 4);
        drop(pane);
        assert_eq!(
            gpui_apple::backdrop_glass::residency(),
            (count - 1, 0),
            "closing pane must release output texture"
        );
        Ok(())
    }
}
