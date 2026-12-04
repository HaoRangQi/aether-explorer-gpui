use super::*;
use crate::views::glass::surface::{
    BgraFrame, FrameGate, OwnerLedger, PaintStatus, TextureGroup, rgba_to_bgra,
};
use gpui_kit::{
    base::input::{InputEvent, InputState},
    component::input::Input,
    prelude::*,
};
use gpui_kit_material::prelude::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

const ROOT: u32 = 0x0c141c;
const BODY: u32 = 0x293746;
const SLOT_COUNT: usize = 4;
const GROUP_COUNT: usize = SLOT_COUNT + 1;

fn rect(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
}

fn translated(mut bounds: Bounds<Pixels>, origin: Point<Pixels>) -> Bounds<Pixels> {
    bounds.origin += origin;
    bounds
}

fn placements() -> [Bounds<Pixels>; SLOT_COUNT] {
    [
        rect(20., 24., 64., 64.),
        rect(100., 24., 64., 64.),
        rect(10., 129., 320., 80.),
        rect(340., 124., 128., 64.),
    ]
}

fn masks() -> [Bounds<Pixels>; SLOT_COUNT] {
    [
        rect(20., 24., 64., 64.),
        rect(100., 24., 64., 64.),
        rect(20., 124., 300., 100.),
        rect(368., 124., 64., 64.),
    ]
}

fn material(window: &mut Window, root: Bounds<Pixels>, hovered: bool) {
    // 根清底必须不透明，才能覆盖已经插入 scene 的前几个纹理。
    window.paint_quad(fill(root, rgb(ROOT)));
    material_surfaces(window, root, hovered);
}

fn material_surfaces(window: &mut Window, root: Bounds<Pixels>, hovered: bool) {
    window.paint_quad(fill(
        translated(rect(20., 24., 64., 64.), root.origin),
        rgb(0),
    ));
    window.paint_quad(fill(
        translated(rect(100., 24., 64., 64.), root.origin),
        rgb(0xffffff),
    ));
    window.paint_quad(quad(
        translated(rect(20., 124., 300., 100.), root.origin),
        px(18.),
        rgb(0x223344),
        px(0.),
        transparent_black(),
        BorderStyle::default(),
    ));
    window.with_content_mask(
        Some(ContentMask {
            bounds: translated(masks()[3], root.origin),
        }),
        |window| {
            window.paint_quad(fill(
                translated(placements()[3], root.origin),
                rgb(if hovered { 0x384858 } else { 0x202830 }),
            ));
        },
    );
}

fn coverage(x: usize, y: usize) -> f32 {
    let dx = (x as f32 + 0.5 - 32.).abs() - 20.;
    let dy = (y as f32 + 0.5 - 32.).abs() - 20.;
    let distance = dx.max(0.).hypot(dy.max(0.)) + dx.max(dy).min(0.) - 12.;
    (0.5 - distance).clamp(0., 1.)
}

fn fixture(rounded: bool, variant: u8) -> Result<Vec<BgraFrame>> {
    (0..GROUP_COUNT)
        .map(|index| {
            let mut rgba = Vec::with_capacity(64 * 64 * 4);
            for y in 0..64 {
                for x in 0..64 {
                    let mut pixel = if index == 0 {
                        [12, 20, 28, 255]
                    } else {
                        match variant {
                            1 => [73, 145, 217, 255],
                            2 => [221, 71, 33, 255],
                            _ => match x / 16 {
                                0 => [211, 83, 17, 255],
                                1 => [192, 64, 32, 128],
                                2 => [255, 0, 0, 255],
                                _ => [0, 0, 255, 255],
                            },
                        }
                    };
                    if rounded && (1..=2).contains(&index) {
                        pixel[3] = (pixel[3] as f32 * coverage(x, y)).round() as u8;
                    }
                    rgba.extend_from_slice(&pixel);
                }
            }
            rgba_to_bgra(64, 64, rgba)
        })
        .collect()
}

struct ProbeView {
    input: Entity<InputState>,
    _input_subscription: Subscription,
    button_focus: FocusHandle,
    ledger: OwnerLedger,
    candidate: Option<(u64, Rc<TextureGroup>)>,
    retired: Option<Rc<TextureGroup>>,
    generation: u64,
    report: Option<(u64, PaintStatus)>,
    paint_failure: Option<usize>,
    stale: Option<DynamicTexture>,
    stale_rejected: bool,
    clicks: usize,
    submits: usize,
    hovers: usize,
    drags: usize,
    hovered: bool,
    later_successes: usize,
    failed_key: Option<u64>,
    failed_image: Option<Result<image::RgbaImage>>,
    root_paints: Rc<Cell<usize>>,
}

