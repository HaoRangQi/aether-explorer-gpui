//! 受限壁纸 PNG 与 root、lens 共用的不透明背景；只接收可跨线程的数据。
use super::optics::{Cover, GeometryField, Grade, Image, LensBounds, SampleMap, render_field_rows};
use aether_platform::thumbnails::{Thumbnail, ThumbnailKind};
use image::{ColorType, ImageDecoder as _, Limits, codecs::png::PngDecoder};
use std::{
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::Arc,
};

pub(crate) const MAX_PNG_EDGE: u32 = 2048;
pub(crate) const MAX_PNG_FILE_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WallpaperSource {
    path: PathBuf,
    width: u32,
    height: u32,
    revision: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DecodeAllocation {
    pub rgba_bytes: usize,
    pub raw_bytes: usize,
    pub decoder_bytes: usize,
    pub reader_bytes: usize,
    pub peak_bytes: usize,
}

impl WallpaperSource {
    /// 只能交付 ThumbnailService 已经完成 blur 的受限缓存，不接受原始 URL。
    pub fn from_thumbnail(thumbnail: &Thumbnail, revision: u64) -> Result<Self, &'static str> {
        let name = thumbnail
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let cache_name = name
            .strip_prefix("wall-")
            .and_then(|name| name.strip_suffix(".png"));
        if thumbnail.kind != ThumbnailKind::Wallpaper
            || !thumbnail.path.is_absolute()
            || !cache_name.is_some_and(|name| {
                name.len() == 16 && name.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
            || thumbnail.width == 0
            || thumbnail.height == 0
            || thumbnail.width > MAX_PNG_EDGE
            || thumbnail.height > MAX_PNG_EDGE
        {
            return Err("Invalid bounded wallpaper cache");
        }
        Ok(Self {
            path: thumbnail.path.clone(),
            width: thumbnail.width,
            height: thumbnail.height,
            revision,
        })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn decode_allocation(&self) -> Result<DecodeAllocation, &'static str> {
        let rgba_bytes = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|n| n.checked_mul(4))
            .ok_or("PNG size overflow")?;
        // 缓存生产者使用 8-bit bitmap；raw 与 RGBA 转换最坏同时存活，decoder 另记账。
        let raw_bytes = rgba_bytes;
        let decoder_bytes = rgba_bytes
            .checked_add(2 * 1024 * 1024)
            .ok_or("PNG size overflow")?;
        let reader_bytes = 8192;
        let peak_bytes = rgba_bytes
            .checked_add(raw_bytes)
            .and_then(|n| n.checked_add(decoder_bytes))
            .and_then(|n| n.checked_add(reader_bytes))
            .ok_or("PNG size overflow")?;
        Ok(DecodeAllocation {
            rgba_bytes,
            raw_bytes,
            decoder_bytes,
            reader_bytes,
            peak_bytes,
        })
    }
    /// 只允许在获得 running 和内存准入后，由后台调用。
    pub fn decode_with_check(
        &self,
        check: &mut impl FnMut() -> Result<(), &'static str>,
    ) -> Result<Arc<Image>, &'static str> {
        let allocation = self.decode_allocation()?;
        check()?;
        let file = File::open(&self.path).map_err(|_| "Cannot read wallpaper PNG cache")?;
        let metadata = file
            .metadata()
            .map_err(|_| "Cannot inspect wallpaper PNG cache")?;
        if !metadata.is_file() || metadata.len() > MAX_PNG_FILE_BYTES {
            return Err("Wallpaper PNG exceeds file budget");
        }
        check()?;
        let mut limits = Limits::default();
        limits.max_image_width = Some(MAX_PNG_EDGE);
        limits.max_image_height = Some(MAX_PNG_EDGE);
        limits.max_alloc = Some(allocation.decoder_bytes as u64);
        // 流式读取；即使文件被追加，也不会超过本次已验证的长度。
        let reader = BufReader::with_capacity(
            allocation.reader_bytes,
            LimitedFile {
                file,
                length: metadata.len(),
                position: 0,
            },
        );
        let decoder = PngDecoder::with_limits(reader, limits)
            .map_err(|_| "Invalid or over-budget wallpaper PNG")?;
        check()?;
        if decoder.dimensions() != (self.width, self.height) {
            return Err("Wallpaper PNG dimensions changed");
        }
        let color = decoder.color_type();
        let channels = match color {
            ColorType::L8 => 1,
            ColorType::La8 => 2,
            ColorType::Rgb8 => 3,
            ColorType::Rgba8 => 4,
            _ => return Err("Wallpaper cache must use 8-bit PNG channels"),
        };
        let raw_length = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|n| n.checked_mul(channels))
            .ok_or("PNG size overflow")?;
        if decoder.total_bytes() != raw_length as u64 || raw_length > allocation.raw_bytes {
            return Err("Invalid decoded PNG byte length");
        }
        check()?;
        let mut raw = vec![0; raw_length];
        // image 的单次 decoder 调用不可抢占；前后共用调度器的 deadline/cancel check。
        decoder
            .read_image(&mut raw)
            .map_err(|_| "Cannot decode wallpaper PNG cache")?;
        check()?;
        let rgba = if color == ColorType::Rgba8 {
            raw
        } else {
            let mut rgba = vec![0; allocation.rgba_bytes];
            for y in 0..self.height as usize {
                if y % 16 == 0 {
                    check()?;
                }
                for x in 0..self.width as usize {
                    let pixel = y * self.width as usize + x;
                    let i = pixel * channels;
                    let (rgb, alpha) = match color {
                        ColorType::L8 => ([raw[i]; 3], 255),
                        ColorType::La8 => ([raw[i]; 3], raw[i + 1]),
                        ColorType::Rgb8 => ([raw[i], raw[i + 1], raw[i + 2]], 255),
                        _ => unreachable!(),
                    };
                    rgba[pixel * 4..pixel * 4 + 3].copy_from_slice(&rgb);
                    rgba[pixel * 4 + 3] = alpha;
                }
            }
            rgba
        };
        let image = Image {
            width: self.width as usize,
            height: self.height as usize,
            rgba,
        };
        image.validate()?;
        check()?;
        Ok(Arc::new(image))
    }
}

