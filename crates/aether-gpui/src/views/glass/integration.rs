//! 真实布局、根装饰层与窗口异步任务之间的 UI 适配。
use super::{
    GlassSource,
    backdrop::{BackdropSpec, WallpaperSource},
    optics::{LensBounds, Vec2},
    pipeline::{Completion, Failure, MAX_RASTER_SCALE, Request, RequestKey, SlotRequest, Work},
    surface::{PaintFeedback, PaintFrame, PaintSnapshot, PaintStatus, TextureGroup},
};
use crate::{
    app::Explorer,
    theme::glass::{self as material, Palette, Surface},
};
use aether_core::material_plugins::SurfaceGrade;
use aether_plugin_runtime::surface::SurfaceSession;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::sync::Arc;
use std::{cell::RefCell, rc::Rc};

mod behavior;
mod component;
mod foreground;
use component::ComponentLens;
pub(crate) use component::PaintOutcome;
pub(in crate::views) use component::{ComponentPaint, MaterialFeedback};
// 隐藏窗口只在显式离屏场景提交材质，正常运行仍严格遵守遮挡状态。
pub(crate) fn glass_window_visible(window: &Window) -> bool {
    #[cfg(feature = "visual-test")]
    if crate::ui_test::offscreen_materials() {
        return true;
    }
    window.is_visible()
}

type SharedPaint = Rc<RefCell<Option<PaintFrame<TextureGroup>>>>;
#[cfg(test)]
mod topology_tests;