impl ProbeView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("输入中文，再按 Enter")
                .clean_on_escape()
        });
        let subscription = cx.subscribe(&input, |this, _, event, _| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submits += 1;
            }
        });
        Self {
            input,
            _input_subscription: subscription,
            button_focus: cx.focus_handle().tab_stop(true),
            ledger: OwnerLedger::default(),
            candidate: None,
            retired: None,
            generation: 0,
            report: None,
            paint_failure: None,
            stale: None,
            stale_rejected: false,
            clicks: 0,
            submits: 0,
            hovers: 0,
            drags: 0,
            hovered: false,
            later_successes: 0,
            failed_key: None,
            failed_image: None,
            root_paints: Rc::new(Cell::new(0)),
        }
    }

    fn upload(
        &mut self,
        frames: &[BgraFrame],
        failure: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        ensure!(
            self.retired.is_none(),
            "retired group still blocks upload admission"
        );
        self.generation += 1;
        self.report = None;
        self.failed_image = None;
        let result = match failure {
            Some(index) => {
                TextureGroup::create_injected(window, frames, self.ledger.clone(), index)
            }
            None => TextureGroup::create(window, frames, self.ledger.clone()),
        };
        match result {
            Ok(group) => {
                self.retired = self.candidate.take().map(|(_, group)| group);
                self.candidate = Some((self.generation, Rc::new(group)));
                self.paint_failure = None;
                self.failed_key = None;
            }
            Err(error) => {
                self.retired = self.candidate.take().map(|(_, group)| group);
                self.paint_failure = None;
                self.failed_key = Some(self.generation);
                window.refresh();
                cx.notify();
                return Err(error);
            }
        }
        window.refresh();
        cx.notify();
        Ok(())
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        assert!(
            self.retired.is_none(),
            "retired group must be drained before another transition"
        );
        self.generation += 1;
        self.retired = self.candidate.take().map(|(_, group)| group);
        self.paint_failure = None;
        self.failed_key = None;
        self.report = None;
        window.refresh();
        cx.notify();
    }

    fn decoration(&self, cx: &Context<Self>) -> AnyElement {
        let generation = self.generation;
        let candidate = self.candidate.clone();
        let attempted = candidate.is_some();
        let valid = self.failed_key != Some(generation)
            && candidate
                .as_ref()
                .is_some_and(|(key, group)| *key == generation && group.len() == GROUP_COUNT);
        let gate = Rc::new(RefCell::new(FrameGate::new(GROUP_COUNT, valid)));
        let root_gate = gate.clone();
        let root_group = candidate.as_ref().map(|(_, group)| group.clone());
        let failure = self.paint_failure;
        let later_successes = Rc::new(Cell::new(0));
        let root_later = later_successes.clone();
        let paint_count = self.root_paints.clone();
        let hovered = self.hovered;
        let root_origin = Rc::new(Cell::new(point(px(0.), px(0.))));
        let origin = root_origin.clone();
        let stale = self.stale;
        let stale_result = Rc::new(Cell::new(false));
        let stale_output = stale_result.clone();
        let mut layer = div().absolute().inset_0().child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    *root_gate.borrow_mut() = FrameGate::new(GROUP_COUNT, valid);
                    paint_count.set(paint_count.get() + 1);
                    root_later.set(0);
                    origin.set(bounds.origin);
                    window.paint_quad(fill(bounds, rgb(ROOT)));
                    if valid {
                        let result = root_group
                            .as_ref()
                            .and_then(|group| group.texture(0))
                            .context("missing root texture")
                            .and_then(|texture| {
                                if failure == Some(0) {
                                    texture.remove();
                                }
                                window.paint_dynamic_texture(bounds, texture)
                            });
                        root_gate.borrow_mut().record(result.is_ok());
                    }
                    material_surfaces(window, bounds, hovered);
                    if let Some(stale) = stale {
                        stale_output.set(window.paint_dynamic_texture(bounds, stale).is_err());
                    }
                },
            )
            .absolute()
            .inset_0(),
        );
        for (index, placement) in placements().into_iter().enumerate() {
            let mask = masks()[index];
            let group = candidate.as_ref().map(|(_, group)| group.clone());
            let gate = gate.clone();
            let origin = root_origin.clone();
            let failure = self.paint_failure;
            let later = later_successes.clone();
            let slot = canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    if !valid {
                        return;
                    }
                    let texture = group.as_ref().and_then(|group| group.texture(index + 1));
                    let result = texture
                        .context("missing group texture")
                        .and_then(|texture| {
                            if failure == Some(index + 1) {
                                texture.remove();
                            }
                            window.with_content_mask(
                                Some(ContentMask {
                                    bounds: translated(mask, origin.get()),
                                }),
                                |window| window.paint_dynamic_texture(bounds, texture),
                            )
                        });
                    if gate.borrow().status() == PaintStatus::Failed && result.is_ok() {
                        later.set(later.get() + 1);
                    }
                    gate.borrow_mut().record(result.is_ok());
                },
            )
            .absolute()
            .left(placement.origin.x - mask.origin.x)
            .top(placement.origin.y - mask.origin.y)
            .w(placement.size.width)
            .h(placement.size.height);
            layer = layer.child(
                div()
                    .absolute()
                    .left(mask.origin.x)
                    .top(mask.origin.y)
                    .w(mask.size.width)
                    .h(mask.size.height)
                    .overflow_hidden()
                    .when(index == 2, |parent| parent.rounded(px(18.)))
                    .child(slot),
            );
        }
        let weak = cx.entity().downgrade();
        layer
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        let status = gate.borrow().status();
                        if status != PaintStatus::Ready {
                            material(window, bounds, hovered);
                        }
                        let weak = weak.clone();
                        let stale_rejected = stale_result.get();
                        let later_successes = later_successes.get();
                        window.defer(cx, move |window, cx| {
                            // 只在故障验收中读回刚完成的故障 scene，先于 owner 请求下一帧清退休。
                            let failure_image = (attempted && status == PaintStatus::Failed)
                                .then(|| window.render_to_image());
                            let _ = weak.update(cx, |this, cx| {
                                if this.generation != generation {
                                    return;
                                }
                                this.report = Some((generation, status));
                                this.stale_rejected = stale_rejected;
                                if attempted {
                                    this.later_successes = later_successes;
                                }
                                if failure_image.is_some() {
                                    this.failed_image = failure_image;
                                }
                                // 本帧的完整根重画已撤掉旧 scene，才释放唯一退休组。
                                this.retired.take();
                                if status == PaintStatus::Failed && this.candidate.is_some() {
                                    this.failed_key = Some(generation);
                                    this.retired = this.candidate.take().map(|(_, group)| group);
                                    this.paint_failure = None;
                                    window.refresh();
                                    cx.notify();
                                }
                            });
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
            .into_any_element()
    }
}

