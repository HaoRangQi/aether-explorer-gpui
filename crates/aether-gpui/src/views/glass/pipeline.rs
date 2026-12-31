//! Send 普通快照进入真实 CPU 流水线；窗口、主题取色与纹理上传留在 UI owner。
#[cfg(test)]
use super::optics::build_field_with_check;
use super::{
    GlassSource,
    backdrop::{Backdrop, BackdropSpec, WallpaperSource},
    memory::Reservation,
    optics::{
        FieldCache, FieldSpec, GeometryField, Grade, Image, LensBounds, MAX_SLOT_SAMPLES, contrast,
        interpolate_field, luminance_contrast, pixel_luminance, relative_luminance,
    },
    surface::{BgraFrame, rgba_to_bgra_with_check},
};
use aether_plugin_runtime::surface::SurfaceSession;
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

pub(crate) const SOFT_DEADLINE: Duration = Duration::from_millis(250);
// 为整组表面的采样与全像素对比度扫描保留 250 ms 预算。
pub(crate) const MAX_RASTER_SCALE: f64 = 1.0;
pub(crate) const SNAPSHOT_OVERHEAD: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    Cancelled,
    Deadline,
    ImageFailed,
    OverBudget,
    Readability,
}
const CANCELLED: &str = "Glass generation cancelled";
const DEADLINE: &str = "Glass soft deadline exceeded";
impl Failure {
    fn from_stage(message: &str) -> Self {
        match message {
            CANCELLED => Self::Cancelled,
            DEADLINE => Self::Deadline,
            _ => Self::ImageFailed,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RequestKey {
    pub wallpaper: u64,
    pub theme: u64,
    pub geometry: u64,
    pub settings: u64,
    pub source: GlassSource,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Foregrounds {
    colors: [[f64; 4]; 3],
    regions: [Option<LensBounds>; 3],
    len: usize,
    auto_contrast: bool,
}
impl Foregrounds {
    pub fn new(colors: &[[f64; 4]]) -> Result<Self, Failure> {
        let mut result = Self {
            colors: [[0.0; 4]; 3],
            regions: [None; 3],
            len: colors.len(),
            auto_contrast: true,
        };
        if colors.is_empty()
            || colors.len() > 3
            || !colors
                .iter()
                .flatten()
                .all(|c| c.is_finite() && (0.0..=1.0).contains(c))
        {
            return Err(Failure::ImageFailed);
        }
        result.colors[..colors.len()].copy_from_slice(colors);
        Ok(result)
    }
    pub fn auto_contrast(mut self, enabled: bool) -> Self {
        self.auto_contrast = enabled;
        self
    }
    /// 使用同帧布局记录的可见区域；零面积明确表示已被 mask 完全裁掉。
    pub fn within(mut self, regions: &[LensBounds]) -> Result<Self, Failure> {
        if regions.len() != self.len
            || regions.iter().any(|region| {
                ![
                    region.origin.x,
                    region.origin.y,
                    region.size.x,
                    region.size.y,
                ]
                .into_iter()
                .all(f64::is_finite)
                    || region.size.x < 0.0
                    || region.size.y < 0.0
            })
        {
            return Err(Failure::ImageFailed);
        }
        for (target, region) in self.regions.iter_mut().zip(regions) {
            *target = Some(*region);
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SlotRequest {
    pub bounds: LensBounds,
    pub radius: f64,
    pub range: f64,
    pub dispersion: f64,
    pub grade: Grade,
    pub foregrounds: Foregrounds,
}

#[derive(Clone, Debug)]
pub(crate) struct Request {
    pub key: RequestKey,
    pub source: WallpaperSource,
    pub backdrop: BackdropSpec,
    pub backing_scale: f64,
    pub slots: Vec<Option<SlotRequest>>,
}
impl SlotRequest {
    fn matches(self, other: Self) -> bool {
        self.bounds.origin == other.bounds.origin
            && self.bounds.size == other.bounds.size
            && self.radius == other.radius
            && self.range == other.range
            && self.dispersion == other.dispersion
            && self.grade.tint == other.grade.tint
            && self.grade.alpha == other.grade.alpha
            && self.grade.saturation == other.grade.saturation
            && self.grade.brightness == other.grade.brightness
            && self.grade.rim_light == other.grade.rim_light
            && self.foregrounds == other.foregrounds
    }
    fn intersects(self, backdrop: BackdropSpec) -> bool {
        self.bounds.origin.x < backdrop.width
            && self.bounds.origin.y < backdrop.height
            && self.bounds.origin.x + self.bounds.size.x > 0.0
            && self.bounds.origin.y + self.bounds.size.y > 0.0
    }
    fn validate(self) -> Result<(), Failure> {
        if ![
            self.bounds.origin.x,
            self.bounds.origin.y,
            self.bounds.size.x,
            self.bounds.size.y,
            self.radius,
            self.range,
            self.dispersion,
        ]
        .iter()
        .all(|n| n.is_finite())
            || self.bounds.size.x < 2.0
            || self.bounds.size.y < 2.0
            || self.radius < 0.0
            || !(0.0..=1.0).contains(&self.range)
            || !(0.0..=0.15).contains(&self.dispersion)
        {
            return Err(Failure::ImageFailed);
        }
        self.grade.validate().map_err(Failure::from_stage)
    }
}
impl Request {
    /// 内置表面与可见组件的完整快照；revision 与实际数据都必须匹配。
    pub fn matches(&self, other: &Self) -> bool {
        self.key == other.key
            && self.source == other.source
            && self.backdrop == other.backdrop
            && self.backing_scale == other.backing_scale
            && self.slots.len() == other.slots.len()
            && self
                .slots
                .iter()
                .zip(other.slots.iter())
                .all(|(a, b)| match (a, b) {
                    (None, None) => true,
                    (Some(a), Some(b)) => a.matches(*b),
                    _ => false,
                })
    }
    fn validate(&self) -> Result<(), Failure> {
        if self.slots.len() > super::MAX_SLOTS {
            return Err(Failure::OverBudget);
        }
        if self.key.source != GlassSource::Wallpaper
            || self.key.wallpaper != self.source.revision()
            || self.source.path().as_os_str().as_encoded_bytes().len() > 4096
            || ![
                self.backdrop.width,
                self.backdrop.height,
                self.backing_scale,
            ]
            .iter()
            .all(|n| n.is_finite() && *n > 0.0)
            || self.backing_scale < 0.5
        {
            return Err(Failure::ImageFailed);
        }
        for slot in self.slots.iter().flatten() {
            slot.validate()?;
        }
        Ok(())
    }
}

struct Decoded {
    source: WallpaperSource,
    image: Arc<Image>,
    _ticket: Reservation,
}
struct CachedBackdrop {
    source: WallpaperSource,
    backdrop: Backdrop,
    _ticket: Reservation,
}

#[derive(Clone, Default)]
pub(crate) struct CpuCache {
    decoded: Option<Arc<Decoded>>,
    backdrop: Option<Arc<CachedBackdrop>>,
    fields: FieldCache,
    field_tickets: Vec<Option<Arc<Reservation>>>,
}

pub(crate) trait Clock: Send + Sync {
    fn now(&self) -> Instant;
}
pub(crate) struct SystemClock;
impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

pub(crate) struct WorkCheck {
    generation: Arc<AtomicU64>,
    id: u64,
    pub deadline: Instant,
    clock: Arc<dyn Clock>,
}
impl WorkCheck {
    pub fn new(id: u64, generation: Arc<AtomicU64>, clock: Arc<dyn Clock>) -> Self {
        Self {
            generation,
            id,
            deadline: clock.now() + SOFT_DEADLINE,
            clock,
        }
    }
    #[cfg(feature = "visual-test")]
    fn trace(&self, stage: &str) {
        eprintln!(
            "AETHER_GLASS_STAGE generation={} stage={stage} elapsed_ms={}",
            self.id,
            SOFT_DEADLINE
                .saturating_sub(self.deadline.saturating_duration_since(self.clock.now()))
                .as_millis()
        );
    }
    pub fn poll(&self) -> Result<(), Failure> {
        if self.generation.load(Ordering::Acquire) != self.id {
            return Err(Failure::Cancelled);
        }
        if self.clock.now() >= self.deadline {
            return Err(Failure::Deadline);
        }
        Ok(())
    }
    fn stage(&self) -> Result<(), &'static str> {
        self.poll().map_err(|e| match e {
            Failure::Cancelled => CANCELLED,
            _ => DEADLINE,
        })
    }
}

pub(crate) struct RasterPlan {
    pub backdrop: BackdropSpec,
    pub fields: Vec<Option<FieldSpec>>,
    pub peak_bytes: usize,
    after_decode: usize,
}
impl RasterPlan {
    pub fn estimate(request: &Request, cache: &CpuCache, reduced: bool) -> Result<Self, Failure> {
        request.validate()?;
        let start = if reduced {
            0.5
        } else {
            request.backing_scale.min(MAX_RASTER_SCALE)
        };
        let mut backdrop = BackdropSpec {
            scale: start,
            ..request.backdrop
        };
        if backdrop.allocation().is_err() {
            backdrop.scale = 0.5;
            backdrop.allocation().map_err(|_| Failure::OverBudget)?;
            let (mut low, mut high) = (0.5, start);
            for _ in 0..40 {
                let mid = (low + high) * 0.5;
                if (BackdropSpec {
                    scale: mid,
                    ..backdrop
                })
                .allocation()
                .is_ok()
                {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            backdrop.scale = low;
        }
        let b_bytes = backdrop
            .allocation()
            .map_err(|_| Failure::OverBudget)?
            .rgba_bytes;
        let mut active: Vec<_> = request
            .slots
            .iter()
            .map(|slot| slot.is_some_and(|s| s.intersects(backdrop)))
            .collect();
        let samples = |slot: SlotRequest, scale: f64| -> Option<usize> {
            FieldSpec::new(
                slot.bounds.size.x,
                slot.bounds.size.y,
                slot.radius,
                slot.range,
                scale,
            )
            .ok()?
            .allocation()
            .ok()
            .map(|allocation| allocation.samples)
        };
        for (i, enabled) in active.iter_mut().enumerate() {
            if *enabled && samples(request.slots[i].unwrap(), 0.5).is_none() {
                *enabled = false;
            }
        }
        let total = |scale: f64, active: &[bool]| -> Option<usize> {
            let mut sum = 0usize;
            for (i, enabled) in active.iter().enumerate() {
                if *enabled {
                    sum = sum.checked_add(samples(request.slots[i].unwrap(), scale)?)?;
                }
            }
            Some(sum)
        };
        while !total(0.5, &active).is_some_and(|n| n <= MAX_SLOT_SAMPLES) {
            let largest = (0..active.len())
                .filter(|i| active[*i])
                .max_by_key(|i| {
                    (
                        *i >= super::HOST_SLOTS,
                        samples(request.slots[*i].unwrap(), 0.5),
                    )
                })
                .ok_or(Failure::OverBudget)?;
            active[largest] = false;
        }
        let mut scale = start;
        if !total(start, &active).is_some_and(|n| n <= MAX_SLOT_SAMPLES) {
            let (mut low, mut high) = (0.5, start);
            for _ in 0..40 {
                let mid = (low + high) * 0.5;
                if total(mid, &active).is_some_and(|n| n <= MAX_SLOT_SAMPLES) {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            scale = low;
        }
        // FieldSpec 使用百万分之一 scale；向下取整使量化不越过刚验证的 cap。
        scale = (scale * 1_000_000.0).floor() / 1_000_000.0;
        let mut fields = vec![None; active.len()];
        let mut new_fields = 0usize;
        let mut output = b_bytes;
        let mut cached_fields = cache.fields.clone();
        for i in 0..active.len() {
            if !active[i] {
                continue;
            }
            let slot = request.slots[i].unwrap();
            let spec = FieldSpec::new(
                slot.bounds.size.x,
                slot.bounds.size.y,
                slot.radius,
                slot.range,
                scale,
            )
            .map_err(|_| Failure::OverBudget)?;
            let allocation = spec.allocation().map_err(|_| Failure::OverBudget)?;
            output = add(output, allocation.rgba_bytes)?;
            if cached_fields.get(i, spec).is_none() {
                new_fields = add(new_fields, allocation.field_bytes)?;
            }
            fields[i] = Some(spec);
        }
        let source_reused = cache
            .decoded
            .as_ref()
            .is_some_and(|d| d.source == request.source);
        let b_reused = cache
            .backdrop
            .as_ref()
            .is_some_and(|b| b.source == request.source && b.backdrop.spec() == backdrop);
        let allocation = request
            .source
            .decode_allocation()
            .map_err(|_| Failure::OverBudget)?;
        let mut after_decode = add(add(if b_reused { 0 } else { b_bytes }, new_fields)?, output)?;
        if new_fields != 0 {
            // 同一时刻只传一张网格。覆盖有界 IPC 帧、解码向量及两条坐标轴。
            after_decode = add(
                after_decode,
                aether_plugin_protocol::ipc::MAX_IPC_FRAME_BYTES + 128 * 1024,
            )?;
        }
        let stage = add(
            if source_reused {
                0
            } else {
                allocation.rgba_bytes
            },
            after_decode,
        )?;
        let peak_bytes = stage.max(if source_reused {
            0
        } else {
            allocation.peak_bytes
        });
        Ok(Self {
            backdrop,
            fields,
            peak_bytes,
            after_decode,
        })
    }
}
fn add(a: usize, b: usize) -> Result<usize, Failure> {
    a.checked_add(b).ok_or(Failure::OverBudget)
}

pub(crate) type ContrastMinima = [Option<f64>; 3];

pub(crate) struct CpuOutput {
    pub generation: u64,
    pub request: Request,
    pub frames: Vec<BgraFrame>,
    pub slots: Vec<Option<usize>>,
    #[cfg(test)]
    pub grades: Vec<Option<Grade>>,
    #[cfg(any(test, all(feature = "visual-test", target_os = "macos")))]
    pub min_contrasts: Vec<Option<ContrastMinima>>,
    pub cache: CpuCache,
    _frames_ticket: Reservation,
    _overhead: Arc<Reservation>,
}
pub(crate) struct Completion {
    pub generation: u64,
    pub result: Result<CpuOutput, Failure>,
}
impl Completion {
    pub fn failed(generation: u64, failure: Failure) -> Self {
        Self {
            generation,
            result: Err(failure),
        }
    }
}

pub(crate) struct Work {
    pub surface: Option<Arc<SurfaceSession>>,
    pub generation: u64,
    pub request: Request,
    plan: RasterPlan,
    cache: CpuCache,
    reservation: Reservation,
    pub check: WorkCheck,
    overhead: Arc<Reservation>,
}
impl Work {
    pub fn admitted(
        request: Request,
        plan: RasterPlan,
        cache: CpuCache,
        reservation: Reservation,
        check: WorkCheck,
        overhead: Arc<Reservation>,
    ) -> Self {
        Self {
            generation: check.id,
            surface: None,
            request,
            plan,
            cache,
            reservation,
            check,
            overhead,
        }
    }
    pub fn run(self) -> Completion {
        self.run_with_decoder(|source, check| source.decode_with_check(&mut || check.stage()))
    }
    pub(super) fn run_with_decoder(
        self,
        decode: impl FnOnce(&WallpaperSource, &WorkCheck) -> Result<Arc<Image>, &'static str>,
    ) -> Completion {
        let generation = self.generation;
        Completion {
            generation,
            result: self.execute(decode),
        }
    }

    fn execute(
        mut self,
        decode: impl FnOnce(&WallpaperSource, &WorkCheck) -> Result<Arc<Image>, &'static str>,
    ) -> Result<CpuOutput, Failure> {
        #[cfg(feature = "visual-test")]
        self.check.trace("start");
        self.check.poll()?;
        let decoded = if let Some(decoded) = self
            .cache
            .decoded
            .as_ref()
            .filter(|d| d.source == self.request.source)
        {
            decoded.clone()
        } else {
            self.check.poll()?;
            let image = decode(&self.request.source, &self.check).map_err(Failure::from_stage)?;
            self.check.poll()?;
            image.validate().map_err(Failure::from_stage)?;
            if image.rgba.len()
                != self
                    .request
                    .source
                    .decode_allocation()
                    .map_err(|_| Failure::OverBudget)?
                    .rgba_bytes
            {
                return Err(Failure::ImageFailed);
            }
            let ticket = self
                .reservation
                .split(image.rgba.capacity())
                .ok_or(Failure::OverBudget)?;
            Arc::new(Decoded {
                source: self.request.source.clone(),
                image,
                _ticket: ticket,
            })
        };
        #[cfg(feature = "visual-test")]
        self.check.trace("decoded");
        if !self.reservation.shrink_to(self.plan.after_decode) {
            return Err(Failure::OverBudget);
        }
        self.check.poll()?;
        let backdrop = if let Some(backdrop) =
            self.cache.backdrop.as_ref().filter(|b| {
                b.source == self.request.source && b.backdrop.spec() == self.plan.backdrop
            }) {
            backdrop.clone()
        } else {
            let backdrop =
                Backdrop::build_with_check(&decoded.image, self.plan.backdrop, &mut || {
                    self.check.stage()
                })
                .map_err(Failure::from_stage)?;
            let ticket = self
                .reservation
                .split(backdrop.image.rgba.capacity())
                .ok_or(Failure::OverBudget)?;
            Arc::new(CachedBackdrop {
                source: self.request.source.clone(),
                backdrop,
                _ticket: ticket,
            })
        };
        #[cfg(feature = "visual-test")]
        self.check.trace("backdrop");
        self.check.poll()?;
        let mut fields = FieldCache::default();
        let mut field_tickets = vec![None; self.plan.fields.len()];
        for (i, spec) in self.plan.fields.iter().enumerate() {
            self.check.poll()?;
            let Some(spec) = spec else {
                continue;
            };
            let (field, ticket) = if let Some(field) = self.cache.fields.get(i, *spec) {
                (
                    field,
                    self.cache.field_tickets[i]
                        .clone()
                        .ok_or(Failure::OverBudget)?,
                )
            } else {
                let field = if let Some(service) = &self.surface {
                    let values = service
                        .field(spec.key(), self.check.deadline, || {
                            self.check.poll().is_err()
                        })
                        .map_err(|_| self.check.poll().err().unwrap_or(Failure::ImageFailed))?;
                    interpolate_field(*spec, &values, &mut || self.check.stage())
                        .map_err(Failure::from_stage)?
                } else {
                    #[cfg(test)]
                    {
                        build_field_with_check(*spec, &mut || self.check.stage())
                            .map_err(Failure::from_stage)?
                    }
                    #[cfg(not(test))]
                    {
                        return Err(Failure::ImageFailed);
                    }
                };
                let ticket = Arc::new(
                    self.reservation
                        .split(field.capacity_bytes())
                        .ok_or(Failure::OverBudget)?,
                );
                (field, ticket)
            };
            fields.insert(i, field).map_err(|_| Failure::OverBudget)?;
            field_tickets[i] = Some(ticket);
            self.check.poll()?;
        }
        #[cfg(feature = "visual-test")]
        self.check.trace("fields");
        let b = &backdrop.backdrop;
        let image = &b.image;
        let row_bytes = image.width.checked_mul(4).ok_or(Failure::OverBudget)?;
        let mut root = Vec::with_capacity(image.rgba.len());
        for (row, bytes) in image.rgba.chunks_exact(row_bytes).enumerate() {
            if row % 16 == 0 {
                self.check.poll()?;
            }
            root.extend_from_slice(bytes);
        }
        self.check.poll()?;
        let convert = |image: Image, check: &WorkCheck| {
            let width = u32::try_from(image.width).map_err(|_| Failure::OverBudget)?;
            let height = u32::try_from(image.height).map_err(|_| Failure::OverBudget)?;
            rgba_to_bgra_with_check(width, height, image.rgba, &mut || check.stage())
                .map_err(|error| Failure::from_stage(&error.to_string()))
        };
        let mut frames = Vec::with_capacity(1 + self.plan.fields.len());
        frames.push(convert(
            Image {
                width: image.width,
                height: image.height,
                rgba: root,
            },
            &self.check,
        )?);
        #[cfg(feature = "visual-test")]
        self.check.trace("root-bgra");
        let mut slots = vec![None; self.plan.fields.len()];
        #[cfg(test)]
        let mut grades = vec![None; self.plan.fields.len()];
        #[cfg(any(test, all(feature = "visual-test", target_os = "macos")))]
        let mut min_contrasts = vec![None; self.plan.fields.len()];
        for (i, frame_index) in slots.iter_mut().enumerate() {
            self.check.poll()?;
            let Some(spec) = self.plan.fields[i] else {
                continue;
            };
            let slot = self.request.slots[i].ok_or(Failure::ImageFailed)?;
            let field = fields.get(i, spec).ok_or(Failure::ImageFailed)?;
            let mut accepted = None;
            for candidate in 0..8 {
                #[cfg(feature = "visual-test")]
                self.check.trace(&format!("slot-{i}-candidate-{candidate}"));
                self.check.poll()?;
                let grade = Grade {
                    alpha: slot.grade.alpha + (1.0 - slot.grade.alpha) * candidate as f64 / 7.0,
                    ..slot.grade
                };
                let mut minima = [None; 3];
                let image = b
                    .render_lens_rows(
                        slot.bounds,
                        &field,
                        slot.dispersion,
                        grade,
                        &mut || self.check.stage(),
                        |image, y| {
                            // 组件在原层级绘制，透明圆角要保留下层内容而不是补成壁纸。
                            if i < super::HOST_SLOTS {
                                composite_lens_row(image, b, slot.bounds, y);
                            }
                            if !slot.foregrounds.auto_contrast {
                                return true;
                            }
                            measure_row(
                                image,
                                &field,
                                b,
                                slot.bounds,
                                slot.foregrounds,
                                y,
                                &mut minima,
                            );
                            // 最低值只能下降。只提前淘汰，不提前接纳，也不假定各档的对比度单调。
                            readable(&minima)
                        },
                    )
                    .map_err(Failure::from_stage)?;
                #[cfg(feature = "visual-test")]
                self.check.trace(&format!("slot-{i}-contrasts-{candidate}"));
                if let Some(image) = image {
                    if slot.foregrounds.auto_contrast {
                        if let Err(error) = validate_minima(&minima, slot.foregrounds) {
                            if i < super::HOST_SLOTS {
                                return Err(error);
                            }
                            break;
                        }
                    }
                    accepted = Some((image, grade, minima));
                    break;
                }
                if slot.grade.alpha == 1.0 {
                    break;
                }
            }
            let Some((image, _grade, _minima)) = accepted else {
                if i < super::HOST_SLOTS {
                    return Err(Failure::Readability);
                }
                // 自绘区前景与作者底色不兼容时仅退回该组件的实色。
                continue;
            };
            *frame_index = Some(frames.len());
            #[cfg(test)]
            {
                grades[i] = Some(_grade);
            }
            #[cfg(any(test, all(feature = "visual-test", target_os = "macos")))]
            {
                min_contrasts[i] = Some(_minima);
            }
            frames.push(convert(image, &self.check)?);
            self.check.poll()?;
        }
        let capacity = frames
            .iter()
            .try_fold(0usize, |n, frame| add(n, frame.bytes.capacity()))?;
        let frames_ticket = self
            .reservation
            .split(capacity)
            .ok_or(Failure::OverBudget)?;
        self.check.poll()?;
        Ok(CpuOutput {
            generation: self.generation,
            request: self.request,
            frames,
            slots,
            #[cfg(test)]
            grades,
            #[cfg(any(test, all(feature = "visual-test", target_os = "macos")))]
            min_contrasts,
            cache: CpuCache {
                decoded: Some(decoded),
                backdrop: Some(backdrop),
                fields,
                field_tickets,
            },
            _frames_ticket: frames_ticket,
            _overhead: self.overhead,
        })
    }
}

fn readable(minima: &ContrastMinima) -> bool {
    minima.iter().flatten().all(|minimum| *minimum >= 4.5)
}

fn composite_lens_row(image: &mut Image, backdrop: &Backdrop, bounds: LensBounds, y: usize) {
    for x in 0..image.width {
        let i = (y * image.width + x) * 4;
        if image.rgba[i + 3] == 255 {
            continue;
        }
        let coverage = image.rgba[i + 3] as f64 / 255.0;
        // ceil 后的纹理铺满真实 bounds，边缘也必须取同一窗口像素中心的 B。
        let wx = bounds.origin.x + (x as f64 + 0.5) / image.width as f64 * bounds.size.x;
        let wy = bounds.origin.y + (y as f64 + 0.5) / image.height as f64 * bounds.size.y;
        for channel in 0..3 {
            image.rgba[i + channel] = (image.rgba[i + channel] as f64 * coverage
                + backdrop.sample_window(wx, wy, channel) * 255.0 * (1.0 - coverage))
                .round() as u8;
        }
        image.rgba[i + 3] = 255;
    }
}

#[cfg(test)]
fn minimum_contrasts_with_check(
    image: &Image,
    field: &GeometryField,
    backdrop: &Backdrop,
    bounds: LensBounds,
    foregrounds: Foregrounds,
    check: &WorkCheck,
) -> Result<ContrastMinima, Failure> {
    check.poll()?;
    let mut minima: ContrastMinima = [None; 3];
    for y in 0..image.height {
        if y % 16 == 0 {
            check.poll()?;
        }
        measure_row(image, field, backdrop, bounds, foregrounds, y, &mut minima);
    }
    check.poll()?;
    validate_minima(&minima, foregrounds)?;
    Ok(minima)
}

fn measure_row(
    image: &Image,
    field: &GeometryField,
    backdrop: &Backdrop,
    bounds: LensBounds,
    foregrounds: Foregrounds,
    y: usize,
    minima: &mut ContrastMinima,
) {
    // 主次文字通常都是实色，整行只需转换一次；透明前景仍逐像素混合。
    let inks = foregrounds
        .colors
        .map(|[r, g, b, _]| relative_luminance([r, g, b]));
    for x in 0..image.width {
        // 圆角外的同源 B 不承载该表面前景；所有非零 AA coverage 仍逐像素检查。
        if field.coverage(y * image.width + x) <= 0.0 {
            continue;
        }
        let i = (y * image.width + x) * 4;
        let background = if image.rgba[i + 3] == 255 {
            std::array::from_fn(|ch| image.rgba[i + ch] as f64 / 255.0)
        } else {
            let coverage = image.rgba[i + 3] as f64 / 255.0;
            let wx = bounds.origin.x + (x as f64 + 0.5) / image.width as f64 * bounds.size.x;
            let wy = bounds.origin.y + (y as f64 + 0.5) / image.height as f64 * bounds.size.y;
            std::array::from_fn(|ch| {
                image.rgba[i + ch] as f64 / 255.0 * coverage
                    + backdrop.sample_window(wx, wy, ch) * (1.0 - coverage)
            })
        };
        let light = if image.rgba[i + 3] == 255 {
            pixel_luminance([image.rgba[i], image.rgba[i + 1], image.rgba[i + 2]])
        } else {
            relative_luminance(background)
        };
        for (index, color) in foregrounds.colors[..foregrounds.len].iter().enumerate() {
            if let Some(region) = foregrounds.regions[index] {
                let texel_x = bounds.size.x / image.width as f64;
                let texel_y = bounds.size.y / image.height as f64;
                let wx = bounds.origin.x + (x as f64 + 0.5) * texel_x;
                let wy = bounds.origin.y + (y as f64 + 0.5) * texel_y;
                // 线性过滤中，一个 texel 会影响中心两侧各一整个 texel 的前景。
                if region.size.x == 0.0
                    || region.size.y == 0.0
                    || wx + texel_x <= region.origin.x
                    || wx - texel_x >= region.origin.x + region.size.x
                    || wy + texel_y <= region.origin.y
                    || wy - texel_y >= region.origin.y + region.size.y
                {
                    continue;
                }
            }
            let ratio = if color[3] == 1.0 {
                luminance_contrast(inks[index], light)
            } else {
                let foreground = std::array::from_fn(|ch| {
                    color[ch] * color[3] + background[ch] * (1.0 - color[3])
                });
                contrast(foreground, background)
            };
            minima[index] = Some(minima[index].map_or(ratio, |minimum| minimum.min(ratio)));
        }
    }
}

fn validate_minima(minima: &ContrastMinima, foregrounds: Foregrounds) -> Result<(), Failure> {
    for (index, minimum) in minima[..foregrounds.len].iter().enumerate() {
        if minimum.is_none()
            && foregrounds.regions[index]
                .is_none_or(|region| region.size.x > 0.0 && region.size.y > 0.0)
        {
            return Err(Failure::ImageFailed);
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::memory::MemoryLedger;
    use super::super::optics::Vec2;
    use super::*;
    use aether_platform::thumbnails::{Thumbnail, ThumbnailKind};
    use image::ImageEncoder as _;
    use std::path::PathBuf;

    pub struct Fixture {
        pub dir: PathBuf,
        pub source: WallpaperSource,
    }
    impl Fixture {
        pub fn new() -> Self {
            Self::sized(4, 4, 1)
        }
        pub fn sized(width: u32, height: u32, revision: u64) -> Self {
            let dir = std::env::temp_dir().join(format!("aether-t05-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir(&dir).unwrap();
            let path = dir.join("wall-0123456789abcdef.png");
            image::codecs::png::PngEncoder::new(std::fs::File::create(&path).unwrap())
                .write_image(
                    &[255, 40, 0, 255].repeat(width as usize * height as usize),
                    width,
                    height,
                    image::ExtendedColorType::Rgba8,
                )
                .unwrap();
            let source = WallpaperSource::from_thumbnail(
                &Thumbnail {
                    path,
                    width,
                    height,
                    kind: ThumbnailKind::Wallpaper,
                },
                revision,
            )
            .unwrap();
            Self { dir, source }
        }
        pub fn request(&self) -> Request {
            Request {
                key: RequestKey {
                    wallpaper: self.source.revision(),
                    theme: 1,
                    geometry: 1,
                    settings: 1,
                    source: GlassSource::Wallpaper,
                },
                source: self.source.clone(),
                backdrop: BackdropSpec {
                    width: 64.0,
                    height: 48.0,
                    scale: 1.0,
                    base: [1.0; 3],
                    wallpaper_opacity: 0.18,
                    gradient_start: None,
                },
                backing_scale: 1.0,
                slots: vec![
                    Some(SlotRequest {
                        bounds: LensBounds {
                            origin: Vec2 { x: 5.25, y: 3.75 },
                            size: Vec2 { x: 30.5, y: 24.5 },
                        },
                        radius: 6.0,
                        range: 0.6,
                        dispersion: 0.1,
                        grade: Grade {
                            tint: [1.0; 3],
                            alpha: 0.3,
                            ..Grade::identity()
                        },
                        foregrounds: Foregrounds::new(&[[0.0, 0.0, 0.0, 1.0]]).unwrap(),
                    }),
                    None,
                    None,
                ],
            }
        }
    }
    #[test]
    fn arbitrary_regions_share_one_root_and_shrink_without_stale_frames() {
        let fixture = Fixture::new();
        let mut request = fixture.request();
        let first = request.clone();
        request.slots.extend([first.slots[0]; 5]);
        assert!(!first.matches(&request) && !request.matches(&first));
        let ledger = MemoryLedger::new(super::super::memory::WINDOW_CPU_LIMIT);
        let output = admit(request.clone(), CpuCache::default(), &ledger, 1)
            .run()
            .result
            .unwrap();
        assert_eq!(output.frames.len(), 7);
        assert_eq!(output.slots[7], Some(6));
        let next = admit(first, output.cache.clone(), &ledger, 2)
            .run()
            .result
            .unwrap();
        assert_eq!(next.frames.len(), 2);
        assert_eq!(next.slots.len(), 3);
        request.slots.resize(100, None);
        assert!(request.validate().is_err());
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    pub fn admit(request: Request, cache: CpuCache, ledger: &MemoryLedger, id: u64) -> Work {
        let plan = RasterPlan::estimate(&request, &cache, false).expect("bounded raster plan");
        let overhead = Arc::new(ledger.try_reserve(SNAPSHOT_OVERHEAD).unwrap());
        let ticket = ledger
            .try_reserve(plan.peak_bytes)
            .expect("stage peak fits");
        Work::admitted(
            request,
            plan,
            cache,
            ticket,
            WorkCheck::new(id, Arc::new(AtomicU64::new(id)), Arc::new(SystemClock)),
            overhead,
        )
    }

    #[test]
    #[ignore = "requires AETHER_SURFACE_PACKAGE and AETHER_PLUGIN_HOST"]
    fn wasm_surface_matches_reference_and_runs_the_full_pipeline() {
        let dir = tempfile::tempdir().unwrap();
        let service = aether_plugin_runtime::installation::PluginService::new(
            Arc::new(aether_core::Store::open_memory().unwrap()),
            dir.path().join("packages"),
            std::env::var_os("AETHER_PLUGIN_HOST").unwrap().into(),
        );
        let bytes = std::fs::read(std::env::var_os("AETHER_SURFACE_PACKAGE").unwrap()).unwrap();
        let plan = service
            .review_install_enabled(&bytes, aether_core::plugins::PluginSource::Local)
            .unwrap();
        let registry = service.install_reviewed(&plan).unwrap();
        let session = service
            .open_surface(&registry.installed[0].package_hash, || false)
            .unwrap();
        for (w, h, r) in [
            (953., 743., 28.),
            (216., 743., 28.),
            (220., 34., 12.),
            (1200., 56., 0.),
        ] {
            let spec = FieldSpec::new(w, h, r, 0.75, 1.).unwrap();
            let values = session
                .field(spec.key(), Instant::now() + SOFT_DEADLINE, || false)
                .unwrap();
            let field = interpolate_field(spec, &values, &mut || Ok(())).unwrap();
            let reference = build_field_with_check(spec, &mut || Ok(())).unwrap();
            let (mean, p99, light) = field.interpolation_error(&reference);
            eprintln!(
                "{w}x{h}: displacement mean={mean:.4} px p99={p99:.4} px, mean light error={light:.5}"
            );
            assert!(mean < 0.15 && p99 < 0.6 && light < 0.01);
        }
        let fixture = Fixture::sized(640, 480, 2);
        let mut request = fixture.request();
        request.backdrop.width = 1200.;
        request.backdrop.height = 800.;
        let template = request.slots[0].unwrap();
        request.slots = [(216., 743.), (953., 743.), (220., 34.)]
            .map(|(x, y)| {
                Some(SlotRequest {
                    bounds: LensBounds {
                        size: Vec2 { x, y },
                        ..template.bounds
                    },
                    ..template
                })
            })
            .to_vec();
        let ledger = MemoryLedger::new(super::super::memory::WINDOW_CPU_LIMIT);
        let mut work = admit(request, CpuCache::default(), &ledger, 1);
        work.surface = Some(session);
        let start = Instant::now();
        let output = work.run().result.unwrap();
        eprintln!(
            "cold raster {:?}, peak {} bytes",
            start.elapsed(),
            ledger.usage().peak
        );
        assert_eq!(output.frames.len(), 4);
        drop(output);
        assert_eq!(ledger.usage().bytes, 0);
    }

    #[test]
    #[ignore = "requires AETHER_SURFACE_PACKAGE, AETHER_RIPPLE_PACKAGE and AETHER_PLUGIN_HOST"]
    fn third_party_surface_changes_the_full_pipeline_without_changing_the_host() {
        let dir = tempfile::tempdir().unwrap();
        let service = aether_plugin_runtime::installation::PluginService::new(
            Arc::new(aether_core::Store::open_memory().unwrap()),
            dir.path().join("packages"),
            std::env::var_os("AETHER_PLUGIN_HOST").unwrap().into(),
        );
        let fixture = Fixture::new();
        let mut request = fixture.request();
        request.slots[0].as_mut().unwrap().grade.rim_light = 0.3;
        let ledger = MemoryLedger::new(8 * 1024 * 1024);
        let mut pixels = Vec::new();
        for variable in ["AETHER_SURFACE_PACKAGE", "AETHER_RIPPLE_PACKAGE"] {
            let bytes = std::fs::read(std::env::var_os(variable).unwrap()).unwrap();
            let plan = service
                .review_install_enabled(&bytes, aether_core::plugins::PluginSource::Local)
                .unwrap();
            let registry = service.install_reviewed(&plan).unwrap();
            let session = service
                .open_surface(&registry.installed.last().unwrap().package_hash, || false)
                .unwrap();
            let mut work = admit(request.clone(), CpuCache::default(), &ledger, 1);
            work.surface = Some(session);
            let output = work.run().result.unwrap();
            assert_eq!(output.frames.len(), 2);
            assert_eq!(output.slots, [Some(1), None, None]);
            pixels.push(output.frames[1].bytes.clone());
            drop(output);
            assert_eq!(ledger.usage().bytes, 0);
        }
        assert_ne!(
            pixels[0], pixels[1],
            "the installed component must own the shading algorithm"
        );
    }

    #[test]
    fn real_png_pipeline_delivers_matching_root_and_lens_bgra_with_live_capacity() {
        fn send<T: Send>() {}
        send::<Request>();
        send::<Work>();
        send::<Completion>();
        let fixture = Fixture::new();
        let ledger = MemoryLedger::new(8 * 1024 * 1024);
        let completion = admit(fixture.request(), CpuCache::default(), &ledger, 1).run();
        let output = completion.result.expect("real PNG must produce one cohort");
        assert_eq!(output.generation, 1);
        assert_eq!(output.frames.len(), 2);
        assert_eq!(output.slots, [Some(1), None, None]);
        let root = &output.frames[0];
        assert_eq!((root.width, root.height), (64, 48));
        assert!(
            root.bytes[2] > root.bytes[0],
            "root must exchange RGBA to BGRA exactly once"
        );
        let cache = output.cache.clone();
        let retained = ledger.usage().bytes;
        assert!(retained > 0);
        assert!(
            retained < ledger.usage().peak,
            "PNG scratch must retire after decode"
        );
        drop(output);
        assert!(ledger.usage().bytes > 0, "shared cache keeps its tickets");
        drop(cache);
        assert_eq!(ledger.usage().bytes, 0);
    }

    #[test]
    fn product_lens_uploads_opaque_pixels_composited_at_its_actual_window_centers() {
        let fixture = Fixture::new();
        let ledger = MemoryLedger::new(8 * 1024 * 1024);
        let request = fixture.request();
        let output = admit(request.clone(), CpuCache::default(), &ledger, 1)
            .run()
            .result
            .unwrap();
        let slot = request.slots[0].unwrap();
        let mut cache = output.cache.clone();
        let field = cache
            .fields
            .get(
                0,
                FieldSpec::new(
                    slot.bounds.size.x,
                    slot.bounds.size.y,
                    slot.radius,
                    slot.range,
                    1.0,
                )
                .unwrap(),
            )
            .unwrap();
        let backdrop = &cache.backdrop.as_ref().unwrap().backdrop;
        let raw = backdrop
            .render_lens_with_check(
                slot.bounds,
                &field,
                slot.dispersion,
                output.grades[0].unwrap(),
                &mut || Ok(()),
            )
            .unwrap();
        let frame = &output.frames[output.slots[0].unwrap()];
        assert!(
            raw.rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[3] > 0 && pixel[3] < 255)
        );
        for y in 0..raw.height {
            for x in 0..raw.width {
                let i = (y * raw.width + x) * 4;
                let coverage = raw.rgba[i + 3] as f64 / 255.0;
                let wx =
                    slot.bounds.origin.x + (x as f64 + 0.5) / raw.width as f64 * slot.bounds.size.x;
                let wy = slot.bounds.origin.y
                    + (y as f64 + 0.5) / raw.height as f64 * slot.bounds.size.y;
                assert_eq!(
                    frame.bytes[i + 3],
                    255,
                    "straight-alpha interpolation must not reapply coverage"
                );
                for channel in 0..3 {
                    let expected = (raw.rgba[i + channel] as f64 * coverage
                        + backdrop.sample_window(wx, wy, channel) * 255.0 * (1.0 - coverage))
                        .round() as u8;
                    assert_eq!(
                        frame.bytes[i + 2 - channel],
                        expected,
                        "pixel {x},{y}, channel {channel}"
                    );
                }
            }
        }
        let check = WorkCheck {
            generation: Arc::new(AtomicU64::new(1)),
            id: 1,
            deadline: Instant::now() + SOFT_DEADLINE,
            clock: Arc::new(SystemClock),
        };
        let mut rgba = frame.bytes.clone();
        super::super::optics::rgba_to_bgra(&mut rgba);
        let final_image = Image {
            width: frame.width as usize,
            height: frame.height as usize,
            rgba,
        };
        assert_eq!(
            output.min_contrasts[0],
            Some(
                minimum_contrasts_with_check(
                    &final_image,
                    &field,
                    backdrop,
                    slot.bounds,
                    slot.foregrounds,
                    &check
                )
                .unwrap()
            )
        );
    }

    #[test]
    fn product_raster_limits_cpu_samples_while_preserving_native_geometry() {
        let fixture = Fixture::new();
        let mut request = fixture.request();
        request.backing_scale = 2.0;
        request.backdrop.width = 1200.0;
        request.backdrop.height = 800.0;
        let slot = request.slots[0].as_mut().unwrap();
        slot.bounds.origin = Vec2 { x: 12.0, y: 48.0 };
        slot.bounds.size = Vec2 { x: 216.0, y: 740.0 };
        let plan = RasterPlan::estimate(&request, &CpuCache::default(), false).unwrap();
        assert_eq!(plan.backdrop.scale, 1.0);
        assert_eq!(
            plan.backdrop.allocation().unwrap().rgba_bytes,
            1200 * 800 * 4
        );
        let field = plan.fields[0].unwrap();
        assert_eq!(field.allocation().unwrap().samples, 216 * 740);
        assert_eq!(field.logical_size(), request.slots[0].unwrap().bounds.size);
        assert_eq!(request.backing_scale, 2.0);
        assert_eq!(
            request.slots[0].unwrap().bounds.origin,
            Vec2 { x: 12.0, y: 48.0 }
        );
    }

    #[test]
    fn raster_admission_keeps_the_inclusive_surface_sample_limit() {
        let fixture = Fixture::new();
        let mut request = fixture.request();
        request.backdrop.width = 2000.0;
        request.backdrop.height = 2000.0;
        let slot = request.slots[0].as_mut().unwrap();
        slot.bounds = LensBounds {
            origin: Vec2 { x: 0.0, y: 0.0 },
            size: Vec2 {
                x: 2000.0,
                y: 2000.0,
            },
        };
        for reduced in [false, true] {
            let plan = RasterPlan::estimate(&request, &CpuCache::default(), reduced).unwrap();
            let field =
                plan.fields[0].expect("a valid surface must not disappear at the sample limit");
            assert!(field.key().valid());
            assert!((0.5..=MAX_RASTER_SCALE).contains(&field.scale()));
            if reduced {
                assert_eq!(field.scale(), 0.5);
            }
            assert_eq!(field.allocation().unwrap().samples, MAX_SLOT_SAMPLES);
            assert!(plan.peak_bytes < super::super::memory::WINDOW_CPU_LIMIT);
        }

        request.slots[0].as_mut().unwrap().bounds.size.x = 2002.0;
        let plan = RasterPlan::estimate(&request, &CpuCache::default(), false).unwrap();
        assert!(plan.fields[0].is_none());
    }

    #[test]
    fn raster_admission_uses_the_surfaces_fractional_quantization() {
        let fixture = Fixture::new();
        for (width, height) in [(2000.1, 1999.9), (1999.9, 2000.1)] {
            let mut request = fixture.request();
            request.backdrop.width = 2000.1;
            request.backdrop.height = 2000.1;
            let slot = request.slots[0].as_mut().unwrap();
            slot.bounds = LensBounds {
                origin: Vec2 { x: 0.0, y: 0.0 },
                size: Vec2 {
                    x: width,
                    y: height,
                },
            };
            let bounds = slot.bounds;
            let (radius, range) = (slot.radius, slot.range);
            let expected = FieldSpec::new(width, height, radius, range, 0.5).unwrap();
            assert!(expected.key().valid());
            assert_eq!(expected.allocation().unwrap().samples, MAX_SLOT_SAMPLES);

            for reduced in [false, true] {
                let plan = RasterPlan::estimate(&request, &CpuCache::default(), reduced).unwrap();
                let field =
                    plan.fields[0].expect("fractional geometry must retain its valid surface");
                assert!(field.key().valid());
                assert_eq!(field.key().width, expected.key().width);
                assert_eq!(field.key().height, expected.key().height);
                assert_eq!(field.allocation().unwrap().samples, MAX_SLOT_SAMPLES);
                assert_eq!(
                    field,
                    FieldSpec::new(width, height, radius, range, field.scale()).unwrap()
                );
                if reduced {
                    assert_eq!(field, expected);
                }
                assert_eq!(request.slots[0].unwrap().bounds, bounds);
            }
        }
    }

    #[test]
    fn raster_estimate_fits_exact_budget_and_caps_large_slots_before_allocation() {
        let fixture = Fixture::new();
        let mut request = fixture.request();
        request.backing_scale = 2.0;
        request.backdrop.width = 1800.0;
        request.backdrop.height = 1200.0;
        request.slots[0].as_mut().unwrap().bounds.size = Vec2 { x: 900.0, y: 700.0 };
        let plan = RasterPlan::estimate(&request, &CpuCache::default(), false)
            .expect("caps reduce raster scale");
        assert!(plan.backdrop.allocation().unwrap().rgba_bytes <= 8_000_000);
        let samples: usize = plan
            .fields
            .iter()
            .flatten()
            .map(|f| f.allocation().unwrap().samples)
            .sum();
        assert!(samples <= 1_000_000);
        assert!(
            MemoryLedger::new(plan.peak_bytes)
                .try_reserve(plan.peak_bytes)
                .is_some()
        );
        assert!(
            MemoryLedger::new(plan.peak_bytes - 1)
                .try_reserve(plan.peak_bytes)
                .is_none()
        );
        request.slots[0].as_mut().unwrap().bounds.size = Vec2 {
            x: 5000.0,
            y: 5000.0,
        };
        assert!(
            RasterPlan::estimate(&request, &CpuCache::default(), false)
                .unwrap()
                .fields[0]
                .is_none()
        );
        request.backdrop.width = f64::MAX;
        assert!(matches!(
            RasterPlan::estimate(&request, &CpuCache::default(), false),
            Err(Failure::OverBudget)
        ));
    }

    #[test]
    fn readability_checks_an_isolated_bad_pixel_coverage_and_every_foreground() {
        let spec = BackdropSpec {
            width: 2.0,
            height: 32.0,
            scale: 1.0,
            base: [1.0; 3],
            wallpaper_opacity: 0.18,
            gradient_start: None,
        };
        let source = Image {
            width: 1,
            height: 1,
            rgba: vec![255; 4],
        };
        let backdrop = Backdrop::build_with_check(&source, spec, &mut || Ok(())).unwrap();
        let mut image = Image {
            width: 2,
            height: 32,
            rgba: vec![255; 256],
        };
        image.rgba[17 * 8..17 * 8 + 3].fill(0);
        let bounds = LensBounds {
            origin: Vec2 { x: 0.0, y: 0.0 },
            size: Vec2 { x: 2.0, y: 32.0 },
        };
        let field = build_field_with_check(
            FieldSpec::new(2.0, 32.0, 0.0, 0.6, 1.0).unwrap(),
            &mut || Ok(()),
        )
        .unwrap();
        let check = WorkCheck {
            generation: Arc::new(AtomicU64::new(1)),
            id: 1,
            deadline: Instant::now() + SOFT_DEADLINE,
            clock: Arc::new(SystemClock),
        };
        let black = Foregrounds::new(&[[0.0, 0.0, 0.0, 1.0]]).unwrap();
        let minima =
            minimum_contrasts_with_check(&image, &field, &backdrop, bounds, black, &check).unwrap();
        assert_eq!(minima, [Some(1.0), None, None]);
        assert!(
            !readable(&minima),
            "row 17 cannot hide between probe points"
        );
        image.rgba[17 * 8 + 3] = 0;
        let minima =
            minimum_contrasts_with_check(&image, &field, &backdrop, bounds, black, &check).unwrap();
        assert_eq!(minima, [Some(21.0), None, None]);
        assert!(
            readable(&minima),
            "rounded coverage composites with B before contrast"
        );
        let primary_and_secondary =
            Foregrounds::new(&[[0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]]).unwrap();
        let minima = minimum_contrasts_with_check(
            &image,
            &field,
            &backdrop,
            bounds,
            primary_and_secondary,
            &check,
        )
        .unwrap();
        assert_eq!(minima, [Some(21.0), Some(1.0), None]);
        assert!(!readable(&minima));
    }

    #[test]
    fn readability_excludes_only_zero_coverage_corners_and_keeps_partial_aa_pixels() {
        let spec = BackdropSpec {
            width: 20.0,
            height: 20.0,
            scale: 1.0,
            base: [1.0; 3],
            wallpaper_opacity: 0.18,
            gradient_start: None,
        };
        let backdrop = Backdrop::build_with_check(
            &Image {
                width: 1,
                height: 1,
                rgba: vec![255; 4],
            },
            spec,
            &mut || Ok(()),
        )
        .unwrap();
        let bounds = LensBounds {
            origin: Vec2 { x: 0.0, y: 0.0 },
            size: Vec2 { x: 20.0, y: 20.0 },
        };
        let field = build_field_with_check(
            FieldSpec::new(20.0, 20.0, 8.0, 0.6, 1.0).unwrap(),
            &mut || Ok(()),
        )
        .unwrap();
        let raw = backdrop
            .render_lens_with_check(
                bounds,
                &field,
                0.03,
                Grade {
                    tint: [1.0; 3],
                    alpha: 1.0,
                    saturation: 1.1,
                    brightness: 1.02,
                    rim_light: 0.18,
                },
                &mut || Ok(()),
            )
            .unwrap();
        let corner = raw
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .position(|p| p[3] == 0)
            .unwrap();
        let partial = raw
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .position(|p| p[3] > 0 && p[3] < 255)
            .unwrap();
        let mut image = Image {
            width: 20,
            height: 20,
            rgba: vec![255; 20 * 20 * 4],
        };
        image.rgba[corner * 4..corner * 4 + 3].fill(0);
        let check = WorkCheck {
            generation: Arc::new(AtomicU64::new(1)),
            id: 1,
            deadline: Instant::now() + SOFT_DEADLINE,
            clock: Arc::new(SystemClock),
        };
        let black = Foregrounds::new(&[[0.0, 0.0, 0.0, 1.0]]).unwrap();
        let minima =
            minimum_contrasts_with_check(&image, &field, &backdrop, bounds, black, &check).unwrap();
        assert_eq!(
            minima,
            [Some(21.0), None, None],
            "corner B carries no lens foreground"
        );
        image.rgba[partial * 4..partial * 4 + 3].fill(0);
        let minima =
            minimum_contrasts_with_check(&image, &field, &backdrop, bounds, black, &check).unwrap();
        assert_eq!(
            minima,
            [Some(1.0), None, None],
            "partial AA must remain in the final-pixel scan"
        );
        assert!(!readable(&minima));
    }

    #[test]
    fn readability_uses_each_foreground_region_and_its_bilinear_support() {
        let backdrop = Backdrop::build_with_check(
            &Image {
                width: 1,
                height: 1,
                rgba: vec![255; 4],
            },
            BackdropSpec {
                width: 20.0,
                height: 20.0,
                scale: 1.0,
                base: [1.0; 3],
                wallpaper_opacity: 0.18,
                gradient_start: None,
            },
            &mut || Ok(()),
        )
        .unwrap();
        let bounds = LensBounds {
            origin: Vec2 { x: 0.0, y: 0.0 },
            size: Vec2 { x: 20.0, y: 20.0 },
        };
        let field = build_field_with_check(
            FieldSpec::new(20.0, 20.0, 8.0, 0.6, 1.0).unwrap(),
            &mut || Ok(()),
        )
        .unwrap();
        let check = WorkCheck {
            generation: Arc::new(AtomicU64::new(1)),
            id: 1,
            deadline: Instant::now() + SOFT_DEADLINE,
            clock: Arc::new(SystemClock),
        };
        let region = LensBounds {
            origin: Vec2 { x: 8.2, y: 8.2 },
            size: Vec2 { x: 1.6, y: 1.6 },
        };
        let black = Foregrounds::new(&[[0.0, 0.0, 0.0, 1.0]]).unwrap();
        let scoped = black.within(&[region]).unwrap();
        let mut image = Image {
            width: 20,
            height: 20,
            rgba: vec![255; 20 * 20 * 4],
        };
        image.rgba[(10 * 20 + 1) * 4..(10 * 20 + 1) * 4 + 3].fill(0);
        let scan = |image: &Image, foregrounds| {
            minimum_contrasts_with_check(image, &field, &backdrop, bounds, foregrounds, &check)
        };
        assert_eq!(
            scan(&image, scoped).unwrap(),
            [Some(21.0), None, None],
            "unrelated surface pixels carry no selected ink"
        );
        image.rgba.fill(255);
        image.rgba[(8 * 20 + 7) * 4..(8 * 20 + 7) * 4 + 3].fill(0);
        assert_eq!(
            scan(&image, scoped).unwrap(),
            [Some(1.0), None, None],
            "bilinear neighbor outside the ink box still contributes"
        );
        image.rgba.fill(255);
        let partial = (0..400)
            .find(|i| field.coverage(*i) > 0.0 && field.coverage(*i) < 1.0)
            .unwrap();
        image.rgba[partial * 4..partial * 4 + 3].fill(0);
        let edge = LensBounds {
            origin: Vec2 {
                x: (partial % 20) as f64,
                y: (partial / 20) as f64,
            },
            size: Vec2 { x: 1.0, y: 1.0 },
        };
        assert_eq!(
            scan(&image, black.within(&[edge]).unwrap()).unwrap(),
            [Some(1.0), None, None],
            "partial AA inside a foreground support cannot be excluded"
        );
        let empty = LensBounds {
            size: Vec2 { x: 0.0, y: 0.0 },
            ..region
        };
        assert_eq!(
            scan(&image, black.within(&[empty]).unwrap()).unwrap(),
            [None; 3]
        );
        assert!(black.within(&[]).is_err());
        assert!(
            black
                .within(&[LensBounds {
                    size: Vec2 {
                        x: f64::NAN,
                        y: 1.0
                    },
                    ..region
                }])
                .is_err()
        );
        let outside = LensBounds {
            origin: Vec2 { x: 100.0, y: 100.0 },
            ..region
        };
        assert!(
            scan(&image, black.within(&[outside]).unwrap()).is_err(),
            "nonempty unscannable regions cannot silently pass"
        );
    }

    #[test]
    fn rejecting_seven_grades_on_the_first_pixel_costs_less_than_a_second_full_pass() {
        // 以相同尺寸的单档绘制为基线，按每 16 行的截止检查计量，不依赖机器负载。
        struct Meter(Instant, AtomicU64);
        impl Clock for Meter {
            fn now(&self) -> Instant {
                self.1.fetch_add(1, Ordering::Relaxed);
                self.0
            }
        }
        let fixture = Fixture::new();
        let ledger = MemoryLedger::new(8 * 1024 * 1024);
        let mut request = fixture.request();
        request.backdrop.height = 1024.;
        request.backdrop.wallpaper_opacity = 0.;
        request.backdrop.base = [0.; 3];
        let slot = request.slots[0].as_mut().unwrap();
        slot.bounds.size = Vec2 { x: 32., y: 1024. };
        slot.radius = 0.;
        slot.foregrounds = Foregrounds::new(&[[0.42, 0.42, 0.42, 1.]]).unwrap();
        let run = |alpha| {
            let mut request = request.clone();
            request.slots[0].as_mut().unwrap().grade.alpha = alpha;
            let meter = Arc::new(Meter(Instant::now(), AtomicU64::new(0)));
            let mut work = admit(request, CpuCache::default(), &ledger, 1);
            work.check.clock = meter.clone();
            let result = work.run().result.unwrap();
            assert_eq!(result.grades[0].unwrap().alpha, 1.);
            assert!(readable(&result.min_contrasts[0].unwrap()));
            (
                meter.1.load(Ordering::Relaxed),
                result.frames[1].bytes.clone(),
            )
        };
        let (direct, expected) = run(1.);
        let (search, actual) = run(0.);
        assert_eq!(actual, expected);
        assert!(search < 2 * direct, "search={search}, direct={direct}");
        assert_eq!(ledger.usage().bytes, 0);
    }

    #[test]
    fn alpha_candidates_find_first_readable_grade_and_conflicting_text_returns_material() {
        let fixture = Fixture::new();
        let mut request = fixture.request();
        request.backdrop.base = [0.0; 3];
        let slot = request.slots[0].as_mut().unwrap();
        slot.radius = 0.0;
        slot.grade.alpha = 0.0;
        let ledger = MemoryLedger::new(8 * 1024 * 1024);
        let output = admit(request.clone(), CpuCache::default(), &ledger, 1)
            .run()
            .result
            .expect("alpha search can restore contrast");
        assert!(output.grades[0].unwrap().alpha > 0.0);
        assert!(output.grades[0].unwrap().alpha < 1.0);
        drop(output);
        // 纯黑与纯白在窄亮度区间能同时达到 4.5；半透明次要文字才是无解 fixture。
        request.slots[0].as_mut().unwrap().foregrounds =
            Foregrounds::new(&[[0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 0.0, 0.5]]).unwrap();
        assert!(matches!(
            admit(request, CpuCache::default(), &ledger, 2).run().result,
            Err(Failure::Readability)
        ));
        assert_eq!(ledger.usage().bytes, 0);
    }

    #[test]
    fn transparency_explicit_opacity_is_not_increased_for_contrast() {
        let fixture = Fixture::new();
        let mut request = fixture.request();
        request.backdrop.base = [0.0; 3];
        let slot = request.slots[0].as_mut().unwrap();
        slot.radius = 0.0;
        slot.grade.alpha = 0.0;
        slot.foregrounds = slot.foregrounds.auto_contrast(false);
        let ledger = MemoryLedger::new(8 * 1024 * 1024);
        let output = admit(request, CpuCache::default(), &ledger, 1)
            .run()
            .result
            .unwrap();
        assert_eq!(output.grades[0].unwrap().alpha, 0.0);
        assert_eq!(output.min_contrasts[0].unwrap(), [None; 3]);
    }

    #[test]
    fn source_backdrop_and_origin_grade_field_cache_hits_reuse_the_same_capacity_tickets() {
        let fixture = Fixture::new();
        let ledger = MemoryLedger::new(8 * 1024 * 1024);
        let first = admit(fixture.request(), CpuCache::default(), &ledger, 1)
            .run()
            .result
            .unwrap();
        let mut moved = fixture.request();
        moved.key.geometry += 1;
        moved.slots[0].as_mut().unwrap().bounds.origin.x += 0.25;
        moved.slots[0].as_mut().unwrap().grade.alpha = 0.6;
        let second = admit(moved.clone(), first.cache.clone(), &ledger, 2)
            .run()
            .result
            .unwrap();
        assert!(Arc::ptr_eq(
            first.cache.decoded.as_ref().unwrap(),
            second.cache.decoded.as_ref().unwrap()
        ));
        assert!(Arc::ptr_eq(
            first.cache.backdrop.as_ref().unwrap(),
            second.cache.backdrop.as_ref().unwrap()
        ));
        assert!(Arc::ptr_eq(
            first.cache.field_tickets[0].as_ref().unwrap(),
            second.cache.field_tickets[0].as_ref().unwrap()
        ));
        let spec = FieldSpec::new(30.5, 24.5, 6.0, 0.6, 1.0).unwrap();
        let mut cache = first.cache.clone();
        let field = cache.fields.get(0, spec).unwrap();
        let mut second_cache = second.cache.clone();
        assert!(Arc::ptr_eq(
            &field,
            &second_cache.fields.get(0, spec).unwrap()
        ));
        moved.slots[0].as_mut().unwrap().range = 1.0;
        let third = admit(moved, second.cache.clone(), &ledger, 3)
            .run()
            .result
            .unwrap();
        assert!(!Arc::ptr_eq(
            first.cache.field_tickets[0].as_ref().unwrap(),
            third.cache.field_tickets[0].as_ref().unwrap()
        ));
        drop(first);
        drop(second);
        drop(third);
        drop(cache);
        drop(second_cache);
        drop(field);
        assert_eq!(ledger.usage().bytes, 0);
    }
}