struct LimitedFile {
    file: File,
    length: u64,
    position: u64,
}
impl Read for LimitedFile {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let length = buffer.len().min((self.length - self.position) as usize);
        let read = self.file.read(&mut buffer[..length])?;
        self.position += read as u64;
        Ok(read)
    }
}
impl Seek for LimitedFile {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let position = match from {
            SeekFrom::Start(n) => n as i128,
            SeekFrom::Current(n) => self.position as i128 + n as i128,
            SeekFrom::End(n) => self.length as i128 + n as i128,
        };
        if !(0..=self.length as i128).contains(&position) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "PNG seek exceeds bounded file",
            ));
        }
        self.position = self.file.seek(SeekFrom::Start(position as u64))?;
        Ok(self.position)
    }
}

pub(crate) const MAX_BACKDROP_SAMPLES: usize = 2_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BackdropAllocation {
    pub width: usize,
    pub height: usize,
    pub rgba_bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BackdropSpec {
    pub width: f64,
    pub height: f64,
    pub scale: f64,
    pub base: [f64; 3],
    pub wallpaper_opacity: f64,
    pub gradient_start: Option<[f64; 3]>,
}

impl BackdropSpec {
    /// 调度器在 reserve 前调用；这里不读文件，也不分配像素。
    pub fn allocation(self) -> Result<BackdropAllocation, &'static str> {
        if ![self.width, self.height, self.scale]
            .iter()
            .all(|v| v.is_finite())
            || self.width <= 0.0
            || self.height <= 0.0
            || !(0.5..=2.0).contains(&self.scale)
            || !self.wallpaper_opacity.is_finite()
            || !(0.0..=1.0).contains(&self.wallpaper_opacity)
            || !self
                .base
                .iter()
                .chain(self.gradient_start.iter().flatten())
                .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
        {
            return Err("Invalid backdrop specification");
        }
        let width = (self.width * self.scale).ceil();
        let height = (self.height * self.scale).ceil();
        if !width.is_finite()
            || !height.is_finite()
            || width >= usize::MAX as f64
            || height >= usize::MAX as f64
        {
            return Err("Backdrop size overflow");
        }
        let (width, height) = (width as usize, height as usize);
        let samples = width.checked_mul(height).ok_or("Backdrop size overflow")?;
        let rgba_bytes = samples.checked_mul(4).ok_or("Backdrop size overflow")?;
        if samples > MAX_BACKDROP_SAMPLES {
            return Err("Backdrop exceeds sample budget");
        }
        Ok(BackdropAllocation {
            width,
            height,
            rgba_bytes,
        })
    }

    fn base_at(self, x: f64, y: f64) -> [f64; 3] {
        let Some(start) = self.gradient_start else {
            return self.base;
        };
        // 与 Fast Apple 的 135° 两个色标公式相同；B 自身不加 shader dither。
        let angle = (135.0_f64 - 90.0).to_radians();
        let (mut dx, mut dy) = (angle.cos(), angle.sin());
        if self.width > self.height {
            dy *= self.height / self.width;
        } else {
            dx *= self.width / self.height;
        }
        let extent = if dx.abs() > dy.abs() {
            self.width
        } else {
            self.height
        };
        let t = (((x - self.width * 0.5) * dx + (y - self.height * 0.5) * dy)
            / (dx.hypot(dy) * extent)
            + 0.5)
            .clamp(0.0, 1.0);
        std::array::from_fn(|ch| start[ch] * (1.0 - t) + self.base[ch] * t)
    }
}