impl Render for ProbeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .bg(rgb(ROOT))
            .text_color(rgb(0xf1f5f9))
            .child(self.decoration(cx))
            // 原始 toolbar 的圆角与 hit bounds 保留，背景由共同 painter 绘制。
            .child(
                div()
                    .absolute()
                    .left(px(20.))
                    .top(px(124.))
                    .w(px(300.))
                    .h(px(100.))
                    .rounded(px(18.))
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .left(px(16.))
                            .top(px(32.))
                            .child(crate::ui_test::probe(
                                "glass-probe-button",
                                MaterialButton::new("glass-probe-button")
                                    .variant(ButtonVariant::Tonal)
                                    .track_focus(&self.button_focus)
                                    .child("点击验证")
                                    .on_click(cx.listener(|this, _, _, _| this.clicks += 1)),
                            )),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(134.))
                            .top(px(34.))
                            .w(px(150.))
                            .child(crate::ui_test::probe(
                                "glass-probe-input",
                                Input::new(&self.input).appearance(false).w_full(),
                            )),
                    ),
            )
            // selected/hover 背景已在 painter；前景不能再次盖底。
            .child(
                div()
                    .absolute()
                    .left(px(368.))
                    .top(px(124.))
                    .w(px(64.))
                    .h(px(64.))
                    .overflow_hidden()
                    .child(
                        div()
                            .id("glass-probe-tab")
                            .absolute()
                            .left(px(-28.))
                            .top(px(0.))
                            .w(px(128.))
                            .h(px(64.))
                            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                                this.hovers += 1;
                                if event.pressed_button == Some(MouseButton::Left) {
                                    this.drags += 1;
                                }
                                if !this.hovered {
                                    this.hovered = true;
                                    cx.notify();
                                }
                            }))
                            .child(div().pt_2().px_3().child("Active tab")),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .left(px(20.))
                    .top(px(250.))
                    .w(px(540.))
                    .h(px(120.))
                    .bg(rgb(BODY))
                    .p_4()
                    .child("Material 前景 · 正文与状态保持不透明"),
            )
            .child(
                div()
                    .absolute()
                    .left(px(20.))
                    .top(px(395.))
                    .child("64×64 RGBA → BGRA · 独立 Metal 探针"),
            )
    }
}

pub(super) async fn native_frames(
    handle: AnyWindowHandle,
    cx: &mut AsyncApp,
    count: usize,
) -> Result<()> {
    for _ in 0..count {
        let tick = Rc::new(Cell::new(false));
        let observed = tick.clone();
        handle.update(cx, |_, window, _| {
            window.on_next_frame(move |_, _| observed.set(true));
        })?;
        wait_native_frame(tick, cx).await?;
    }
    Ok(())
}

async fn wait_native_frame(tick: Rc<Cell<bool>>, cx: &mut AsyncApp) -> Result<()> {
    for _ in 0..50 {
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
        if tick.get() {
            return Ok(());
        }
    }
    anyhow::bail!("native AppKit frame callback did not arrive")
}

pub(super) async fn native_tab_pointer(
    handle: AnyWindowHandle,
    position: Point<Pixels>,
    phase: aether_platform_macos::window_drag::testing::PointerPhase,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_platform_macos::window_drag as native;
    handle.update(cx, |_, window, _| unsafe {
        let view = crate::views::tabs::ns_view(window).unwrap();
        let origin = native::view_geometry(view)?.content;
        native::testing::post_pointer(
            view,
            native::ScreenPoint {
                x: origin.x + f32::from(position.x),
                y: origin.y + f32::from(position.y),
            },
            phase,
        )
    })??;
    pointer_frames(cx, 3).await
}