#[derive(Clone, Copy)]
pub(crate) enum TabForeground {
    Icon = 0,
    Title = 1,
    Close = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Sidebar = 0,
    Toolbar = 1,
    ActiveTab = 2,
}
impl Slot {
    fn surface(self) -> Surface {
        match self {
            Self::Sidebar => Surface::Sidebar,
            Self::Toolbar => Surface::Toolbar,
            Self::ActiveTab => Surface::ActiveTab,
        }
    }
    fn radius(self) -> f64 {
        match self {
            Self::Sidebar => 28.0,
            Self::Toolbar => 0.0,
            Self::ActiveTab => 12.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Placement {
    id: u64,
    bounds: Bounds<Pixels>,
    mask: Bounds<Pixels>,
}
impl Placement {
    fn new(id: u64, bounds: Bounds<Pixels>, mask: Bounds<Pixels>) -> Self {
        Self {
            id,
            bounds,
            mask: mask.intersect(&bounds),
        }
    }
    fn quantized(self, scale: f32) -> Self {
        Self {
            id: self.id,
            bounds: quantized(self.bounds, scale),
            mask: quantized(self.mask, scale),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
struct Layout {
    viewport: Bounds<Pixels>,
    scale: f32,
    slots: [Option<Placement>; super::HOST_SLOTS],
    components: Vec<ComponentLens>,
    tab_foregrounds: [Option<Placement>; 3],
    panel: Option<Bounds<Pixels>>,
}
#[derive(Clone, Debug, PartialEq)]
struct GeometryKey {
    quantized: Layout,
    visible_slots: [bool; 3],
    visible_tab_foregrounds: [bool; 3],
}
impl Layout {
    fn geometry_key(&self) -> GeometryKey {
        let scale = self.scale.min(MAX_RASTER_SCALE as f32);
        let has_area =
            |bounds: Bounds<Pixels>| bounds.size.width > px(0.) && bounds.size.height > px(0.);
        GeometryKey {
            // 数值去抖不能合并空域与窄可见域，否则旧 Request 会遗漏新出现的前景。
            visible_slots: self
                .slots
                .map(|slot| slot.is_some_and(|p| has_area(p.mask))),
            visible_tab_foregrounds: self.tab_foregrounds.map(|foreground| {
                foreground
                    .zip(self.slots[Slot::ActiveTab as usize])
                    .is_some_and(|(foreground, slot)| {
                        has_area(foreground.mask.intersect(&slot.mask))
                    })
            }),
            quantized: Layout {
                viewport: quantized(self.viewport, scale),
                scale: self.scale,
                slots: self
                    .slots
                    .map(|slot| slot.map(|slot| slot.quantized(scale))),
                components: self
                    .components
                    .iter()
                    .map(|c| ComponentLens {
                        bounds: quantized(c.bounds, scale),
                        mask: quantized(c.mask, scale),
                        ..*c
                    })
                    .collect(),
                tab_foregrounds: self
                    .tab_foregrounds
                    .map(|slot| slot.map(|slot| slot.quantized(scale))),
                panel: self.panel.map(|panel| quantized(panel, scale)),
            },
        }
    }
    fn paint_placement(&self, slot: usize, previous: &Layout) -> Option<Placement> {
        if slot == Slot::Toolbar as usize && self.panel != previous.panel {
            // wrapper 仍用上一帧布局；本帧保留 Pending，等完整 Material 清底后刷新。
            return None;
        }
        self.slots[slot]
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Inputs {
    style: Option<(SurfaceGrade, u8)>,
    wallpaper_mode: bool,
    permitted: bool,
    source: Option<WallpaperSource>,
    wallpaper_revision: u64,
    wallpaper_opacity: f64,
    palette: Palette,
    gradient: bool,
    range: u32,
    opacities: [u32; 3],
    auto_contrast: bool,
}
impl Inputs {
    fn root_fill(&self) -> Background {
        let base = self.palette.tokens.workspace.alpha(1.0);
        if self.gradient {
            linear_gradient(
                135.0,
                linear_color_stop(self.palette.gradient.opacity(1.0), 0.0),
                linear_color_stop(base, 1.0),
            )
        } else {
            base.into()
        }
    }
    fn request(&self, layout: &Layout, revision: u64, geometry: u64) -> Option<Request> {
        if !self.wallpaper_mode
            || !self.permitted
            || layout.viewport.size.width <= px(0.)
            || layout.viewport.size.height <= px(0.)
        {
            return None;
        }
        let source = self.source.clone()?;
        let (style, dispersion) = self.style?;
        let mut slots = vec![None; super::HOST_SLOTS];
        for (i, placement) in layout.slots.iter().enumerate() {
            let Some(placement) = placement else { continue };
            if placement.mask.size.width <= px(0.) || placement.mask.size.height <= px(0.) {
                continue;
            }
            let slot = [Slot::Sidebar, Slot::Toolbar, Slot::ActiveTab][i];
            let mut foregrounds = self
                .palette
                .foregrounds(slot.surface())
                .auto_contrast(self.auto_contrast);
            if slot == Slot::ActiveTab {
                let mut regions = [LensBounds {
                    origin: Vec2 { x: 0.0, y: 0.0 },
                    size: Vec2 { x: 0.0, y: 0.0 },
                }; 3];
                for (index, region) in regions.iter_mut().enumerate() {
                    let foreground = layout.tab_foregrounds[index]?;
                    if foreground.id != placement.id {
                        return None;
                    }
                    *region =
                        lens_bounds(foreground.mask.intersect(&placement.mask), layout.viewport);
                }
                foregrounds = foregrounds.within(&regions).ok()?;
            }
            let panel_glass = slot == Slot::Toolbar && self.palette.tokens.panel.a < 1.0;
            let mut grade = self.palette.grade(slot.surface(), self.opacities[i], style);
            if panel_glass {
                grade.alpha = self.palette.tokens.panel.a as f64;
            }
            slots[i] = Some(SlotRequest {
                bounds: lens_bounds(placement.bounds, layout.viewport),
                radius: if panel_glass { 28.0 } else { slot.radius() },
                range: self.range as f64 / 100.0,
                dispersion: f64::from(dispersion) / 100.,
                grade,
                foregrounds,
            });
        }
        for lens in &layout.components {
            let mut grade = self
                .palette
                .grade(Surface::Sidebar, self.opacities[1], style);
            let mut palette = self.palette;
            if let Some([ink, muted]) = lens.foreground {
                palette.tokens.text = ink;
                palette.tokens.secondary = muted;
            }
            grade.tint = material::rgb(lens.base);
            grade.alpha = f64::from(lens.base.a) * f64::from(self.opacities[1]) / 100.;
            slots.push(Some(SlotRequest {
                bounds: lens_bounds(lens.bounds, layout.viewport),
                radius: f64::from(lens.radius),
                range: f64::from(self.range) / 100.,
                dispersion: f64::from(dispersion) / 100.,
                grade,
                foregrounds: palette
                    .foregrounds(Surface::Toolbar)
                    .auto_contrast(self.auto_contrast),
            }));
        }
        Some(Request {
            key: RequestKey {
                wallpaper: source.revision(),
                theme: revision,
                geometry,
                settings: revision,
                source: GlassSource::Wallpaper,
            },
            source,
            backdrop: BackdropSpec {
                width: f32::from(layout.viewport.size.width) as f64,
                height: f32::from(layout.viewport.size.height) as f64,
                scale: (layout.scale as f64).min(MAX_RASTER_SCALE),
                base: material::rgb(self.palette.tokens.workspace),
                wallpaper_opacity: self.wallpaper_opacity,
                gradient_start: self.gradient.then(|| material::rgb(self.palette.gradient)),
            },
            backing_scale: layout.scale as f64,
            slots,
        })
    }
}

#[derive(Default)]
pub(crate) struct GlassUi {
    provider: Option<String>,
    startup: Option<behavior::Pending>,
    behavior: behavior::BehaviorUi,
    session: Option<Arc<SurfaceSession>>,
    pub(crate) service_failed: bool,
    frame: Rc<RefCell<Layout>>,
    paint: SharedPaint,
    #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
    controls: crate::glass_pilot::ControlBudget,
    layout: Layout,
    geometry: Option<GeometryKey>,
    inputs: Option<Inputs>,
    revision: u64,
    geometry_revision: u64,
    submitted: Option<Request>,
}
#[cfg(all(feature = "visual-test", target_os = "macos"))]
type PlacementProbe = (u64, Bounds<Pixels>, Bounds<Pixels>);
impl GlassUi {
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn snapshot_is_current(&self, snapshot: &PaintSnapshot<TextureGroup>) -> bool {
        self.geometry.as_ref() == Some(&self.frame.borrow().geometry_key())
            && self.submitted.as_ref().is_some_and(|request| {
                request.key.theme == self.revision
                    && request.key.geometry == self.geometry_revision
                    && snapshot
                        .request()
                        .is_some_and(|visible| visible.matches(request))
            })
    }
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn placement(&self, slot: Slot) -> Option<(u64, Bounds<Pixels>, Bounds<Pixels>)> {
        self.layout.slots[slot as usize].map(|slot| (slot.id, slot.bounds, slot.mask))
    }
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn component_lenses(&self) -> Vec<(u128, Bounds<Pixels>, Bounds<Pixels>, u8)> {
        self.layout
            .components
            .iter()
            .map(|c| (c.path, c.bounds, c.mask, c.radius))
            .collect()
    }
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn tab_foregrounds(&self) -> [Option<PlacementProbe>; 3] {
        self.layout
            .tab_foregrounds
            .map(|foreground| foreground.map(|p| (p.id, p.bounds, p.mask)))
    }
    fn update_layout(&mut self, layout: Layout) -> bool {
        let geometry = layout.geometry_key();
        if self.geometry.as_ref() != Some(&geometry) {
            self.geometry_revision += 1;
            self.geometry = Some(geometry);
        }
        let changed = self.layout != layout;
        self.layout = layout;
        changed
    }
    fn take_request(&mut self) -> Option<Request> {
        if self.submitted.as_ref().is_some_and(|request| {
            request.key.theme == self.revision && request.key.geometry == self.geometry_revision
        }) {
            return None;
        }
        let request =
            self.inputs
                .as_ref()?
                .request(&self.layout, self.revision, self.geometry_revision)?;
        self.submitted = Some(request.clone());
        Some(request)
    }
}

impl Explorer {
    pub(crate) fn refresh_glass_material(&mut self) {
        // 只在同步设置时解析清单，窗口绘制和控件共用该快照。
        let code = &self.plugin_workbench.registry;
        self.assets.materials =
            aether_core::material_plugins::MaterialRegistry::from_settings(&self.settings)
                .effective(&self.settings, code);
        self.assets.native_revision = None;
        let provider = self
            .assets
            .materials
            .surface_field()
            .and_then(|field| field.provider(code))
            .filter(|_| self.wallpaper_glass_mode())
            .map(str::to_owned);
        self.refresh_behavior();
        if provider.is_none() || provider != self.assets.glass_ui.provider {
            self.assets.glass.deactivate();
            let ui = &mut self.assets.glass_ui;
            ui.startup = None;
            ui.session = None;
            ui.service_failed = false;
            ui.provider = provider;
            ui.revision += 1;
            ui.submitted = None;
            ui.inputs = None;
        }
    }

    pub(crate) fn wallpaper_glass_mode(&self) -> bool {
        self.glass_decision().requested == super::GlassBackend::WallpaperLens
    }

    fn warm_surface(&mut self, cx: &mut Context<Self>) {
        let ui = &mut self.assets.glass_ui;
        if ui.startup.is_some() || ui.session.is_some() || ui.service_failed {
            return;
        }
        let Some(hash) = ui.provider.clone() else {
            return;
        };
        let token = aether_core::CancelToken::new();
        ui.startup = Some(behavior::Pending(token.clone()));
        let service = self.services.plugins.clone();
        let cancelled = token.clone();
        let task = self
            .services
            .runtime
            .spawn_blocking(move || service.open_surface(&hash, || cancelled.is_cancelled()));
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if token.is_cancelled() {
                    return;
                }
                let ui = &mut this.assets.glass_ui;
                ui.startup = None;
                match result {
                    Ok(Ok(session)) => ui.session = Some(session),
                    _ => ui.service_failed = true,
                }
                ui.revision += 1;
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn prepare_glass(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut palette = Palette::current(self.dark);
        palette.tokens.panel = self.panel_background();
        let permitted = !self.assets.glass_policy.reduce_transparency
            && !self.assets.glass_policy.increase_contrast;
        if permitted
            && glass_window_visible(window)
            && self.assets.wallpaper_source().is_some()
            && self.wallpaper_glass_mode()
        {
            self.warm_surface(cx);
        }
        let mut range = self.settings.liquid_glass_range();
        let style = if permitted && self.wallpaper_glass_mode() {
            self.resolved_surface_style(&mut range, cx)
        } else {
            None
        };
        let inputs = Inputs {
            style,
            wallpaper_mode: self.wallpaper_glass_mode() && self.assets.glass_ui.session.is_some(),
            permitted: !matches!(
                self.glass_decision().reason,
                Some(super::GlassReason::ReduceTransparency | super::GlassReason::IncreaseContrast)
            ),
            source: self.assets.wallpaper_source().cloned(),
            wallpaper_revision: self.assets.wallpaper_revision(),
            wallpaper_opacity: crate::theme::transparency::wallpaper_opacity(&self.settings),
            palette,
            gradient: self.settings.bool("enableGradient"),
            range,
            opacities: ["colorAppBg", "colorPanelBg", "colorSelectedBg"].map(|key| {
                crate::theme::transparency::wallpaper_surface_opacity(
                    &self.settings,
                    self.surface_key(key),
                )
            }),
            auto_contrast: self.settings.bool("liquidGlassAutoContrast"),
        };
        let ui = &mut self.assets.glass_ui;
        if ui.inputs.as_ref() != Some(&inputs) {
            ui.revision += 1;
            ui.inputs = Some(inputs.clone());
        }
        ui.paint = Default::default();
        #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
        {
            ui.controls = Default::default();
        }
        ui.frame = Rc::new(RefCell::new(Layout {
            scale: window.scale_factor(),
            ..Layout::default()
        }));
        self.assets.glass.set_visible(glass_window_visible(window));
        if (!inputs.wallpaper_mode || !inputs.permitted || inputs.source.is_none())
            && ui.submitted.is_some()
        {
            self.assets.glass.deactivate();
            ui.submitted = None;
            window.refresh();
            cx.notify();
        }
    }
    pub(crate) fn glass_probe(&self, slot: Slot, id: u64) -> impl IntoElement {
        let frame = self.assets.glass_ui.frame.clone();
        let panel_glass = slot == Slot::Toolbar && self.panel_background().a < 1.0;
        canvas(
            move |bounds, window, _| {
                let mut frame = frame.borrow_mut();
                let bounds = if panel_glass {
                    frame.panel.unwrap_or(bounds)
                } else {
                    bounds
                };
                frame.slots[slot as usize] =
                    Some(Placement::new(id, bounds, window.content_mask().bounds));
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
    }
    pub(crate) fn glass_tab_foreground(
        &self,
        enabled: bool,
        id: u64,
        kind: TabForeground,
        element: impl IntoElement,
    ) -> AnyElement {
        let element = element.into_any_element();
        if enabled {
            foreground::probe(self.assets.glass_ui.frame.clone(), id, kind, element)
        } else {
            element
        }
    }
    pub(crate) fn glass_panel_probe(&self) -> impl IntoElement {
        let frame = self.assets.glass_ui.frame.clone();
        canvas(
            move |bounds, _, _| {
                frame.borrow_mut().panel = Some(bounds);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
    }
    pub(crate) fn glass_decoration(&self, cx: &Context<Self>) -> AnyElement {
        let ui = &self.assets.glass_ui;
        let inputs = ui.inputs.as_ref().expect("glass frame prepared").clone();
        let actual = ui.frame.clone();
        let previous = ui.layout.clone();
        let revision = ui.revision;
        let geometry = ui.geometry.clone();
        let submitted = ui.submitted.clone();
        let snapshot = self.assets.glass.snapshot();
        decoration(
            inputs,
            actual,
            previous,
            (revision, geometry, submitted),
            ui.paint.clone(),
            snapshot,
            cx.entity().downgrade(),
        )
    }
    fn finish_glass_frame(
        &mut self,
        layout: Layout,
        revision: u64,
        feedback: PaintFeedback,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if revision != self.assets.glass_ui.revision {
            return;
        }
        let before = self.assets.glass.phase();
        let ui = &mut self.assets.glass_ui;
        let layout_changed = ui.update_layout(layout);
        let requested = ui
            .take_request()
            .is_some_and(|request| self.assets.glass.request(request, false));
        let work = self
            .assets
            .glass
            .paint_feedback(feedback)
            .or_else(|| self.assets.glass.dispatch());
        let has_work = work.is_some();
        if let Some(work) = work {
            self.spawn_glass_work(work, window, cx);
        }
        if requested
            || layout_changed
            || before != self.assets.glass.phase()
            || has_work
            || self.assets.glass.needs_cleanup_frame()
        {
            window.refresh();
            cx.notify();
            if self.assets.glass.needs_cleanup_frame() {
                window.on_next_frame(|window, _| window.refresh());
            }
        }
    }
    fn spawn_glass_work(&self, mut work: Work, window: &Window, cx: &mut Context<Self>) {
        work.surface = self.assets.glass_ui.session.clone();
        let generation = work.generation;
        #[cfg(feature = "visual-test")]
        let started = std::time::Instant::now();
        let task = self.services.runtime.spawn_blocking(move || {
            #[cfg(feature = "visual-test")]
            let running = std::time::Instant::now();
            let completion = work.run();
            #[cfg(feature = "visual-test")]
            eprintln!(
                "AETHER_GLASS_WORK_CPU generation={generation} queue_ms={} run_ms={}",
                running.duration_since(started).as_millis(),
                running.elapsed().as_millis()
            );
            completion
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let completion = task
                .await
                .unwrap_or_else(|_| Completion::failed(generation, Failure::ImageFailed));
            #[cfg(feature = "visual-test")]
            match &completion.result {
                Ok(output) => eprintln!(
                    "AETHER_GLASS_WORK generation={generation} frames={:?} elapsed_ms={}",
                    output
                        .frames
                        .iter()
                        .map(|frame| (frame.width, frame.height))
                        .collect::<Vec<_>>(),
                    started.elapsed().as_millis()
                ),
                Err(failure) => eprintln!(
                    "AETHER_GLASS_WORK generation={generation} failure={failure:?} elapsed_ms={}",
                    started.elapsed().as_millis()
                ),
            }
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |this, cx| {
                    if !this.wallpaper_glass_mode() {
                        this.refresh_glass_material();
                    }
                    let ui = &mut this.assets.glass_ui;
                    if ui.session.as_ref().is_some_and(|s| s.unavailable()) {
                        ui.session = None;
                        ui.service_failed = true;
                        ui.submitted = None;
                        this.assets.glass.deactivate();
                    }
                    let next = this.assets.glass.complete(completion, window);
                    if let Some(next) = next {
                        this.spawn_glass_work(next, window, cx);
                    }
                    window.refresh();
                    cx.notify();
                });
            });
        })
        .detach();
    }
    pub(crate) fn glass_visibility_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.assets.glass.set_visible(glass_window_visible(window));
        window.refresh();
        cx.notify();
    }
}

fn material_background(window: &mut Window, layout: &Layout, inputs: &Inputs) {
    window.paint_quad(fill(layout.viewport, inputs.root_fill()));
    if let Some(panel) = layout.panel {
        window
            .paint_quad(fill(panel, inputs.palette.tokens.panel.alpha(1.0)).corner_radii(px(28.)));
    }
    if let Some(tab) = layout.slots[Slot::ActiveTab as usize] {
        window.with_content_mask(Some(ContentMask { bounds: tab.mask }), |window| {
            window.paint_quad(
                fill(tab.bounds, inputs.palette.tokens.selected_bg.alpha(1.0))
                    .corner_radii(px(12.)),
            );
        });
    }
}

fn reading_background(window: &mut Window, layout: &Layout, inputs: &Inputs) {
    // 半透明面板由现有中部玻璃槽一次绘制；不能再叠加同一底色。
    if inputs.palette.tokens.panel.a < 1.0 {
        return;
    }
    let (Some(panel), Some(toolbar)) = (layout.panel, layout.slots[Slot::Toolbar as usize]) else {
        return;
    };
    let top = toolbar.bounds.bottom().clamp(panel.top(), panel.bottom());
    let reading = Bounds::new(
        point(panel.left(), top),
        size(panel.size.width, panel.bottom() - top),
    );
    window.with_content_mask(Some(ContentMask { bounds: reading }), |window| {
        window.paint_quad(fill(panel, inputs.palette.tokens.panel).corner_radii(px(28.)));
    });
}

fn decoration(
    inputs: Inputs,
    actual: Rc<RefCell<Layout>>,
    previous: Layout,
    identity: (u64, Option<GeometryKey>, Option<Request>),
    frame: SharedPaint,
    snapshot: PaintSnapshot<TextureGroup>,
    weak: WeakEntity<Explorer>,
) -> AnyElement {
    let (revision, geometry, submitted) = identity;
    let mut layer = div().absolute().inset_0();
    let root_frame = frame.clone();
    let root_actual = actual.clone();
    let root_snapshot = snapshot.clone();
    let root_inputs = inputs.clone();
    let root_prepaint = actual.clone();
    layer = layer.child(
        canvas(
            move |bounds, window, _| {
                let mut layout = root_prepaint.borrow_mut();
                layout.viewport = bounds;
                layout.scale = window.scale_factor();
            },
            move |bounds, _, window, _| {
                let layout = root_actual.borrow();
                let valid = geometry.as_ref() == Some(&layout.geometry_key())
                    && submitted
                        .as_ref()
                        .is_some_and(|request| request.key.theme == revision)
                    && submitted
                        .as_ref()
                        .zip(root_snapshot.request())
                        .is_some_and(|(a, b)| a.matches(b));
                let paint = root_snapshot.begin(valid);
                if root_inputs.wallpaper_mode {
                    window.paint_quad(fill(bounds, root_inputs.root_fill()));
                    if paint.status() != PaintStatus::Failed {
                        let success = paint.texture(0).is_some_and(|texture| {
                            window.paint_dynamic_texture(bounds, texture).is_ok()
                        });
                        paint.record(success);
                    }
                    reading_background(window, &layout, &root_inputs);
                }
                *root_frame.borrow_mut() = Some(paint);
            },
        )
        .absolute()
        .inset_0(),
    );
    for (index, placement) in previous.slots.iter().copied().enumerate() {
        let Some(placement) = placement else { continue };
        let Some(texture_index) = snapshot.frame_index(index) else {
            continue;
        };
        let paint_frame = frame.clone();
        let slot_actual = actual.clone();
        let slot_previous = previous.clone();
        let parent = if index == Slot::Toolbar as usize {
            previous.panel.unwrap_or(previous.viewport)
        } else {
            previous.viewport
        };
        let slot = canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let frame = paint_frame.borrow();
                let Some(frame) = frame.as_ref() else { return };
                if frame.status() == PaintStatus::Failed {
                    return;
                }
                let Some(placement) = slot_actual.borrow().paint_placement(index, &slot_previous)
                else {
                    return;
                };
                let success = frame.texture(texture_index).is_some_and(|texture| {
                    window
                        .with_content_mask(
                            Some(ContentMask {
                                bounds: placement.mask,
                            }),
                            |window| window.paint_dynamic_texture(placement.bounds, texture),
                        )
                        .is_ok()
                });
                frame.record(success);
            },
        )
        .absolute()
        .left(placement.bounds.origin.x - parent.origin.x)
        .top(placement.bounds.origin.y - parent.origin.y)
        .w(placement.bounds.size.width)
        .h(placement.bounds.size.height);
        layer = layer.child(
            div()
                .absolute()
                .left(parent.origin.x - previous.viewport.origin.x)
                .top(parent.origin.y - previous.viewport.origin.y)
                .w(parent.size.width)
                .h(parent.size.height)
                .when(index == Slot::Toolbar as usize, |parent| {
                    parent.overflow_hidden().rounded(px(28.))
                })
                .child(slot),
        );
    }
    layer
        .child(
            canvas(
                |_, _, _| (),
                move |_, _, window, cx| {
                    let Some(paint) = frame.borrow().clone() else {
                        return;
                    };
                    let layout = actual.borrow().clone();
                    // 组件要在其所在的原生层级绘制。根装饰结束时它们尚未上屏。
                    if inputs.wallpaper_mode
                        && (paint.status() == PaintStatus::Failed
                            || layout.components.is_empty() && paint.status() != PaintStatus::Ready)
                    {
                        material_background(window, &layout, &inputs);
                    }
                    let weak = weak.clone();
                    window.defer(cx, move |window, cx| {
                        let _ = weak.update(cx, |this, cx| {
                            this.finish_glass_frame(layout, revision, paint.feedback(), window, cx)
                        });
                    });
                },
            )
            .absolute()
            .inset_0(),
        )
        .into_any_element()
}

fn quantized(bounds: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let q = |value: Pixels| px((f32::from(value) * scale).round() / scale);
    Bounds::new(
        point(q(bounds.origin.x), q(bounds.origin.y)),
        size(q(bounds.size.width), q(bounds.size.height)),
    )
}

fn lens_bounds(bounds: Bounds<Pixels>, viewport: Bounds<Pixels>) -> LensBounds {
    LensBounds {
        origin: Vec2 {
            x: f32::from(bounds.origin.x - viewport.origin.x) as f64,
            y: f32::from(bounds.origin.y - viewport.origin.y) as f64,
        },
        size: Vec2 {
            x: f32::from(bounds.size.width) as f64,
            y: f32::from(bounds.size.height) as f64,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn glass_placement_preserves_fractional_bounds_and_the_exact_partial_scroll_mask() {
        let bounds = Bounds::new(point(px(12.3), px(7.4)), size(px(120.3), px(34.2)));
        let scroll = Bounds::new(point(px(40.2), px(0.)), size(px(70.1), px(48.)));
        let placement = Placement::new(42, bounds, scroll);
        assert_eq!(
            placement.bounds, bounds,
            "texture mapping uses the original logical rect"
        );
        assert_eq!(
            placement.mask,
            bounds.intersect(&scroll),
            "scroll clipping must never expand"
        );
    }

    #[::core::prelude::v1::test]
    fn glass_geometry_key_debounces_without_replacing_raw_geometry_or_resubmitting() {
        let fixture = super::super::pipeline::tests::Fixture::new();
        let tokens = crate::theme::preview_tokens(0x78d7c1, false, &Default::default());
        let mut ui = GlassUi {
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
                source: Some(fixture.source.clone()),
                wallpaper_revision: fixture.source.revision(),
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
        };
        let bounds = Bounds::new(point(px(12.3), px(7.3)), size(px(120.3), px(34.3)));
        let mask = Bounds::new(point(px(40.2), px(0.)), size(px(70.1), px(48.)));
        let mut layout = Layout {
            viewport: Bounds::new(point(px(0.), px(0.)), size(px(600.3), px(400.3))),
            scale: 2.0,
            slots: [
                None,
                Some(Placement::new(0, bounds, mask)),
                Some(Placement::new(42, bounds, mask)),
            ],
            components: Vec::new(),
            tab_foregrounds: [Some(Placement::new(42, bounds, mask)); 3],
            panel: Some(Bounds::new(
                point(px(240.3), px(48.3)),
                size(px(348.3), px(340.3)),
            )),
        };
        let mut incomplete = layout.clone();
        incomplete.tab_foregrounds[1] = None;
        assert!(
            ui.inputs
                .as_ref()
                .unwrap()
                .request(&incomplete, 1, 1)
                .is_none(),
            "missing foreground registration must block admission"
        );
        incomplete.tab_foregrounds[1] = Some(Placement::new(41, bounds, mask));
        assert!(
            ui.inputs
                .as_ref()
                .unwrap()
                .request(&incomplete, 1, 1)
                .is_none(),
            "foregrounds must belong to the same stable tab"
        );
        assert!(ui.update_layout(layout.clone()));
        let first = ui.take_request().unwrap();
        let slot = first.slots[Slot::ActiveTab as usize].unwrap();
        assert_eq!(slot.bounds.origin.x, f32::from(bounds.origin.x) as f64);
        assert_eq!(slot.bounds.size.x, f32::from(bounds.size.width) as f64);
        assert_eq!(
            first.backdrop.width,
            f32::from(layout.viewport.size.width) as f64
        );
        let first_key = ui.geometry.clone();
        let previous = layout.clone();
        layout.slots[2].as_mut().unwrap().bounds.origin.x += px(0.05);
        layout.slots[2].as_mut().unwrap().mask.origin.x += px(0.05);
        layout.panel.as_mut().unwrap().origin.x += px(0.05);
        assert!(layout.paint_placement(1, &previous).is_none());
        assert!(layout.paint_placement(2, &previous).is_some());
        assert!(ui.update_layout(layout.clone()));
        assert_eq!(ui.geometry, first_key);
        assert_eq!(
            ui.layout, layout,
            "paint keeps the actual fractional clip and parent"
        );
        assert!(
            ui.take_request().is_none(),
            "subpixel jitter must not start another job"
        );
        assert!(ui.submitted.as_ref().unwrap().matches(&first));
        layout.slots[2].as_mut().unwrap().mask.size.width -= px(1.);
        ui.update_layout(layout.clone());
        assert!(ui.take_request().unwrap().key.geometry > first.key.geometry);
        layout.slots[2].as_mut().unwrap().id = 43;
        for foreground in layout.tab_foregrounds.iter_mut().flatten() {
            foreground.id = 43;
        }
        ui.update_layout(layout.clone());
        assert!(
            ui.take_request().is_some(),
            "stable tab identity belongs to the key"
        );
        layout.slots[2] = None;
        ui.update_layout(layout);
        assert!(ui.take_request().unwrap().slots[2].is_none());
    }

    #[::core::prelude::v1::test]
    fn glass_geometry_quantizes_origin_and_size_to_the_raster_grid() {
        let a = Bounds::new(point(px(12.01), px(48.02)), size(px(215.99), px(739.98)));
        let b = Bounds::new(point(px(12.02), px(48.01)), size(px(216.01), px(740.02)));
        assert_eq!(quantized(a, 2.0), quantized(b, 2.0));
        assert_eq!(
            quantized(a, 2.0),
            Bounds::new(point(px(12.0), px(48.0)), size(px(216.0), px(740.0)))
        );
        assert_ne!(
            quantized(a, 2.0),
            quantized(Bounds::new(a.origin + point(px(0.5), px(0.)), a.size), 2.0)
        );
        assert_eq!(
            quantized(Bounds::new(point(px(12.3), px(48.3)), a.size), 1.0).origin,
            point(px(12.), px(48.))
        );
    }
}