pub(crate) struct Backdrop {
    pub image: Arc<Image>,
    spec: BackdropSpec,
    mapping: SampleMap,
}

impl Backdrop {
    pub fn build_with_check(
        source: &Image,
        spec: BackdropSpec,
        check: &mut impl FnMut() -> Result<(), &'static str>,
    ) -> Result<Self, &'static str> {
        source.validate()?;
        let allocation = spec.allocation()?;
        let cover = Cover::new(
            source.width as f64,
            source.height as f64,
            spec.width,
            spec.height,
        )?;
        check()?;
        let mut rgba = vec![0; allocation.rgba_bytes];
        for py in 0..allocation.height {
            if py % 16 == 0 {
                check()?;
            }
            for px in 0..allocation.width {
                // 上传时整幅纹理映射到 viewport；ceil 后两个轴的有效比例可能不同。
                let x = (px as f64 + 0.5) * spec.width / allocation.width as f64;
                let y = (py as f64 + 0.5) * spec.height / allocation.height as f64;
                let q = cover.source(x, y);
                let wallpaper = sample_premultiplied(source, q.x - 0.5, q.y - 0.5);
                let base = spec.base_at(x, y);
                let i = (py * allocation.width + px) * 4;
                for ch in 0..3 {
                    rgba[i + ch] = ((base[ch] * (1.0 - wallpaper[3] * spec.wallpaper_opacity)
                        + wallpaper[ch] * spec.wallpaper_opacity)
                        .clamp(0.0, 1.0)
                        * 255.0)
                        .round() as u8;
                }
                rgba[i + 3] = 255;
            }
        }
        check()?;
        let image = Arc::new(Image {
            width: allocation.width,
            height: allocation.height,
            rgba,
        });
        let mapping = SampleMap::viewport(&image, spec.width, spec.height)?;
        Ok(Self {
            image,
            spec,
            mapping,
        })
    }

    pub fn sample_window(&self, x: f64, y: f64, channel: usize) -> f64 {
        self.mapping.sample(&self.image, x, y, channel)
    }

    pub fn spec(&self) -> BackdropSpec {
        self.spec
    }

    /// bounds 保留真实布局；field 量化只影响图像几何，不能改变控件或点击区。
    pub fn render_lens_rows(
        &self,
        bounds: LensBounds,
        field: &GeometryField,
        dispersion: f64,
        grade: Grade,
        check: &mut impl FnMut() -> Result<(), &'static str>,
        accept_row: impl FnMut(&mut Image, usize) -> bool,
    ) -> Result<Option<Image>, &'static str> {
        render_field_rows(
            (&self.image, self.mapping),
            bounds,
            field,
            dispersion,
            grade,
            check,
            accept_row,
        )
    }

    #[cfg(test)]
    pub fn render_lens_with_check(
        &self,
        bounds: LensBounds,
        field: &GeometryField,
        dispersion: f64,
        grade: Grade,
        check: &mut impl FnMut() -> Result<(), &'static str>,
    ) -> Result<Image, &'static str> {
        self.render_lens_rows(bounds, field, dispersion, grade, check, |_, _| true)?
            .ok_or("Unexpected lens rejection")
    }
}

