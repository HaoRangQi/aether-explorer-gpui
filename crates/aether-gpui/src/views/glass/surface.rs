//! 后台像素适配与 UI 线程动态纹理的唯一所有权。
use anyhow::{Context as _, Result, ensure};
use gpui_kit::{DevicePixels, DynamicTexture, Window, size};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

#[derive(Debug)]
pub(crate) struct BgraFrame {
    pub width: u32,
    pub height: u32,
    pub row_bytes: usize,
    pub bytes: Vec<u8>,
}

#[cfg(any(test, all(feature = "visual-test", target_os = "macos")))]
pub(crate) fn rgba_to_bgra(width: u32, height: u32, bytes: Vec<u8>) -> Result<BgraFrame> {
    rgba_to_bgra_with_check(width, height, bytes, &mut || Ok(()))
}

pub(crate) fn rgba_to_bgra_with_check(
    width: u32,
    height: u32,
    mut bytes: Vec<u8>,
    check: &mut impl FnMut() -> std::result::Result<(), &'static str>,
) -> Result<BgraFrame> {
    ensure!(width > 0 && height > 0, "image dimensions must be positive");
    let row_bytes = (width as usize)
        .checked_mul(4)
        .context("image stride overflow")?;
    let length = row_bytes
        .checked_mul(height as usize)
        .context("image length overflow")?;
    ensure!(
        bytes.len() == length,
        "image byte length does not match dimensions"
    );
    check().map_err(anyhow::Error::msg)?;
    for (row, pixels) in bytes.chunks_exact_mut(row_bytes).enumerate() {
        if row % 16 == 0 {
            check().map_err(anyhow::Error::msg)?;
        }
        super::optics::rgba_to_bgra(pixels);
    }
    check().map_err(anyhow::Error::msg)?;
    Ok(BgraFrame {
        width,
        height,
        row_bytes,
        bytes,
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Residency {
    pub textures: usize,
    pub bytes: usize,
    pub created: usize,
    pub removed: usize,
}

pub(crate) type OwnerLedger = Rc<Cell<Residency>>;

trait RemoveTexture {
    fn remove(self);
}

impl RemoveTexture for DynamicTexture {
    fn remove(self) {
        DynamicTexture::remove(self);
    }
}

struct OwnedTextures<T: RemoveTexture> {
    textures: Vec<T>,
    bytes: usize,
    ledger: OwnerLedger,
}

impl<T: RemoveTexture> OwnedTextures<T> {
    fn try_create(
        sizes: &[usize],
        ledger: OwnerLedger,
        mut create: impl FnMut(usize) -> Result<T>,
    ) -> Result<Self> {
        let mut group = Self {
            textures: Vec::new(),
            bytes: 0,
            ledger,
        };
        for (index, length) in sizes.iter().enumerate() {
            group.textures.push(create(index)?);
            group.bytes += length;
            let mut residency = group.ledger.get();
            residency.textures += 1;
            residency.bytes += length;
            residency.created += 1;
            group.ledger.set(residency);
        }
        Ok(group)
    }
}

impl<T: RemoveTexture> Drop for OwnedTextures<T> {
    fn drop(&mut self) {
        let count = self.textures.len();
        for texture in self.textures.drain(..) {
            texture.remove();
        }
        let mut residency = self.ledger.get();
        residency.textures -= count;
        residency.bytes -= self.bytes;
        residency.removed += count;
        self.ledger.set(residency);
    }
}

pub(crate) struct TextureGroup(OwnedTextures<DynamicTexture>);

impl TextureGroup {
    pub(crate) fn create(
        window: &mut Window,
        frames: &[BgraFrame],
        ledger: OwnerLedger,
    ) -> Result<Self> {
        Self::create_inner(window, frames, ledger, None)
    }

    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn create_injected(
        window: &mut Window,
        frames: &[BgraFrame],
        ledger: OwnerLedger,
        fail_at: usize,
    ) -> Result<Self> {
        Self::create_inner(window, frames, ledger, Some(fail_at))
    }

    fn create_inner(
        window: &mut Window,
        frames: &[BgraFrame],
        ledger: OwnerLedger,
        fail_at: Option<usize>,
    ) -> Result<Self> {
        ensure!(!frames.is_empty(), "texture group must contain a frame");
        let lengths = frames
            .iter()
            .map(|frame| frame.bytes.len())
            .collect::<Vec<_>>();
        let group = OwnedTextures::try_create(&lengths, ledger, |index| {
            ensure!(
                fail_at != Some(index),
                "injected dynamic texture create failure at {index}"
            );
            let frame = &frames[index];
            let width = i32::try_from(frame.width).context("texture width exceeds device range")?;
            let height =
                i32::try_from(frame.height).context("texture height exceeds device range")?;
            ensure!(
                width > 0 && height > 0,
                "texture dimensions must be positive"
            );
            let stride = (frame.width as usize)
                .checked_mul(4)
                .context("texture stride overflow")?;
            let length = stride
                .checked_mul(frame.height as usize)
                .context("texture length overflow")?;
            ensure!(
                frame.row_bytes == stride && frame.bytes.len() == length,
                "invalid BGRA frame layout"
            );
            window.create_dynamic_texture(
                size(DevicePixels(width), DevicePixels(height)),
                &frame.bytes,
                u32::try_from(stride).context("texture stride exceeds backend range")?,
            )
        })?;
        Ok(Self(group))
    }

    pub(crate) fn texture(&self, index: usize) -> Option<DynamicTexture> {
        self.0.textures.get(index).copied()
    }

    pub(crate) fn len(&self) -> usize {
        self.0.textures.len()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaintStatus {
    Pending,
    Ready,
    Failed,
}

pub(crate) struct FrameGate {
    expected: usize,
    painted: usize,
    status: PaintStatus,
}

impl FrameGate {
    pub(crate) fn new(expected: usize, valid: bool) -> Self {
        Self {
            expected,
            painted: 0,
            status: if valid {
                PaintStatus::Pending
            } else {
                PaintStatus::Failed
            },
        }
    }

    pub(crate) fn record(&mut self, success: bool) {
        self.painted += 1;
        if !success {
            self.status = PaintStatus::Failed;
        } else if self.status != PaintStatus::Failed && self.painted == self.expected {
            self.status = PaintStatus::Ready;
        }
    }

    pub(crate) fn status(&self) -> PaintStatus {
        self.status
    }
}

pub(crate) trait CohortTextures {
    fn len(&self) -> usize;
}
impl CohortTextures for TextureGroup {
    fn len(&self) -> usize {
        self.len()
    }
}

pub(crate) struct Cohort<G: CohortTextures> {
    pub output: super::pipeline::CpuOutput,
    textures: RefCell<Option<G>>,
    attempted: Cell<bool>,
}
impl<G: CohortTextures> Cohort<G> {
    pub fn new(output: super::pipeline::CpuOutput, textures: G) -> Self {
        Self {
            output,
            textures: RefCell::new(Some(textures)),
            attempted: Cell::new(false),
        }
    }
    pub fn attempted(&self) -> bool {
        self.attempted.get()
    }
    /// 显式撤下 backend owner；保留 scene lease 仍必须持有 CPU ticket。
    pub fn remove(&self) {
        self.textures.borrow_mut().take();
    }
}

pub(crate) struct PaintSnapshot<G: CohortTextures> {
    epoch: u64,
    cancellation: Arc<AtomicU64>,
    cohort: Option<Rc<Cohort<G>>>,
    retired: Option<u64>,
}
impl<G: CohortTextures> Clone for PaintSnapshot<G> {
    fn clone(&self) -> Self {
        Self {
            epoch: self.epoch,
            cancellation: self.cancellation.clone(),
            cohort: self.cohort.clone(),
            retired: self.retired,
        }
    }
}
impl<G: CohortTextures> PaintSnapshot<G> {
    pub fn new(
        epoch: u64,
        cancellation: Arc<AtomicU64>,
        cohort: Option<Rc<Cohort<G>>>,
        retired: Option<u64>,
    ) -> Self {
        Self {
            epoch,
            cancellation,
            cohort,
            retired,
        }
    }
    pub fn request(&self) -> Option<&super::pipeline::Request> {
        self.cohort.as_ref().map(|c| &c.output.request)
    }
    pub fn frame_index(&self, slot: usize) -> Option<usize> {
        self.cohort
            .as_ref()?
            .output
            .slots
            .get(slot)
            .copied()
            .flatten()
    }
    /// 顺序与该表面的实际 foregrounds 一致；未使用的前景为 None。
    #[cfg(any(test, all(feature = "visual-test", target_os = "macos")))]
    pub fn min_contrasts(&self, slot: usize) -> Option<super::pipeline::ContrastMinima> {
        self.cohort
            .as_ref()?
            .output
            .min_contrasts
            .get(slot)
            .copied()
            .flatten()
    }
    /// 根 painter 的每次真实 preflight/paint 调用；不借用 Explorer。
    pub fn begin(&self, layout_matches: bool) -> PaintFrame<G> {
        let current = self.cancellation.load(Ordering::Acquire) == self.epoch;
        let expected = self.cohort.as_ref().map_or(1, |c| c.output.frames.len());
        if current && let Some(cohort) = &self.cohort {
            cohort.attempted.set(true);
        }
        let valid = current
            && layout_matches
            && self.cohort.as_ref().is_some_and(|c| {
                c.output.generation == self.epoch
                    && c.textures
                        .borrow()
                        .as_ref()
                        .is_some_and(|g| g.len() == expected)
            });
        PaintFrame {
            snapshot: self.clone(),
            gate: Rc::new(RefCell::new(FrameGate::new(expected, valid))),
        }
    }
}

pub(crate) struct PaintFrame<G: CohortTextures> {
    snapshot: PaintSnapshot<G>,
    gate: Rc<RefCell<FrameGate>>,
}
impl<G: CohortTextures> Clone for PaintFrame<G> {
    fn clone(&self) -> Self {
        Self {
            snapshot: self.snapshot.clone(),
            gate: self.gate.clone(),
        }
    }
}
impl<G: CohortTextures> PaintFrame<G> {
    pub fn record(&self, success: bool) {
        self.gate.borrow_mut().record(success);
    }
    pub fn status(&self) -> PaintStatus {
        if self.snapshot.cancellation.load(Ordering::Acquire) != self.snapshot.epoch {
            self.gate.borrow_mut().record(false);
        }
        self.gate.borrow().status()
    }
    pub fn feedback(&self) -> PaintFeedback {
        PaintFeedback {
            epoch: self.snapshot.epoch,
            painted: self.snapshot.cohort.as_ref().map(|c| c.output.generation),
            retired: self.snapshot.retired,
            status: self.status(),
        }
    }
}
impl PaintFrame<TextureGroup> {
    pub fn slot_texture(&self, index: usize) -> Option<DynamicTexture> {
        self.texture(self.snapshot.frame_index(index)?)
    }
    pub fn texture(&self, index: usize) -> Option<DynamicTexture> {
        if self.snapshot.cancellation.load(Ordering::Acquire) != self.snapshot.epoch {
            return None;
        }
        self.snapshot
            .cohort
            .as_ref()?
            .textures
            .borrow()
            .as_ref()?
            .texture(index)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PaintFeedback {
    pub epoch: u64,
    pub painted: Option<u64>,
    pub retired: Option<u64>,
    pub status: PaintStatus,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapter_exchanges_red_blue_once_and_keeps_straight_alpha() {
        let frame = rgba_to_bgra(3, 1, vec![255, 0, 0, 255, 0, 0, 255, 128, 17, 83, 211, 0])
            .expect("valid RGBA fixture");
        assert_eq!((frame.width, frame.height, frame.row_bytes), (3, 1, 12));
        assert_eq!(
            frame.bytes,
            [0, 0, 255, 255, 255, 0, 0, 128, 211, 83, 17, 0]
        );
    }

    #[test]
    fn adapter_rejects_invalid_dimensions_lengths_and_checked_overflow() {
        for (width, height, bytes) in [
            (0, 1, vec![]),
            (1, 0, vec![]),
            (1, 1, vec![0; 3]),
            (1, 1, vec![0; 5]),
            (u32::MAX, u32::MAX, vec![]),
        ] {
            assert!(
                rgba_to_bgra(width, height, bytes).is_err(),
                "{width}x{height}"
            );
        }
    }

    #[test]
    fn bgra_checks_the_shared_deadline_before_and_every_sixteen_rows() {
        let mut checks = 0;
        let result = rgba_to_bgra_with_check(1, 64, vec![0; 256], &mut || {
            checks += 1;
            if checks == 3 { Err("deadline") } else { Ok(()) }
        });
        assert!(
            result.is_err(),
            "BGRA conversion must observe shared cancellation"
        );
        assert_eq!(checks, 3);
    }

    struct MockTexture(Rc<Cell<usize>>);

    impl RemoveTexture for MockTexture {
        fn remove(self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn group_failure_releases_partial_uploads_and_success_drop_releases_every_texture() {
        let ledger = OwnerLedger::default();
        let removed = Rc::new(Cell::new(0));
        let result = OwnedTextures::try_create(&[16, 32, 64], ledger.clone(), |index| {
            ensure!(index != 2, "injected create failure");
            Ok(MockTexture(removed.clone()))
        });
        assert!(result.is_err());
        assert_eq!(removed.get(), 2);
        assert_eq!(
            ledger.get(),
            Residency {
                created: 2,
                removed: 2,
                ..Residency::default()
            }
        );
        let group = OwnedTextures::try_create(&[16, 32], ledger.clone(), |_| {
            Ok(MockTexture(removed.clone()))
        })
        .expect("complete group");
        assert_eq!((ledger.get().textures, ledger.get().bytes), (2, 48));
        drop(group);
        assert_eq!(removed.get(), 4);
        assert_eq!(
            ledger.get(),
            Residency {
                created: 4,
                removed: 4,
                ..Residency::default()
            }
        );
    }

    #[test]
    fn frame_gate_requires_the_whole_group_and_failure_is_sticky() {
        let mut gate = FrameGate::new(3, true);
        gate.record(true);
        assert_eq!(gate.status(), PaintStatus::Pending);
        gate.record(false);
        gate.record(true);
        assert_eq!(gate.status(), PaintStatus::Failed);
        let mut ready = FrameGate::new(2, true);
        ready.record(true);
        ready.record(true);
        assert_eq!(ready.status(), PaintStatus::Ready);
        ready.record(false);
        assert_eq!(ready.status(), PaintStatus::Failed);
        let mut invalid = FrameGate::new(1, false);
        invalid.record(true);
        assert_eq!(invalid.status(), PaintStatus::Failed);
    }

    #[test]
    fn paint_snapshot_tracks_real_attempts_stale_generation_and_explicit_scene_removal() {
        struct Group(Rc<Cell<usize>>, usize);
        impl CohortTextures for Group {
            fn len(&self) -> usize {
                self.1
            }
        }
        impl Drop for Group {
            fn drop(&mut self) {
                self.0.set(self.0.get() + self.1);
            }
        }
        use super::super::{
            memory::MemoryLedger,
            pipeline::{
                CpuCache,
                tests::{Fixture, admit},
            },
        };
        let fixture = Fixture::new();
        let ledger = MemoryLedger::new(8 * 1024 * 1024);
        let output = admit(fixture.request(), CpuCache::default(), &ledger, 1)
            .run()
            .result
            .unwrap();
        let removed = Rc::new(Cell::new(0));
        let cohort = Rc::new(Cohort::new(output, Group(removed.clone(), 2)));
        let generation = Arc::new(AtomicU64::new(1));
        let snapshot = PaintSnapshot::new(1, generation.clone(), Some(cohort.clone()), None);
        assert!(!cohort.attempted());
        let frame = snapshot.begin(true);
        assert!(cohort.attempted(), "preflight is the retirement boundary");
        frame.record(true);
        assert_eq!(frame.status(), PaintStatus::Pending);
        frame.record(true);
        assert_eq!(frame.status(), PaintStatus::Ready);
        frame.record(false);
        assert_eq!(frame.status(), PaintStatus::Failed);
        generation.store(2, Ordering::Release);
        assert_eq!(snapshot.begin(true).status(), PaintStatus::Failed);
        cohort.remove();
        assert_eq!(
            removed.get(),
            2,
            "close removes backend metadata while old scene leases remain"
        );
        assert!(
            ledger.usage().bytes > 0,
            "CPU resident lease must remain charged"
        );
        drop(frame);
        drop(snapshot);
        drop(cohort);
        assert_eq!(ledger.usage().bytes, 0);
    }
}