async fn pointer_frames(cx: &mut AsyncApp, count: usize) -> Result<()> {
    for _ in 0..count {
        let windows = tab_windows::windows(cx);
        ensure!(!windows.is_empty(), "pointer release left no live window");
        let tick = Rc::new(Cell::new(false));
        // Up 尚在 AppKit 队列中，源窗可能在回调前被合并关闭；等待真实存活窗的帧。
        for (handle, _) in windows {
            let observed = tick.clone();
            handle.update(cx, |_, window, _| {
                window.on_next_frame(move |_, _| observed.set(true));
            })?;
        }
        wait_native_frame(tick, cx).await?;
    }
    Ok(())
}

pub(super) async fn native_tab_drag(
    handle: AnyWindowHandle,
    from: Point<Pixels>,
    to: Point<Pixels>,
    release: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_platform_macos::window_drag::{self as native, testing::PointerPhase};
    let origin = handle
        .update(cx, |_, window, _| unsafe {
            native::view_geometry(crate::views::tabs::ns_view(window).unwrap())
        })??
        .content;
    let post = |position: Point<Pixels>, phase, cx: &mut AsyncApp| -> Result<()> {
        handle.update(cx, |_, window, _| unsafe {
            native::testing::post_pointer(
                crate::views::tabs::ns_view(window).unwrap(),
                native::ScreenPoint {
                    x: origin.x + f32::from(position.x),
                    y: origin.y + f32::from(position.y),
                },
                phase,
            )
        })??;
        Ok(())
    };
    post(from, PointerPhase::Down, cx)?;
    // App-local events do not hold a physical button; arm the drag before hover.
    post(from + point(px(8.), px(0.)), PointerPhase::Drag, cx)?;
    native_frames(handle, cx, 2).await?;
    for step in 1..=12 {
        post(
            from + (to - from) * (step as f32 / 12.),
            PointerPhase::Drag,
            cx,
        )?;
        native_frames(handle, cx, 2).await?;
    }
    if release {
        post(to, PointerPhase::Up, cx)?;
    }
    pointer_frames(cx, 3).await
}

pub(super) async fn native_click(
    handle: AnyWindowHandle,
    id: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let id: ElementId = id.into();
    let bounds = crate::ui_test::BOUNDS
        .with(|all| all.borrow().get(&(handle.window_id(), id.clone())).copied())
        .with_context(|| format!("element {id} has no rendered bounds"))?;
    let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
    ensure!(
        bounds.left() >= px(0.)
            && bounds.right() <= viewport.width
            && bounds.top() >= px(0.)
            && bounds.bottom() <= viewport.height,
        "element {id} is outside viewport: {bounds:?}"
    );
    handle.update(cx, |_, window, cx| {
        let position = bounds.center();
        let modifiers = Modifiers::default();
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                modifiers,
                pressed_button: None,
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers,
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers,
                click_count: 1,
            }),
            cx,
        );
    })?;
    native_frames(handle, cx, 2).await
}

pub(super) async fn native_key(
    handle: AnyWindowHandle,
    key: &'static str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let stroke = Keystroke::parse(key)?;
    handle.update(cx, |_, window, cx| window.dispatch_keystroke(stroke, cx))?;
    native_frames(handle, cx, 2).await
}

async fn native_text(handle: AnyWindowHandle, value: &str, cx: &mut AsyncApp) -> Result<()> {
    let mut stroke = Keystroke::parse("a")?;
    stroke.key_char = Some(value.to_owned());
    handle.update(cx, |_, window, cx| window.dispatch_keystroke(stroke, cx))?;
    native_frames(handle, cx, 2).await
}

fn readback(handle: AnyWindowHandle, name: &str, cx: &mut AsyncApp) -> Result<image::RgbaImage> {
    handle.update(cx, |_, window, cx| -> Result<_> {
        window.draw(cx).clear(cx);
        let image = window.render_to_image()?;
        let directory = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR")
            .context("probe capture directory is required")?;
        image.save(PathBuf::from(directory).join(format!("scene-liquid-glass-{name}.png")))?;
        Ok(image)
    })?
}

fn pixel(image: &image::RgbaImage, scale: f32, x: f32, y: f32, expected: [u8; 4]) -> Result<()> {
    let actual = image.get_pixel((x * scale) as u32, (y * scale) as u32).0;
    ensure!(
        actual.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1),
        "pixel ({x},{y}): {actual:?} != {expected:?}"
    );
    Ok(())
}

fn update<T>(
    handle: AnyWindowHandle,
    entity: &Entity<ProbeView>,
    cx: &mut AsyncApp,
    f: impl FnOnce(&mut ProbeView, &mut Window, &mut Context<ProbeView>) -> T,
) -> Result<T> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| f(this, window, cx))
    })
}

fn same_pixels(actual: &image::RgbaImage, baseline: &image::RgbaImage) -> Result<()> {
    ensure!(
        actual.dimensions() == baseline.dimensions(),
        "fallback dimensions changed"
    );
    let different = actual
        .pixels()
        .zip(baseline.pixels())
        .filter(|(a, b)| a != b)
        .count();
    ensure!(
        different == 0,
        "fallback differs from pure Material in {different} pixels"
    );
    Ok(())
}