fn sample_premultiplied(image: &Image, x: f64, y: f64) -> [f64; 4] {
    let x = x.clamp(0.0, (image.width - 1) as f64);
    let y = y.clamp(0.0, (image.height - 1) as f64);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = (
        (x0 + 1).min(image.width - 1),
        (y0 + 1).min(image.height - 1),
    );
    let (fx, fy) = (x - x0 as f64, y - y0 as f64);
    let mut result = [0.0; 4];
    for (px, py, weight) in [
        (x0, y0, (1.0 - fx) * (1.0 - fy)),
        (x1, y0, fx * (1.0 - fy)),
        (x0, y1, (1.0 - fx) * fy),
        (x1, y1, fx * fy),
    ] {
        let i = (py * image.width + px) * 4;
        let alpha = image.rgba[i + 3] as f64 / 255.0;
        for (ch, value) in result[..3].iter_mut().enumerate() {
            *value += image.rgba[i + ch] as f64 / 255.0 * alpha * weight;
        }
        result[3] += alpha * weight;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::super::optics::{FieldSpec, Vec2, build_field_with_check};
    use super::*;
    use image::ImageEncoder as _;

    struct CachedPng {
        dir: PathBuf,
        thumbnail: Thumbnail,
    }
    impl CachedPng {
        fn new(width: u32, height: u32, rgba: &[u8]) -> Self {
            let dir = std::env::temp_dir().join(format!("aether-t04-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir(&dir).unwrap();
            let path = dir.join("wall-0123456789abcdef.png");
            let file = std::fs::File::create(&path).unwrap();
            image::codecs::png::PngEncoder::new(file)
                .write_image(rgba, width, height, image::ExtendedColorType::Rgba8)
                .unwrap();
            Self {
                dir,
                thumbnail: Thumbnail {
                    path,
                    width,
                    height,
                    kind: ThumbnailKind::Wallpaper,
                },
            }
        }
        fn source(&self) -> WallpaperSource {
            WallpaperSource::from_thumbnail(&self.thumbnail, 9).unwrap()
        }
    }
    impl Drop for CachedPng {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn limited_png_preserves_rgba_and_revision_without_a_second_blur() {
        let rgba = [250, 20, 90, 64, 0, 255, 10, 255];
        let png = CachedPng::new(2, 1, &rgba);
        let source = png.source();
        assert_eq!(source.path(), png.thumbnail.path);
        assert_eq!(source.revision(), 9);
        let decoded = source.decode_with_check(&mut || Ok(())).unwrap();
        assert_eq!((decoded.width, decoded.height), (2, 1));
        assert_eq!(decoded.rgba, rgba);
    }

    #[test]
    fn wallpaper_source_only_accepts_bounded_service_pngs() {
        let png = CachedPng::new(2, 1, &[0; 8]);
        assert!(WallpaperSource::from_thumbnail(&png.thumbnail, 0).is_ok());
        for index in 0..5 {
            let mut invalid = png.thumbnail.clone();
            match index {
                0 => invalid.kind = ThumbnailKind::Preview,
                1 => invalid.width = 2049,
                2 => invalid.height = 0,
                3 => invalid.path = PathBuf::from("wall-0123456789abcdef.png"),
                _ => invalid.path = png.dir.join("original.jpg"),
            }
            assert!(WallpaperSource::from_thumbnail(&invalid, 0).is_err());
        }
    }

    #[test]
    fn png_format_dimensions_file_size_and_corruption_are_rejected() {
        let png = CachedPng::new(2, 1, &[0; 8]);
        let mut misleading = png.thumbnail.clone();
        misleading.width = 1;
        assert!(
            WallpaperSource::from_thumbnail(&misleading, 0)
                .unwrap()
                .decode_with_check(&mut || Ok(()))
                .is_err()
        );
        std::fs::write(&png.thumbnail.path, b"GIF89a\x02\x00\x01\x00").unwrap();
        assert!(png.source().decode_with_check(&mut || Ok(())).is_err());
        std::fs::write(&png.thumbnail.path, b"\x89PNG\r\n\x1a\n").unwrap();
        assert!(png.source().decode_with_check(&mut || Ok(())).is_err());
        std::fs::OpenOptions::new()
            .write(true)
            .open(&png.thumbnail.path)
            .unwrap()
            .set_len(MAX_PNG_FILE_BYTES + 1)
            .unwrap();
        assert_eq!(
            png.source().decode_with_check(&mut || Ok(())).err(),
            Some("Wallpaper PNG exceeds file budget")
        );
    }

    #[test]
    fn png_dimensions_are_checked_by_decoder_before_image_allocation() {
        let png = CachedPng::new(2049, 1, &vec![0; 2049 * 4]);
        let mut declared = png.thumbnail.clone();
        declared.width = 2048;
        assert!(
            WallpaperSource::from_thumbnail(&declared, 0)
                .unwrap()
                .decode_with_check(&mut || Ok(()))
                .is_err()
        );
    }

    #[test]
    fn png_reservation_estimate_is_available_before_io_and_cancellation_is_shared() {
        let png = CachedPng::new(2, 1, &[0; 8]);
        let source = png.source();
        let allocation = source.decode_allocation().unwrap();
        assert_eq!(allocation.rgba_bytes, 8);
        assert_eq!(
            allocation.peak_bytes,
            allocation.rgba_bytes
                + allocation.raw_bytes
                + allocation.decoder_bytes
                + allocation.reader_bytes
        );
        std::fs::remove_file(source.path()).unwrap();
        assert_eq!(
            source.decode_with_check(&mut || Err("deadline")).err(),
            Some("deadline")
        );
        let mut largest = png.thumbnail.clone();
        largest.width = 2048;
        largest.height = 2048;
        let allocation = WallpaperSource::from_thumbnail(&largest, 0)
            .unwrap()
            .decode_allocation()
            .unwrap();
        assert_eq!(allocation.rgba_bytes, 16 * 1024 * 1024);
        assert_eq!(allocation.peak_bytes, 50 * 1024 * 1024 + 8192);
    }

    #[test]
    fn bounded_png_supports_all_service_eight_bit_channel_layouts() {
        let png = CachedPng::new(2, 1, &[0; 8]);
        for (color, raw, expected) in [
            (
                image::ExtendedColorType::L8,
                vec![10, 240],
                vec![10, 10, 10, 255, 240, 240, 240, 255],
            ),
            (
                image::ExtendedColorType::La8,
                vec![10, 127, 240, 0],
                vec![10, 10, 10, 127, 240, 240, 240, 0],
            ),
            (
                image::ExtendedColorType::Rgb8,
                vec![10, 20, 30, 40, 50, 60],
                vec![10, 20, 30, 255, 40, 50, 60, 255],
            ),
        ] {
            let file = std::fs::File::create(&png.thumbnail.path).unwrap();
            image::codecs::png::PngEncoder::new(file)
                .write_image(&raw, 2, 1, color)
                .unwrap();
            assert_eq!(
                png.source().decode_with_check(&mut || Ok(())).unwrap().rgba,
                expected
            );
        }
        let file = std::fs::File::create(&png.thumbnail.path).unwrap();
        image::codecs::png::PngEncoder::new(file)
            .write_image(&[0; 16], 2, 1, image::ExtendedColorType::Rgba16)
            .unwrap();
        assert_eq!(
            png.source().decode_with_check(&mut || Ok(())).err(),
            Some("Wallpaper cache must use 8-bit PNG channels")
        );
    }

    #[test]
    fn png_cancel_after_header_does_not_continue_to_pixel_decode() {
        let png = CachedPng::new(2, 1, &[0; 8]);
        let mut checks = 0;
        let result = png.source().decode_with_check(&mut || {
            checks += 1;
            if checks == 3 { Err("deadline") } else { Ok(()) }
        });
        assert_eq!(result.err(), Some("deadline"));
        assert_eq!(checks, 3);
    }

    #[test]
    fn source_backdrop_and_field_payloads_are_send_and_sync() {
        fn check<T: Send + Sync>() {}
        check::<WallpaperSource>();
        check::<Image>();
        check::<Backdrop>();
        check::<GeometryField>();
    }

    #[test]
    fn wallpaper_own_alpha_multiplies_the_requested_strength() {
        let source = Image {
            width: 1,
            height: 1,
            rgba: vec![0, 255, 128, 128],
        };
        for strength in [1.0, 0.59, 0.18, 0.0] {
            let mut spec = spec(4.3, 2.7, 1.5);
            spec.wallpaper_opacity = strength;
            let backdrop = Backdrop::build_with_check(&source, spec, &mut || Ok(())).unwrap();
            let alpha = 128.0 / 255.0 * strength;
            let expected: [u8; 3] = std::array::from_fn(|ch| {
                ((spec.base[ch] * (1.0 - alpha) + source.rgba[ch] as f64 / 255.0 * alpha) * 255.0)
                    .round() as u8
            });
            for p in backdrop.image.rgba.as_chunks::<4>().0.iter() {
                assert_eq!(&p[..3], &expected);
                assert_eq!(p[3], 255);
            }
        }
    }

    fn fixture(width: usize, height: usize) -> Image {
        let mut rgba = Vec::new();
        for y in 0..height {
            for x in 0..width {
                rgba.extend_from_slice(&[(x * 3) as u8, (y * 5) as u8, 180, 255]);
            }
        }
        Image {
            width,
            height,
            rgba,
        }
    }

    #[test]
    fn field_lens_samples_the_same_ceil_mapped_backdrop_as_root() {
        for (sw, sh, w, h) in [(61, 23, 11.3, 17.7), (23, 61, 17.7, 11.3)] {
            let backdrop =
                Backdrop::build_with_check(&fixture(sw, sh), spec(w, h, 1.5), &mut || Ok(()))
                    .unwrap();
            assert_eq!(backdrop.spec(), spec(w, h, 1.5));
            let field = build_field_with_check(
                FieldSpec::new(9.0, 9.0, 0.0, 0.0, 1.0).unwrap(),
                &mut || Ok(()),
            )
            .unwrap();
            let origin = Vec2 { x: 0.375, y: 1.125 };
            let size = Vec2 { x: 9.3, y: 9.1 };
            let lens = backdrop
                .render_lens_with_check(
                    LensBounds { origin, size },
                    &field,
                    0.0,
                    Grade::identity(),
                    &mut || Ok(()),
                )
                .unwrap();
            // range=0 的中心无 rim/body 位移，直接和 root 同一 B 点采样比较。
            for ch in 0..3 {
                assert_eq!(
                    lens.rgba[(4 * lens.width + 4) * 4 + ch],
                    (backdrop.sample_window(origin.x + size.x * 0.5, origin.y + size.y * 0.5, ch)
                        * 255.0)
                        .round() as u8
                );
            }
        }
    }

    fn spec(width: f64, height: f64, scale: f64) -> BackdropSpec {
        BackdropSpec {
            width,
            height,
            scale,
            base: [0.2, 0.3, 0.4],
            wallpaper_opacity: 0.18,
            gradient_start: None,
        }
    }

    #[test]
    fn root_and_slot_share_cover_at_fractional_viewport_origin_and_scale() {
        for (sw, sh, vw, vh) in [(61, 23, 11.3, 17.7), (23, 61, 17.7, 11.3)] {
            let source = fixture(sw, sh);
            let spec = spec(vw, vh, 1.5);
            let b = Backdrop::build_with_check(&source, spec, &mut || Ok(())).unwrap();
            assert_eq!(
                (b.image.width, b.image.height),
                ((vw * 1.5).ceil() as usize, (vh * 1.5).ceil() as usize)
            );
            let origin = (2.375, 1.125);
            let cover_scale = (vw / sw as f64).max(vh / sh as f64);
            let crop_x = (sw as f64 * cover_scale - vw) * 0.5;
            let crop_y = (sh as f64 * cover_scale - vh) * 0.5;
            for (px, py) in [(0, 0), (3, 5), (b.image.width - 1, b.image.height - 1)] {
                let wx = (px as f64 + 0.5) * vw / b.image.width as f64;
                let wy = (py as f64 + 0.5) * vh / b.image.height as f64;
                for ch in 0..3 {
                    let root = b.image.rgba[(py * b.image.width + px) * 4 + ch] as f64 / 255.0;
                    let slot =
                        b.sample_window(origin.0 + (wx - origin.0), origin.1 + (wy - origin.1), ch);
                    assert!((root - slot).abs() < 1e-12, "root/slot mapping drift");
                    let qx = (wx + crop_x) / cover_scale - 0.5;
                    let qy = (wy + crop_y) / cover_scale - 0.5;
                    let expected = ((spec.base[ch] * 0.82 + source.sample(qx, qy, ch) * 0.18)
                        * 255.0)
                        .round() as u8;
                    assert_eq!(b.image.rgba[(py * b.image.width + px) * 4 + ch], expected);
                }
            }
            assert!(b.image.rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        }
    }

    #[test]
    fn transparent_hidden_rgb_cannot_pollute_gradient_edges() {
        let mut source = Image {
            width: 2,
            height: 1,
            rgba: vec![200, 30, 90, 255, 0, 0, 0, 0],
        };
        let mut spec = spec(5.3, 2.7, 1.5);
        spec.gradient_start = Some([0.8, 0.7, 0.6]);
        let black = Backdrop::build_with_check(&source, spec, &mut || Ok(())).unwrap();
        source.rgba[4..7].copy_from_slice(&[255, 255, 255]);
        let white = Backdrop::build_with_check(&source, spec, &mut || Ok(())).unwrap();
        assert_eq!(black.image.rgba, white.image.rgba);
        assert!(
            black
                .image
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[3] == 255)
        );
    }

    #[test]
    fn gradient_uses_the_actual_gpui_direction_and_aspect_ratio() {
        let transparent = Image {
            width: 1,
            height: 1,
            rgba: vec![255, 0, 255, 0],
        };
        for (w, h) in [(80.0, 20.0), (20.0, 80.0)] {
            let mut spec = spec(w, h, 1.0);
            spec.base = [1.0; 3];
            spec.gradient_start = Some([0.0; 3]);
            let b = Backdrop::build_with_check(&transparent, spec, &mut || Ok(())).unwrap();
            // 135° 的方向先转 45°，短轴分量再按宽高比缩短。
            let (dx, dy) = if w > h {
                (1.0_f64, h / w)
            } else {
                (w / h, 1.0_f64)
            };
            let denominator = dx.hypot(dy) * w.max(h);
            for (x, y) in [(0, 0), (7, 9), (w as usize - 1, h as usize - 1)] {
                let t = (((x as f64 + 0.5 - w * 0.5) * dx + (y as f64 + 0.5 - h * 0.5) * dy)
                    / denominator
                    + 0.5)
                    .clamp(0.0, 1.0);
                assert_eq!(
                    b.image.rgba[(y * b.image.width + x) * 4],
                    (t * 255.0).round() as u8
                );
            }
        }
    }

    #[test]
    fn backdrop_rejects_invalid_or_over_budget_geometry_before_work() {
        let source = fixture(2, 2);
        let mut calls = 0;
        for s in [
            spec(f64::MAX, 2.0, 2.0),
            spec(2001.0, 1000.0, 1.0),
            spec(2.0, 2.0, 0.49),
            spec(2.0, 2.0, f64::NAN),
        ] {
            assert!(
                Backdrop::build_with_check(&source, s, &mut || {
                    calls += 1;
                    Ok(())
                })
                .is_err()
            );
        }
        assert_eq!(calls, 0);
        let at_cap =
            Backdrop::build_with_check(&source, spec(2000.0, 1000.0, 1.0), &mut || Ok(())).unwrap();
        assert_eq!(at_cap.image.rgba.len(), 8_000_000);
    }

    #[test]
    fn backdrop_checks_shared_cancellation_at_stage_boundaries_and_every_sixteen_rows() {
        let mut calls = 0;
        let result = Backdrop::build_with_check(&fixture(2, 2), spec(8.0, 40.0, 1.0), &mut || {
            calls += 1;
            if calls == 3 { Err("cancelled") } else { Ok(()) }
        });
        assert_eq!(result.err(), Some("cancelled"));
        assert_eq!(calls, 3);
    }
}
