//! 后台像素适配与 UI 线程动态纹理的唯一所有权。
use anyhow::{Context as _, Result, ensure};
use gpui_kit::{DevicePixels, DynamicTexture, Window, size};
use std::{cell::Cell, rc::Rc};

#[derive(Debug)]
pub(crate) struct BgraFrame {
    pub width: u32,
    pub height: u32,
    pub row_bytes: usize,
    pub bytes: Vec<u8>,
}

pub(crate) fn rgba_to_bgra(width: u32, height: u32, mut bytes: Vec<u8>) -> Result<BgraFrame> {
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
    for pixel in bytes.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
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

    #[cfg(feature = "visual-test")]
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
}