async fn clear_group(
    handle: AnyWindowHandle,
    probe: &Entity<ProbeView>,
    cx: &mut AsyncApp,
) -> Result<()> {
    update(handle, probe, cx, |this, window, cx| this.clear(window, cx))?;
    native_frames(handle, cx, 2).await?;
    ensure!(
        probe.read_with(cx, |this, _| this.retired.is_none()
            && this.ledger.get().textures == 0),
        "retired group was not released after the Material frame"
    );
    Ok(())
}

async fn recovery_checks(
    handle: AnyWindowHandle,
    probe: &Entity<ProbeView>,
    raw: &[BgraFrame],
    baseline: &image::RgbaImage,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    // 先保留一个已可见 front，再让 root 创建成功、后续成员失败。
    for failure in 1..GROUP_COUNT {
        let before = probe.read_with(cx, |this, _| this.ledger.get());
        let result = update(handle, probe, cx, |this, window, cx| {
            this.upload(raw, Some(failure), window, cx)
        })?;
        ensure!(
            result.is_err(),
            "create injection {failure} unexpectedly succeeded"
        );
        native_frames(handle, cx, 2).await?;
        let after = probe.read_with(cx, |this, _| this.ledger.get());
        ensure!(
            after.textures == 0 && after.bytes == 0,
            "partial create leaked owner residency"
        );
        ensure!(
            after.created - before.created == failure,
            "create failure did not reach member {failure}"
        );
        ensure!(
            after.created == after.removed,
            "partial group removal count does not balance"
        );
        same_pixels(&readback(handle, "create-failure", cx)?, baseline)?;
        ensure!(
            probe.read_with(cx, |this, _| this
                .report
                .is_some_and(|(_, status)| status == PaintStatus::Failed)),
            "failed create reported effective"
        );
        update(handle, probe, cx, |this, window, cx| {
            this.upload(raw, None, window, cx)
        })??;
        native_frames(handle, cx, 2).await?;
    }
    clear_group(handle, probe, cx).await?;
    completed.push("liquid-glass-root-create-success-later-create-failure-atomic-removal");

    for failure in 0..GROUP_COUNT {
        update(handle, probe, cx, |this, window, cx| {
            this.upload(raw, None, window, cx)?;
            this.paint_failure = Some(failure);
            Ok::<_, anyhow::Error>(())
        })??;
        native_frames(handle, cx, 2).await?;
        ensure!(
            probe.read_with(cx, |this, _| this.report
                == Some((this.generation, PaintStatus::Failed))),
            "paint failure {failure} reported effective"
        );
        ensure!(
            probe.read_with(cx, |this, _| this.later_successes
                == GROUP_COUNT - failure - 1),
            "later successful paints did not exercise sticky failure"
        );
        let failure_image = update(handle, probe, cx, |this, _, _| this.failed_image.take())
            .context("failed frame readback")?
            .context("missing actual failed scene")??;
        same_pixels(&failure_image, baseline)?;
        let directory = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR")
            .context("probe capture directory is required")?;
        failure_image
            .save(PathBuf::from(directory).join("scene-liquid-glass-paint-failure.png"))?;
        clear_group(handle, probe, cx).await?;
    }
    completed
        .push("liquid-glass-every-paint-failure-clears-root-and-matches-material-pixel-for-pixel");

    update(handle, probe, cx, |this, window, cx| {
        this.upload(raw, None, window, cx)?;
        this.generation += 1;
        Ok::<_, anyhow::Error>(())
    })??;
    native_frames(handle, cx, 2).await?;
    same_pixels(&readback(handle, "stale-key", cx)?, baseline)?;
    clear_group(handle, probe, cx).await?;
    completed.push("liquid-glass-stale-group-key-falls-back-as-a-whole");

    for _reason in ["off", "native", "error"] {
        update(handle, probe, cx, |this, window, cx| {
            this.upload(raw, None, window, cx)
        })??;
        native_frames(handle, cx, 2).await?;
        update(handle, probe, cx, |this, window, cx| {
            this.clear(window, cx);
            ensure!(
                this.upload(raw, None, window, cx).is_err(),
                "retired group did not block new admission"
            );
            Ok::<_, anyhow::Error>(())
        })??;
        native_frames(handle, cx, 2).await?;
        ensure!(
            probe.read_with(cx, |this, _| this.ledger.get().textures == 0
                && this.retired.is_none()),
            "transition did not drain retired textures"
        );
        same_pixels(&readback(handle, "transition-material", cx)?, baseline)?;
    }
    completed.push("liquid-glass-off-native-error-material-retirement-and-readmission");
    Ok(())
}

fn rounded_pixels(image: &image::RgbaImage, scale: f32) -> Result<usize> {
    let mut edges = 0;
    let side = (16. * scale) as u32;
    for py in 0..side {
        for px in 0..side {
            let sx = (px as f32 + 0.5) / scale - 0.5;
            let sy = (py as f32 + 0.5) / scale - 0.5;
            let x0 = sx.floor();
            let y0 = sy.floor();
            let tx = sx - x0;
            let ty = sy - y0;
            let alpha = |x: f32, y: f32| {
                (coverage(x.clamp(0., 63.) as usize, y.clamp(0., 63.) as usize) * 255.).round()
                    / 255.
            };
            let q = alpha(x0, y0) * (1. - tx) * (1. - ty)
                + alpha(x0 + 1., y0) * tx * (1. - ty)
                + alpha(x0, y0 + 1.) * (1. - tx) * ty
                + alpha(x0 + 1., y0 + 1.) * tx * ty;
            if !(0.02..0.98).contains(&q) {
                continue;
            }
            let actual = image
                .get_pixel((20. * scale) as u32 + px, (24. * scale) as u32 + py)
                .0;
            let expected = [211., 83., 17.].map(|color| (color * q).round() as u8);
            ensure!(
                actual[..3]
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| a.abs_diff(b) <= 1)
                    && actual[3] == 255,
                "rounded coverage ({px},{py}) q={q}: {actual:?} != {expected:?}"
            );
            edges += 1;
        }
    }
    ensure!(
        edges > 8,
        "rounded probe did not sample enough partial coverage pixels"
    );
    Ok(edges)
}

async fn input_checks(
    handle: AnyWindowHandle,
    probe: &Entity<ProbeView>,
    scale: f32,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    native_click(handle, "glass-probe-button", cx).await?;
    ensure!(
        probe.read_with(cx, |this, _| this.clicks == 1),
        "Material button did not receive the real click"
    );
    native_click(handle, "glass-probe-input", cx).await?;
    native_text(handle, "液态玻璃", cx).await?;
    ensure!(
        probe.read_with(cx, |this, cx| this.input.read(cx).value() == "液态玻璃"),
        "Chinese input did not reach InputState"
    );
    native_key(handle, "enter", cx).await?;
    ensure!(
        probe.read_with(cx, |this, _| this.submits == 1),
        "Enter did not reach the input subscriber"
    );
    native_key(handle, "tab", cx).await?;
    ensure!(
        handle.update(cx, |_, window, cx| probe
            .read(cx)
            .button_focus
            .is_focused(window))?,
        "Tab did not move focus to the Material button"
    );
    native_key(handle, "shift-tab", cx).await?;
    native_key(handle, "escape", cx).await?;
    ensure!(
        probe.read_with(cx, |this, cx| this.input.read(cx).value().is_empty()),
        "Escape did not reach clean_on_escape"
    );
    handle.update(cx, |_, window, cx| {
        let start = point(px(418.), px(154.));
        let position = point(px(420.), px(154.));
        let modifiers = Modifiers::default();
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: start,
                modifiers,
                pressed_button: None,
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: start,
                button: MouseButton::Left,
                modifiers,
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                modifiers,
                pressed_button: Some(MouseButton::Left),
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers,
                click_count: 1,
            }),
            cx,
        );
    })?;
    native_frames(handle, cx, 2).await?;
    ensure!(
        probe.read_with(cx, |this, _| this.hovers > 0 && this.drags > 0),
        "active tab hover/drag did not reach its foreground handler"
    );
    let image = readback(handle, "input-hover-drag", cx)?;
    pixel(&image, scale, 420., 154., [255, 0, 0, 255])?;
    pixel(&image, scale, 380., 154., [124, 68, 60, 255])?;
    completed.push("liquid-glass-material-button-chinese-enter-tab-escape-hover-and-drag-input");
    Ok(())
}

async fn staging_checks(
    handle: AnyWindowHandle,
    probe: &Entity<ProbeView>,
    replacement: &[BgraFrame],
    scale: f32,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<String> {
    let error = update(handle, probe, cx, |this, window, _| -> Result<String> {
        let texture = this
            .candidate
            .as_ref()
            .and_then(|(_, group)| group.texture(1))
            .context("staging texture is missing")?;
        let bounds = Bounds::new(
            point(DevicePixels(0), DevicePixels(0)),
            size(DevicePixels(64), DevicePixels(64)),
        );
        let frame = &replacement[1];
        for _ in 0..4 {
            window.update_dynamic_texture(texture, bounds, &frame.bytes, frame.row_bytes as u32)?;
        }
        let error = window
            .update_dynamic_texture(texture, bounds, &frame.bytes, frame.row_bytes as u32)
            .expect_err("the fifth undrawn full-frame update must exceed the real staging budget");
        Ok(format!("{error:#}"))
    })??;
    ensure!(
        error.contains("staging queue is full"),
        "unexpected staging failure: {error}"
    );
    native_frames(handle, cx, 2).await?;
    update(handle, probe, cx, |this, window, _| {
        let texture = this
            .candidate
            .as_ref()
            .and_then(|(_, group)| group.texture(1))
            .expect("staging texture");
        window.update_dynamic_texture(
            texture,
            Bounds::new(
                point(DevicePixels(0), DevicePixels(0)),
                size(DevicePixels(64), DevicePixels(64)),
            ),
            &replacement[1].bytes,
            replacement[1].row_bytes as u32,
        )
    })??;
    native_frames(handle, cx, 2).await?;
    pixel(
        &readback(handle, "staging-recovered", cx)?,
        scale,
        28.,
        56.,
        [73, 145, 217, 255],
    )?;
    completed.push("liquid-glass-real-four-staged-frames-fifth-refused-and-native-draw-recovers");
    Ok(error)
}

fn residency(round: usize, ledger: &OwnerLedger) -> Result<serde_json::Value> {
    let memory = aether_platform_macos::graphics_probe::graphics_residency()?;
    let owned = ledger.get();
    Ok(
        json!({"round": round, "device_registry_id": memory.device_registry_id,
        "metal_allocated_bytes": memory.metal_allocated_bytes, "rss_bytes": memory.rss_bytes,
        "owner_textures": owned.textures, "owner_bytes": owned.bytes, "created": owned.created, "removed": owned.removed}),
    )
}

async fn stress_checks(
    handle: AnyWindowHandle,
    probe: &Entity<ProbeView>,
    variants: &[Vec<BgraFrame>; 2],
    scale: f32,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<serde_json::Value> {
    clear_group(handle, probe, cx).await?;
    let ledger = probe.read_with(cx, |this, _| this.ledger.clone());
    // 预热过相同 native/scene 入口之后取基线，整个 100 轮循环不做 readback。
    native_frames(handle, cx, 3).await?;
    let baseline = residency(0, &ledger)?;
    ensure!(
        baseline["metal_allocated_bytes"].as_u64().unwrap_or(0) > 0,
        "Metal device allocation counter is unavailable"
    );
    let mut samples = vec![baseline.clone()];
    for round in 1..=100 {
        if round > 1 {
            clear_group(handle, probe, cx).await?;
        }
        update(handle, probe, cx, |this, window, cx| {
            this.upload(&variants[(round - 1) % 2], None, window, cx)
        })??;
        native_frames(handle, cx, 2).await?;
        ensure!(
            probe.read_with(cx, |this, _| this.report
                == Some((this.generation, PaintStatus::Ready))
                && this.ledger.get().textures == GROUP_COUNT),
            "stress round {round} did not publish one complete group"
        );
        if [20, 50, 100].contains(&round) {
            samples.push(residency(round, &ledger)?);
        }
    }
    let paints_before_idle = probe.read_with(cx, |this, _| this.root_paints.get());
    native_frames(handle, cx, 3).await?;
    let paints_after_idle = probe.read_with(cx, |this, _| this.root_paints.get());
    ensure!(
        paints_before_idle == paints_after_idle,
        "idle frames repainted the decoration instead of reusing its scene"
    );
    pixel(
        &readback(handle, "stress-final", cx)?,
        scale,
        28.,
        56.,
        [221, 71, 33, 255],
    )?;
    let stale = probe
        .read_with(cx, |this, _| {
            this.candidate
                .as_ref()
                .and_then(|(_, group)| group.texture(1))
        })
        .context("last stress texture")?;
    clear_group(handle, probe, cx).await?;
    stale.remove();
    stale.remove();
    update(handle, probe, cx, |this, window, cx| {
        this.stale = Some(stale);
        ensure!(
            window
                .update_dynamic_texture(
                    stale,
                    Bounds::new(
                        point(DevicePixels(0), DevicePixels(0)),
                        size(DevicePixels(64), DevicePixels(64))
                    ),
                    &variants[0][1].bytes,
                    256
                )
                .is_err(),
            "removed handle accepted a CPU update"
        );
        window.refresh();
        cx.notify();
        Ok::<_, anyhow::Error>(())
    })??;
    native_frames(handle, cx, 2).await?;
    ensure!(
        probe.read_with(cx, |this, _| this.stale_rejected),
        "removed handle accepted a paint"
    );
    pixel(
        &readback(handle, "stress-retired", cx)?,
        scale,
        28.,
        56.,
        [0, 0, 0, 255],
    )?;
    native_frames(handle, cx, 2).await?;
    let after = residency(101, &ledger)?;
    ensure!(
        after["owner_textures"] == 0
            && after["owner_bytes"] == 0
            && after["created"] == after["removed"],
        "stress owner ledger did not return to zero"
    );
    ensure!(
        after["device_registry_id"] == baseline["device_registry_id"],
        "residency samples changed Metal devices"
    );
    let gpu_before = baseline["metal_allocated_bytes"]
        .as_u64()
        .context("Metal baseline")?;
    let gpu_after = after["metal_allocated_bytes"]
        .as_u64()
        .context("Metal final residency")?;
    ensure!(
        gpu_after <= gpu_before + 2 * 1024 * 1024,
        "Metal allocation grew after retirement: {gpu_before} -> {gpu_after}"
    );
    samples.push(after);
    completed
        .push("liquid-glass-100-native-replacements-without-per-round-readback-and-scene-reuse");
    completed
        .push("liquid-glass-removed-update-paint-rejected-and-owner-driver-residency-measured");
    Ok(
        json!({"replacements": 100, "readbacks_inside_replacement_loop": 0,
        "first_replacement_native_frame_callbacks": 2, "subsequent_replacement_native_frame_callbacks": 4,
        "total_replacement_native_frame_callbacks": 398,
        "idle_paints_before": paints_before_idle, "idle_paints_after": paints_after_idle,
        "residency_target": "MTLCreateSystemDefaultDevice currentAllocatedSize; proc_pidinfo current process pti_resident_size",
        "samples": samples, "post_retirement_gpu_growth_bytes": gpu_after as i64 - gpu_before as i64}),
    )
}

pub(super) async fn run(
    _main: AnyWindowHandle,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let raw = cx
        .background_executor()
        .spawn(async { fixture(false, 0) })
        .await?;
    let (handle, probe) = cx.update(|cx| {
        gpui_kit::open_window(
            WindowOptions {
                show: true,
                focus: true,
                window_bounds: Some(WindowBounds::Windowed(rect(100., 100., 580., 440.))),
                titlebar: None,
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| ProbeView::new(window, cx)),
        )
    })?;
    native_frames(handle, cx, 3).await?;
    let baseline = readback(handle, "material", cx)?;
    update(handle, &probe, cx, |this, window, cx| {
        this.upload(&raw, None, window, cx)
    })??;
    native_frames(handle, cx, 2).await?;
    let scale = handle.update(cx, |_, window, _| window.scale_factor())?;
    ensure!(
        probe.read_with(cx, |this, _| this.report) == Some((1, PaintStatus::Ready)),
        "whole-group paint was not acknowledged"
    );
    let image = readback(handle, "raw", cx)?;
    for (x, expected) in [
        (28., [211, 83, 17, 255]),
        (44., [96, 32, 16, 255]),
        (60., [255, 0, 0, 255]),
        (76., [0, 0, 255, 255]),
    ] {
        pixel(&image, scale, x, 56., expected)?;
    }
    pixel(&image, scale, 124., 56., [223, 159, 143, 255])?;
    pixel(&image, scale, 20.5, 129.5, [12, 20, 28, 255])?;
    pixel(&image, scale, 319.5, 129.5, [12, 20, 28, 255])?;
    pixel(&image, scale, 40., 140., [211, 83, 17, 255])?;
    pixel(&image, scale, 366., 154., [12, 20, 28, 255])?;
    pixel(&image, scale, 380., 154., [112, 52, 40, 255])?;
    pixel(&image, scale, 434., 154., [12, 20, 28, 255])?;
    pixel(&image, scale, 520., 350., [41, 55, 70, 255])?;
    completed.push("liquid-glass-bgra-straight-alpha-parent-clip-and-full-slot-mapping");
    recovery_checks(handle, &probe, &raw, &baseline, completed, cx).await?;
    let rounded = cx
        .background_executor()
        .spawn(async { fixture(true, 0) })
        .await?;
    update(handle, &probe, cx, |this, window, cx| {
        this.upload(&rounded, None, window, cx)
    })??;
    native_frames(handle, cx, 2).await?;
    let edges = rounded_pixels(&readback(handle, "rounded", cx)?, scale)?;
    completed.push("liquid-glass-cpu-coverage-aa-straight-alpha-without-double-rounding");
    input_checks(handle, &probe, scale, completed, cx).await?;
    let variants = cx
        .background_executor()
        .spawn(async { Ok::<_, anyhow::Error>([fixture(false, 1)?, fixture(false, 2)?]) })
        .await?;
    let staging_error = staging_checks(handle, &probe, &variants[0], scale, completed, cx).await?;
    let mut metrics = stress_checks(handle, &probe, &variants, scale, completed, cx).await?;
    metrics["staging_error"] = staging_error.into();
    metrics["rounded_partial_coverage_pixels"] = edges.into();
    metrics["group_textures"] = GROUP_COUNT.into();
    metrics["paint_failure_material_pixel_differences"] = json!([0, 0, 0, 0, 0]);
    let ledger = probe.read_with(cx, |this, _| this.ledger.clone());
    update(handle, &probe, cx, |this, window, cx| {
        this.stale = None;
        this.upload(&raw, None, window, cx)
    })??;
    native_frames(handle, cx, 2).await?;
    ensure!(
        ledger.get().textures == GROUP_COUNT,
        "close-path fixture was not resident"
    );
    handle.update(cx, |_, window, _| window.remove_window())?;
    drop(probe);
    cx.background_executor()
        .timer(Duration::from_millis(30))
        .await;
    ensure!(
        ledger.get().textures == 0 && ledger.get().created == ledger.get().removed,
        "closing the owner leaked dynamic textures"
    );
    metrics["after_window_close"] = residency(102, &ledger)?;
    let directory = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR")
        .context("probe capture directory is required")?;
    std::fs::write(
        PathBuf::from(directory).join("liquid-glass-measurements.json"),
        serde_json::to_vec_pretty(&metrics)?,
    )?;
    completed.push("liquid-glass-native-window-close-releases-the-last-whole-group");
    completed.push("liquid-glass-probe-complete");
    Ok(())
}
