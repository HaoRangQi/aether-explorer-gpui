//! 仅处理遮罩、网格插值和图像合成。参考模型只在回归测试中编译。
use aether_plugin_protocol::ipc::{SURFACE_AXIS, SURFACE_VALUES, SurfaceSpec};
#[cfg(test)]
#[path = "../../../../../examples/plugin-refraction/src/optics.rs"]
mod reference;
#[cfg(test)]
pub(crate) use reference::Vec2;
#[cfg(test)]
use reference::{Optics, body_gradient, rounded_sdf, smooth};
#[cfg(test)]
use std::f64::consts::PI;
use std::sync::Arc;

#[cfg(not(test))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Vec2 {
    pub x: f64,
    pub y: f64,
}
/// 返回有符号距离（外正内负）和向外单位法线。
#[cfg(not(test))]
pub(crate) fn rounded_sdf(p: Vec2, half: Vec2, radius: f64) -> (f64, Vec2) {
    let r = radius.clamp(0.0, half.x.min(half.y));
    let qx = p.x.abs() - (half.x - r);
    let qy = p.y.abs() - (half.y - r);
    let sign = |x: f64| if x >= 0.0 { 1.0 } else { -1.0 };
    if qx > 0.0 && qy > 0.0 {
        let len = qx.hypot(qy);
        (
            len - r,
            Vec2 {
                x: qx / len * sign(p.x),
                y: qy / len * sign(p.y),
            },
        )
    } else if qx > qy {
        (
            qx - r,
            Vec2 {
                x: sign(p.x),
                y: 0.0,
            },
        )
    } else {
        (
            qy - r,
            Vec2 {
                x: 0.0,
                y: sign(p.y),
            },
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Cover {
    pub scale: f64,
    pub crop_x: f64,
    pub crop_y: f64,
}
impl Cover {
    #[cfg(test)]
    pub fn validate(self) -> Result<(), &'static str> {
        if ![self.scale, self.crop_x, self.crop_y]
            .iter()
            .all(|v| v.is_finite())
            || self.scale <= 0.0
            || self.crop_x < 0.0
            || self.crop_y < 0.0
        {
            return Err("Invalid cover state");
        }
        Ok(())
    }
    pub fn new(sw: f64, sh: f64, vw: f64, vh: f64) -> Result<Self, &'static str> {
        if ![sw, sh, vw, vh].iter().all(|v| v.is_finite() && *v > 0.0) {
            return Err("Invalid cover size");
        }
        let scale = (vw / sw).max(vh / sh);
        Ok(Self {
            scale,
            crop_x: (sw * scale - vw) * 0.5,
            crop_y: (sh * scale - vh) * 0.5,
        })
    }
    pub fn source(self, x: f64, y: f64) -> Vec2 {
        Vec2 {
            x: (x + self.crop_x) / self.scale,
            y: (y + self.crop_y) / self.scale,
        }
    }
}

/// 输入为不透明、sRGB 编码 RGBA8。透明 PNG 在进入这里之前先合成到底布。
pub(crate) struct Image {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}
impl Image {
    pub fn validate(&self) -> Result<(), &'static str> {
        let n = self
            .width
            .checked_mul(self.height)
            .and_then(|n| n.checked_mul(4))
            .ok_or("Image size overflow")?;
        if self.width == 0 || self.height == 0 || self.rgba.len() != n {
            return Err("Invalid image length");
        }
        Ok(())
    }
    pub fn sample(&self, x: f64, y: f64, channel: usize) -> f64 {
        let x = x.clamp(0.0, (self.width - 1) as f64);
        let y = y.clamp(0.0, (self.height - 1) as f64);
        let x0 = x.floor() as usize;
        let y0 = y.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let fx = x - x0 as f64;
        let fy = y - y0 as f64;
        let at = |x: usize, y: usize| self.rgba[(y * self.width + x) * 4 + channel] as f64 / 255.0;
        let a = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
        let b = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
        a * (1.0 - fy) + b * fy
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Grade {
    pub tint: [f64; 3],
    pub alpha: f64,
    pub saturation: f64,
    pub brightness: f64,
    pub rim_light: f64,
}
impl Grade {
    #[cfg(test)]
    pub fn identity() -> Self {
        Self {
            tint: [0.0; 3],
            alpha: 0.0,
            saturation: 1.0,
            brightness: 1.0,
            rim_light: 0.0,
        }
    }
    pub fn validate(self) -> Result<(), &'static str> {
        if !self
            .tint
            .iter()
            .all(|x| x.is_finite() && (0.0..=1.0).contains(x))
            || ![self.alpha, self.saturation, self.brightness, self.rim_light]
                .iter()
                .all(|x| x.is_finite())
            || !(0.0..=1.0).contains(&self.alpha)
            || !(0.0..=3.0).contains(&self.saturation)
            || !(0.0..=2.0).contains(&self.brightness)
            || !(0.0..=1.0).contains(&self.rim_light)
        {
            return Err("Invalid glass grade");
        }
        Ok(())
    }
}

/// 输出像素中心采样：窗口逻辑坐标 -> cover -> 原图像素中心坐标（故减 0.5）。
#[cfg(test)]
pub(crate) fn render(
    source: &Image,
    cover: Cover,
    origin: Vec2,
    optics: Optics,
    scale: f64,
    grade: Grade,
) -> Result<Image, &'static str> {
    source.validate()?;
    grade.validate()?;
    optics.validate()?;
    cover.validate()?;
    if !scale.is_finite()
        || !(0.25..=3.0).contains(&scale)
        || ![origin.x, origin.y].iter().all(|x| x.is_finite())
    {
        return Err("Invalid output scale");
    }
    let w = (optics.width * scale).ceil() as usize;
    let h = (optics.height * scale).ceil() as usize;
    let len = w
        .checked_mul(h)
        .and_then(|n| n.checked_mul(4))
        .ok_or("Output size overflow")?;
    if len > 32 * 1024 * 1024 {
        return Err("Lens exceeds 32 MiB budget");
    }
    let mut out = Image {
        width: w,
        height: h,
        rgba: vec![0; len],
    };
    for py in 0..h {
        for px in 0..w {
            let x = (px as f64 + 0.5) / scale;
            let y = (py as f64 + 0.5) / scale;
            let half = Vec2 {
                x: optics.width * 0.5,
                y: optics.height * 0.5,
            };
            let (sd, n) = rounded_sdf(
                Vec2 {
                    x: x - half.x,
                    y: y - half.y,
                },
                half,
                optics.radius,
            );
            let coverage = (0.5 - sd * scale).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                continue;
            }
            let delta = optics.offset(x, y);
            let mut c = [0.0; 3];
            for ch in 0..3 {
                let k = [1.0 + optics.dispersion, 1.0, 1.0 - optics.dispersion][ch];
                let q = cover.source(origin.x + x + delta.x * k, origin.y + y + delta.y * k);
                c[ch] = source.sample(q.x - 0.5, q.y - 0.5, ch);
            }
            let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
            let angle = -135.0 * PI / 180.0;
            let facing = (n.x * angle.cos() + n.y * angle.sin()).max(0.0).powf(1.6);
            let light = (-((-sd - 0.8) / 0.9).powi(2)).exp() * facing * grade.rim_light;
            let i = (py * w + px) * 4;
            for (ch, channel) in c.iter().enumerate() {
                let graded =
                    ((l + (channel - l) * grade.saturation) * grade.brightness).clamp(0.0, 1.0);
                let tinted = graded * (1.0 - grade.alpha) + grade.tint[ch] * grade.alpha;
                // 输出 straight alpha，GPUI 接线必须另外验证边界像素的合成约定。
                out.rgba[i + ch] =
                    ((tinted + (1.0 - tinted) * light).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            out.rgba[i + 3] = (coverage * 255.0).round() as u8;
        }
    }
    Ok(out)
}

pub(crate) const MAX_SLOT_SAMPLES: usize = 1_000_000;

type FieldKey = SurfaceSpec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FieldSpec {
    key: FieldKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FieldAllocation {
    pub samples: usize,
    pub field_bytes: usize,
    pub rgba_bytes: usize,
}

impl FieldSpec {
    /// 尺寸先落到 1/scale 网格；其余参数用百万分之一单位构成整数键。
    /// origin、dispersion 和 grade 只影响采样/调色，不属于几何缓存键。
    pub fn new(
        width: f64,
        height: f64,
        radius: f64,
        range: f64,
        scale: f64,
    ) -> Result<Self, &'static str> {
        if ![width, height, radius, range, scale]
            .iter()
            .all(|v| v.is_finite())
            || width < 2.0
            || height < 2.0
            || radius < 0.0
            || !(0.0..=1.0).contains(&range)
            || !(0.5..=2.0).contains(&scale)
        {
            return Err("Invalid field specification");
        }
        let scale_units = (scale * 1_000_000.0).round() as u32;
        let scale = scale_units as f64 / 1_000_000.0;
        let (w, h) = ((width * scale).round(), (height * scale).round());
        if !w.is_finite() || !h.is_finite() || w > u32::MAX as f64 || h > u32::MAX as f64 {
            return Err("Field size overflow");
        }
        let short = w.min(h) / scale;
        let spec = Self {
            key: FieldKey {
                width: w as u32,
                height: h as u32,
                radius: (radius.min(short * 0.5) * 1_000_000.0).round() as u32,
                range: (range * 1_000_000.0).round() as u32,
                scale: scale_units,
            },
        };
        spec.allocation()?;
        if short < 2.0 {
            return Err("Quantized lens is too small");
        }
        Ok(spec)
    }
    pub fn key(self) -> FieldKey {
        self.key
    }
    pub fn scale(self) -> f64 {
        self.key.scale as f64 / 1_000_000.0
    }
    pub fn logical_size(self) -> Vec2 {
        let size = |pixels: u32| {
            let logical = pixels as f64 / self.scale();
            // 参考 renderer 用 ceil；避免除乘往返的 1 ulp 让它多出一行。
            if (logical * self.scale()).ceil() > pixels as f64 {
                logical.next_down()
            } else {
                logical
            }
        };
        Vec2 {
            x: size(self.key.width),
            y: size(self.key.height),
        }
    }
    #[cfg(test)]
    pub fn optics(self, dispersion: f64) -> Result<Optics, &'static str> {
        let size = self.logical_size();
        Optics::new(
            size.x,
            size.y,
            self.key.radius as f64 / 1_000_000.0,
            self.key.range as f64 / 1_000_000.0,
            dispersion,
        )
    }
    pub fn allocation(self) -> Result<FieldAllocation, &'static str> {
        let samples = (self.key.width as usize)
            .checked_mul(self.key.height as usize)
            .ok_or("Field size overflow")?;
        let field_bytes = samples
            .checked_mul(std::mem::size_of::<FieldPixel>())
            .ok_or("Field size overflow")?;
        let rgba_bytes = samples.checked_mul(4).ok_or("Field size overflow")?;
        if samples == 0 || samples > MAX_SLOT_SAMPLES {
            return Err("Lens exceeds sample budget");
        }
        Ok(FieldAllocation {
            samples,
            field_bytes,
            rgba_bytes,
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FieldPixel {
    pub dx: f32,
    pub dy: f32,
    pub coverage: f32,
    pub light: f32,
}

pub(crate) struct GeometryField {
    spec: FieldSpec,
    pixels: Vec<FieldPixel>,
}
impl GeometryField {
    #[cfg(test)]
    pub(super) fn interpolation_error(&self, reference: &Self) -> (f32, f32, f32) {
        let mut distances = Vec::new();
        let mut light = 0.;
        for (a, b) in self.pixels.iter().zip(&reference.pixels) {
            assert_eq!(a.coverage, b.coverage);
            if a.coverage >= 0.5 {
                distances.push((a.dx - b.dx).hypot(a.dy - b.dy));
                light += (a.light - b.light).abs();
            }
        }
        distances.sort_unstable_by(f32::total_cmp);
        let n = distances.len();
        (
            distances.iter().sum::<f32>() / n as f32,
            distances[n * 99 / 100],
            light / n as f32,
        )
    }
    #[cfg(test)]
    pub fn spec(&self) -> FieldSpec {
        self.spec
    }
    pub fn coverage(&self, pixel: usize) -> f32 {
        self.pixels[pixel].coverage
    }
    pub fn capacity_bytes(&self) -> usize {
        self.pixels
            .capacity()
            .checked_mul(std::mem::size_of::<FieldPixel>())
            .expect("Validated field capacity")
    }
}

#[cfg(test)]
pub(crate) fn build_field_with_check(
    spec: FieldSpec,
    check: &mut impl FnMut() -> Result<(), &'static str>,
) -> Result<Arc<GeometryField>, &'static str> {
    let allocation = spec.allocation()?;
    check()?;
    let optics = spec.optics(0.0)?;
    let half = Vec2 {
        x: optics.width * 0.5,
        y: optics.height * 0.5,
    };
    let angle = -135.0 * PI / 180.0;
    let mut pixels = vec![FieldPixel::default(); allocation.samples];
    for py in 0..spec.key.height as usize {
        if py % 16 == 0 {
            check()?;
        }
        for px in 0..spec.key.width as usize {
            let x = (px as f64 + 0.5) / spec.scale();
            let y = (py as f64 + 0.5) / spec.scale();
            let (sd, normal) = rounded_sdf(
                Vec2 {
                    x: x - half.x,
                    y: y - half.y,
                },
                half,
                optics.radius,
            );
            let coverage = (0.5 - sd * spec.scale()).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                continue;
            }
            let delta = optics.offset(x, y);
            let facing = (normal.x * angle.cos() + normal.y * angle.sin())
                .max(0.0)
                .powf(1.6);
            let light = (-((-sd - 0.8) / 0.9).powi(2)).exp() * facing;
            pixels[py * spec.key.width as usize + px] = FieldPixel {
                dx: delta.x as f32,
                dy: delta.y as f32,
                coverage: coverage as f32,
                light: light as f32,
            };
        }
    }
    check()?;
    Ok(Arc::new(GeometryField { spec, pixels }))
}

/// 窗口持有遮罩，插件节点只影响取样位置与明暗。按行递增查找，避免按像素分配。
pub(super) fn interpolate_field(
    spec: FieldSpec,
    values: &[i16],
    check: &mut impl FnMut() -> Result<(), &'static str>,
) -> Result<Arc<GeometryField>, &'static str> {
    if values.len() != SURFACE_VALUES {
        return Err("Invalid surface grid");
    }
    let size = spec.logical_size();
    let half = Vec2 {
        x: size.x * 0.5,
        y: size.y * 0.5,
    };
    let radius = f64::from(spec.key.radius) / 1e6;
    let xs = spec.key.axis(spec.key.width);
    let ys = spec.key.axis(spec.key.height);
    let locate = |axis: &[f64; SURFACE_AXIS], index: &mut usize, pos: f64| {
        while *index < SURFACE_AXIS - 2 && axis[*index + 1] < pos {
            *index += 1;
        }
        let width = axis[*index + 1] - axis[*index];
        if width > 0.0 {
            ((pos - axis[*index]) / width).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    };
    let mut pixels = Vec::with_capacity(spec.allocation()?.samples);
    let mut iy = 0;
    for py in 0..spec.key.height {
        if py % 16 == 0 {
            check()?;
        }
        let y = (f64::from(py) + 0.5) / spec.scale();
        let v = locate(&ys, &mut iy, y);
        let mut ix = 0;
        for px in 0..spec.key.width {
            let x = (f64::from(px) + 0.5) / spec.scale();
            let u = locate(&xs, &mut ix, x);
            let (sd, _) = rounded_sdf(
                Vec2 {
                    x: x - half.x,
                    y: y - half.y,
                },
                half,
                radius,
            );
            let base = (iy * SURFACE_AXIS + ix) * 3;
            let channel = |k: usize| {
                let row =
                    |i: usize| f32::from(values[i]) * (1.0 - u) + f32::from(values[i + 3]) * u;
                row(base + k) * (1.0 - v) + row(base + k + SURFACE_AXIS * 3) * v
            };
            pixels.push(FieldPixel {
                dx: channel(0) / 256.,
                dy: channel(1) / 256.,
                light: channel(2) / 32767.,
                coverage: (0.5 - sd * spec.scale()).clamp(0.0, 1.0) as f32,
            });
        }
    }
    check()?;
    Ok(Arc::new(GeometryField { spec, pixels }))
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SampleMap {
    x_scale: f64,
    y_scale: f64,
    x_offset: f64,
    y_offset: f64,
}
impl SampleMap {
    #[cfg(test)]
    pub fn cover(cover: Cover) -> Result<Self, &'static str> {
        cover.validate()?;
        Self::new(
            1.0 / cover.scale,
            1.0 / cover.scale,
            cover.crop_x / cover.scale - 0.5,
            cover.crop_y / cover.scale - 0.5,
        )
    }
    /// B 的完整纹理映射到逻辑 viewport，两个轴使用 ceil 后的有效比例。
    pub fn viewport(source: &Image, width: f64, height: f64) -> Result<Self, &'static str> {
        source.validate()?;
        if ![width, height].iter().all(|v| v.is_finite() && *v > 0.0) {
            return Err("Invalid sampling viewport");
        }
        Self::new(
            source.width as f64 / width,
            source.height as f64 / height,
            -0.5,
            -0.5,
        )
    }
    fn new(x_scale: f64, y_scale: f64, x_offset: f64, y_offset: f64) -> Result<Self, &'static str> {
        if ![x_scale, y_scale, x_offset, y_offset]
            .iter()
            .all(|v| v.is_finite())
            || x_scale <= 0.0
            || y_scale <= 0.0
        {
            return Err("Invalid sample map");
        }
        Ok(Self {
            x_scale,
            y_scale,
            x_offset,
            y_offset,
        })
    }
    pub fn sample(self, source: &Image, x: f64, y: f64, channel: usize) -> f64 {
        source.sample(
            x * self.x_scale + self.x_offset,
            y * self.y_scale + self.y_offset,
            channel,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LensBounds {
    pub origin: Vec2,
    pub size: Vec2,
}

/// 数值 oracle 使用 canonical 几何；产品路径应显式传真实 LensBounds。
#[cfg(test)]
pub(crate) fn render_from_field_with_check(
    source: &Image,
    mapping: SampleMap,
    origin: Vec2,
    field: &GeometryField,
    dispersion: f64,
    grade: Grade,
    check: &mut impl FnMut() -> Result<(), &'static str>,
) -> Result<Image, &'static str> {
    render_from_field_at_bounds_with_check(
        source,
        mapping,
        LensBounds {
            origin,
            size: field.spec.logical_size(),
        },
        field,
        dispersion,
        grade,
        check,
    )
}

#[cfg(test)]
pub(crate) fn render_from_field_at_bounds_with_check(
    source: &Image,
    mapping: SampleMap,
    bounds: LensBounds,
    field: &GeometryField,
    dispersion: f64,
    grade: Grade,
    check: &mut impl FnMut() -> Result<(), &'static str>,
) -> Result<Image, &'static str> {
    render_field_rows(
        (source, mapping),
        bounds,
        field,
        dispersion,
        grade,
        check,
        |_, _| true,
    )?
    .ok_or("Unexpected lens rejection")
}

/// 只有所有行都通过才交付整张图；提前淘汰的档位不再采样后续行。
pub(super) fn render_field_rows(
    (source, mapping): (&Image, SampleMap),
    bounds: LensBounds,
    field: &GeometryField,
    dispersion: f64,
    grade: Grade,
    check: &mut impl FnMut() -> Result<(), &'static str>,
    mut accept_row: impl FnMut(&mut Image, usize) -> bool,
) -> Result<Option<Image>, &'static str> {
    source.validate()?;
    grade.validate()?;
    if ![
        bounds.origin.x,
        bounds.origin.y,
        bounds.size.x,
        bounds.size.y,
        dispersion,
    ]
    .iter()
    .all(|v| v.is_finite())
        || bounds.size.x <= 0.0
        || bounds.size.y <= 0.0
        || !(0.0..=0.15).contains(&dispersion)
    {
        return Err("Invalid field sampling parameters");
    }
    let allocation = field.spec.allocation()?;
    let canonical = field.spec.logical_size();
    let stretch = Vec2 {
        x: bounds.size.x / canonical.x,
        y: bounds.size.y / canonical.y,
    };
    if ![stretch.x, stretch.y].iter().all(|v| v.is_finite()) {
        return Err("Invalid field bounds stretch");
    }
    check()?;
    let w = field.spec.key.width as usize;
    let h = field.spec.key.height as usize;
    let mut out = Image {
        width: w,
        height: h,
        rgba: vec![0; allocation.rgba_bytes],
    };
    for py in 0..h {
        if py % 16 == 0 {
            check()?;
        }
        for px in 0..w {
            let pixel = field.pixels[py * w + px];
            if pixel.coverage <= 0.0 {
                continue;
            }
            let x = bounds.origin.x + (px as f64 + 0.5) / w as f64 * bounds.size.x;
            let y = bounds.origin.y + (py as f64 + 0.5) / h as f64 * bounds.size.y;
            let mut c = [0.0; 3];
            for ch in 0..3 {
                let k = [1.0 + dispersion, 1.0, 1.0 - dispersion][ch];
                c[ch] = mapping.sample(
                    source,
                    x + pixel.dx as f64 * k * stretch.x,
                    y + pixel.dy as f64 * k * stretch.y,
                    ch,
                );
            }
            let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
            let light = pixel.light as f64 * grade.rim_light;
            let i = (py * w + px) * 4;
            for (ch, channel) in c.iter().enumerate() {
                let graded =
                    ((l + (channel - l) * grade.saturation) * grade.brightness).clamp(0.0, 1.0);
                let tinted = graded * (1.0 - grade.alpha) + grade.tint[ch] * grade.alpha;
                out.rgba[i + ch] =
                    ((tinted + (1.0 - tinted) * light).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            out.rgba[i + 3] = (pixel.coverage as f64 * 255.0).round() as u8;
        }
        if !accept_row(&mut out, py) {
            check()?;
            return Ok(None);
        }
    }
    check()?;
    Ok(Some(out))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FieldCacheStats {
    pub hits: u64,
    pub builds: u64,
}

#[derive(Clone, Default)]
pub(crate) struct FieldCache {
    slots: [Option<Arc<GeometryField>>; super::MAX_SLOTS],
    stats: FieldCacheStats,
}
impl FieldCache {
    /// 无分配的准入估算；replacement 构建期间旧 Arc 的 ticket 仍由调用者持有。
    pub fn allocation_for(
        &self,
        slot: usize,
        spec: FieldSpec,
    ) -> Result<Option<FieldAllocation>, &'static str> {
        let current = self.slots.get(slot).ok_or("Invalid glass slot")?;
        if current.as_ref().is_some_and(|field| field.spec == spec) {
            return Ok(None);
        }
        let allocation = spec.allocation()?;
        let mut samples = allocation.samples;
        for (index, field) in self.slots.iter().enumerate() {
            if index != slot
                && let Some(field) = field
            {
                samples = samples
                    .checked_add(field.spec.allocation()?.samples)
                    .ok_or("Field cache size overflow")?;
            }
        }
        if samples > MAX_SLOT_SAMPLES {
            return Err("Glass slots exceed combined sample budget");
        }
        Ok(Some(allocation))
    }
    pub fn get(&mut self, slot: usize, spec: FieldSpec) -> Option<Arc<GeometryField>> {
        let field = self.slots.get(slot)?.as_ref()?;
        if field.spec != spec {
            return None;
        }
        self.stats.hits += 1;
        Some(field.clone())
    }
    pub fn insert(&mut self, slot: usize, field: Arc<GeometryField>) -> Result<(), &'static str> {
        self.allocation_for(slot, field.spec)?;
        self.slots[slot] = Some(field);
        self.stats.builds += 1;
        Ok(())
    }
    #[cfg(test)]
    pub fn remove(&mut self, slot: usize) -> Option<Arc<GeometryField>> {
        self.slots.get_mut(slot)?.take()
    }
    #[cfg(test)]
    pub fn clear(&mut self) {
        self.slots = Default::default();
    }
    #[cfg(test)]
    pub fn stats(&self) -> FieldCacheStats {
        self.stats
    }
    #[cfg(test)]
    pub fn capacity_bytes(&self) -> usize {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(index, field)| {
                let field = field.as_ref()?;
                (!self.slots[..index]
                    .iter()
                    .flatten()
                    .any(|old| Arc::ptr_eq(old, field)))
                .then(|| field.capacity_bytes())
            })
            .sum()
    }
}

fn linear_channel(x: f64) -> f64 {
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance([r, g, b]: [f64; 3]) -> f64 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

pub(crate) fn relative_luminance(rgb: [f64; 3]) -> f64 {
    luminance(rgb.map(linear_channel))
}

// 纹理的实色像素只有 256 种通道值。复用与浮点路径完全相同的转换，不量化混合色。
pub(super) fn pixel_luminance(rgb: [u8; 3]) -> f64 {
    static LINEAR: std::sync::LazyLock<[f64; 256]> =
        std::sync::LazyLock::new(|| std::array::from_fn(|x| linear_channel(x as f64 / 255.)));
    let table = &*LINEAR;
    luminance(rgb.map(|v| table[usize::from(v)]))
}

pub(super) fn luminance_contrast(a: f64, b: f64) -> f64 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub(crate) fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    luminance_contrast(relative_luminance(a), relative_luminance(b))
}
pub(crate) fn rgba_to_bgra(bytes: &mut [u8]) {
    for p in bytes.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
    }
}

#[cfg(test)]
mod extended_tests {
    use super::*;

    #[test]
    fn pixel_luminance_matches_float_for_every_channel_level() {
        for value in 0..=u8::MAX {
            let rgb = [value, 255 - value, value.rotate_left(3)];
            assert_eq!(
                pixel_luminance(rgb),
                relative_luminance(rgb.map(|v| f64::from(v) / 255.))
            );
        }
    }

    #[derive(Clone, Copy, Debug)]
    enum Fixture {
        Solid,
        Checker,
        Diagonal,
        Grayscale,
        ColorStripes,
    }

    fn fixture(kind: Fixture, width: usize, height: usize) -> Image {
        let mut rgba = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            for x in 0..width {
                let rgb = match kind {
                    Fixture::Solid => [17, 83, 211],
                    Fixture::Checker => {
                        if (x / 8 + y / 8) % 2 == 0 {
                            [32, 96, 192]
                        } else {
                            [240, 176, 64]
                        }
                    }
                    Fixture::Diagonal => [if (x + 2 * y) % 31 < 3 { 20 } else { 235 }; 3],
                    Fixture::Grayscale => [(x * 255 / (width - 1)) as u8; 3],
                    Fixture::ColorStripes => [
                        [255, 0, 0],
                        [0, 255, 0],
                        [0, 0, 255],
                        [255, 255, 0],
                        [0, 255, 255],
                        [255, 0, 255],
                    ][x % 6],
                };
                rgba.extend_from_slice(&rgb);
                rgba.push(255);
            }
        }
        Image {
            width,
            height,
            rgba,
        }
    }

    fn pixel(image: &Image, x: usize, y: usize) -> [u8; 4] {
        let i = (y * image.width + x) * 4;
        image.rgba[i..i + 4].try_into().unwrap()
    }

    fn render_fixture(kind: Fixture, optics: Optics, scale: f64) -> Image {
        render(
            &fixture(kind, 240, 160),
            Cover::new(240.0, 160.0, 240.0, 160.0).unwrap(),
            Vec2 { x: 20.0, y: 10.0 },
            optics,
            scale,
            Grade::identity(),
        )
        .unwrap()
    }

    #[test]
    fn field_renderer_matches_f64_oracle_within_one_byte() {
        assert_eq!(std::mem::size_of::<FieldPixel>(), 16);
        let mut max_difference = 0;
        let mut compared_bytes = 0;
        for kind in [
            Fixture::Solid,
            Fixture::Checker,
            Fixture::Diagonal,
            Fixture::Grayscale,
            Fixture::ColorStripes,
        ] {
            let source = fixture(kind, 240, 160);
            let cover = Cover::new(240.0, 160.0, 173.3, 137.7).unwrap();
            let mapping = SampleMap::cover(cover).unwrap();
            for range in [0.0, 0.6, 1.0] {
                for radius in [0.0, 14.0, 40.0] {
                    for scale in [0.5, 1.0, 1.5, 2.0] {
                        let spec = FieldSpec::new(120.0, 80.0, radius, range, scale).unwrap();
                        let field = build_field_with_check(spec, &mut || Ok(())).unwrap();
                        let allocation = spec.allocation().unwrap();
                        assert_eq!(allocation.field_bytes, field.capacity_bytes());
                        for dispersion in [0.0, 0.15] {
                            for grade in [
                                Grade::identity(),
                                Grade {
                                    tint: [0.3, 0.6, 0.7],
                                    alpha: 0.23,
                                    saturation: 1.1,
                                    brightness: 0.92,
                                    rim_light: 0.18,
                                },
                            ] {
                                let origin = Vec2 {
                                    x: 13.375,
                                    y: 7.125,
                                };
                                let expected = render(
                                    &source,
                                    cover,
                                    origin,
                                    spec.optics(dispersion).unwrap(),
                                    spec.scale(),
                                    grade,
                                )
                                .unwrap();
                                let actual = render_from_field_with_check(
                                    &source,
                                    mapping,
                                    origin,
                                    &field,
                                    dispersion,
                                    grade,
                                    &mut || Ok(()),
                                )
                                .unwrap();
                                assert_eq!(
                                    (actual.width, actual.height),
                                    (expected.width, expected.height)
                                );
                                for (a, b) in actual.rgba.iter().zip(&expected.rgba) {
                                    max_difference = max_difference.max(a.abs_diff(*b));
                                    assert!(
                                        a.abs_diff(*b) <= 1,
                                        "{kind:?}, range={range}, radius={radius}, scale={scale}, actual={a}, expected={b}"
                                    );
                                    compared_bytes += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        eprintln!(
            "field comparison: max_byte_difference={max_difference}, compared_bytes={compared_bytes}"
        );
    }

    #[test]
    fn field_cache_reuses_only_three_current_geometries_and_observes_hits() {
        let mut cache = FieldCache::default();
        let spec = FieldSpec::new(120.0, 80.0, 14.0, 0.6, 1.5).unwrap();
        assert!(cache.allocation_for(0, spec).unwrap().is_some());
        let field = build_field_with_check(spec, &mut || Ok(())).unwrap();
        cache.insert(0, field.clone()).unwrap();
        assert_eq!(cache.allocation_for(0, spec).unwrap(), None);
        let source = fixture(Fixture::Checker, 240, 160);
        let mapping = SampleMap::cover(Cover::new(240.0, 160.0, 240.0, 160.0).unwrap()).unwrap();
        for (origin, grade) in [
            (Vec2 { x: 0.25, y: 1.75 }, Grade::identity()),
            (
                Vec2 {
                    x: 20.375,
                    y: 5.125,
                },
                Grade {
                    alpha: 0.8,
                    ..Grade::identity()
                },
            ),
        ] {
            let hit = cache.get(0, spec).unwrap();
            assert!(Arc::ptr_eq(&field, &hit));
            render_from_field_with_check(&source, mapping, origin, &hit, 0.03, grade, &mut || {
                Ok(())
            })
            .unwrap();
        }
        for changed in [
            FieldSpec::new(121.0, 80.0, 14.0, 0.6, 1.5).unwrap(),
            FieldSpec::new(120.0, 80.0, 14.0, 1.0, 1.5).unwrap(),
            FieldSpec::new(120.0, 80.0, 18.0, 0.6, 1.5).unwrap(),
            FieldSpec::new(120.0, 80.0, 14.0, 0.6, 2.0).unwrap(),
        ] {
            assert!(cache.get(0, changed).is_none());
        }
        for slot in 0..3 {
            let current = FieldSpec::new(122.0 + slot as f64, 80.0, 14.0, 0.6, 1.5).unwrap();
            cache
                .insert(
                    slot,
                    build_field_with_check(current, &mut || Ok(())).unwrap(),
                )
                .unwrap();
        }
        assert_eq!(cache.stats(), FieldCacheStats { hits: 2, builds: 4 });
        assert!(cache.capacity_bytes() < 3 * 124 * 80 * 3 * 16);
        let before = cache.capacity_bytes();
        let removed = cache.remove(0).unwrap();
        assert_eq!(cache.capacity_bytes(), before - removed.capacity_bytes());
        assert!(cache.get(0, removed.spec()).is_none());
        assert!(cache.remove(3).is_none());
        cache.clear();
        assert_eq!(cache.capacity_bytes(), 0);
        assert!(cache.get(0, spec).is_none());
    }

    #[test]
    fn field_allocation_accepts_the_public_surface_sample_limit() {
        for (size, scale) in [(1000.0, 1.0), (2000.0, 0.5)] {
            let spec = FieldSpec::new(size, size, 0.0, 0.6, scale)
                .expect("the public surface limit is inclusive");
            assert!(spec.key().valid());
            assert_eq!(spec.allocation().unwrap().samples, MAX_SLOT_SAMPLES);
        }
        assert!(FieldSpec::new(1000.0, 1001.0, 0.0, 0.6, 1.0).is_err());
    }

    #[test]
    fn field_budget_quantization_and_cancel_checks_precede_allocation() {
        for (w, h, r, range, scale) in [
            (1000.0, 1001.0, 0.0, 0.6, 1.0),
            (f64::MAX, 2.0, 0.0, 0.6, 1.0),
            (2.0, 2.0, 0.0, 0.6, 0.49),
            (2.0, 2.0, 0.0, 1.01, 1.0),
            (2.0, 2.0, f64::NAN, 0.6, 1.0),
        ] {
            assert!(FieldSpec::new(w, h, r, range, scale).is_err());
        }
        let spec = FieldSpec::new(10.01, 20.01, 2.0, 0.6, 1.5).unwrap();
        assert_eq!(
            spec.key(),
            FieldSpec::new(10.02, 20.02, 2.0, 0.6, 1.5).unwrap().key()
        );
        assert_eq!(spec.allocation().unwrap().samples, 15 * 30);
        assert_eq!(
            build_field_with_check(spec, &mut || Err("deadline")).err(),
            Some("deadline")
        );
        let mut calls = 0;
        let spec = FieldSpec::new(8.0, 80.0, 2.0, 0.6, 1.0).unwrap();
        assert_eq!(
            build_field_with_check(spec, &mut || {
                calls += 1;
                if calls == 3 { Err("cancelled") } else { Ok(()) }
            })
            .err(),
            Some("cancelled")
        );
        assert_eq!(calls, 3);
        let mut cache = FieldCache::default();
        let large = FieldSpec::new(600.0, 1000.0, 14.0, 0.6, 1.0).unwrap();
        cache
            .insert(0, build_field_with_check(large, &mut || Ok(())).unwrap())
            .unwrap();
        let remaining = FieldSpec::new(400.0, 1000.0, 14.0, 0.6, 1.0).unwrap();
        assert_eq!(
            cache.allocation_for(1, remaining).unwrap().unwrap().samples,
            400_000
        );
        assert!(cache.allocation_for(1, large).is_err());
        assert!(cache.allocation_for(super::super::MAX_SLOTS, spec).is_err());
    }

    #[test]
    fn field_renderer_validates_inputs_and_obeys_shared_cancel_check() {
        let source = fixture(Fixture::Checker, 24, 40);
        let mapping = SampleMap::viewport(&source, 24.3, 40.7).unwrap();
        assert!(SampleMap::viewport(&source, f64::NAN, 1.0).is_err());
        assert!(SampleMap::viewport(&source, 1.0, 0.0).is_err());
        assert!(
            SampleMap::cover(Cover {
                scale: 0.0,
                crop_x: 0.0,
                crop_y: 0.0
            })
            .is_err()
        );
        let spec = FieldSpec::new(8.0, 40.0, 2.0, 0.6, 1.0).unwrap();
        let field = build_field_with_check(spec, &mut || Ok(())).unwrap();
        let origin = Vec2 { x: 0.375, y: 1.125 };
        for (point, dispersion, grade) in [
            (
                Vec2 {
                    x: f64::INFINITY,
                    y: 0.0,
                },
                0.0,
                Grade::identity(),
            ),
            (origin, f64::NAN, Grade::identity()),
            (origin, 0.151, Grade::identity()),
            (
                origin,
                0.0,
                Grade {
                    alpha: f64::NAN,
                    ..Grade::identity()
                },
            ),
        ] {
            assert!(
                render_from_field_with_check(
                    &source,
                    mapping,
                    point,
                    &field,
                    dispersion,
                    grade,
                    &mut || Ok(())
                )
                .is_err()
            );
        }
        let mut invalid_checks = 0;
        for size in [
            Vec2 {
                x: f64::NAN,
                y: 40.0,
            },
            Vec2 {
                x: 8.0,
                y: f64::INFINITY,
            },
            Vec2 { x: 0.0, y: 40.0 },
            Vec2 { x: 8.0, y: -1.0 },
        ] {
            assert_eq!(
                render_from_field_at_bounds_with_check(
                    &source,
                    mapping,
                    LensBounds { origin, size },
                    &field,
                    0.03,
                    Grade::identity(),
                    &mut || {
                        invalid_checks += 1;
                        Ok(())
                    }
                )
                .err(),
                Some("Invalid field sampling parameters")
            );
        }
        assert_eq!(invalid_checks, 0);
        let mut checks = 0;
        assert_eq!(
            render_from_field_with_check(
                &source,
                mapping,
                origin,
                &field,
                0.03,
                Grade::identity(),
                &mut || {
                    checks += 1;
                    if checks == 3 { Err("deadline") } else { Ok(()) }
                }
            )
            .err(),
            Some("deadline")
        );
        assert_eq!(checks, 3);
        assert!(
            render_from_field_with_check(
                &Image {
                    width: 2,
                    height: 2,
                    rgba: vec![]
                },
                mapping,
                origin,
                &field,
                0.03,
                Grade::identity(),
                &mut || Ok(())
            )
            .is_err()
        );
    }

    #[test]
    fn field_at_actual_bounds_matches_f64_positions_and_displacements() {
        let source = fixture(Fixture::ColorStripes, 61, 49);
        let mapping = SampleMap::viewport(&source, 41.3, 37.7).unwrap();
        let origin = Vec2 { x: 3.375, y: 1.125 };
        let mut max_difference = 0;
        let mut compared_bytes = 0;
        for size in [Vec2 { x: 13.37, y: 9.13 }, Vec2 { x: 8.17, y: 19.31 }] {
            for scale in [0.73, 1.5, 2.0] {
                let spec = FieldSpec::new(size.x, size.y, 2.0, 0.6, scale).unwrap();
                let field = build_field_with_check(spec, &mut || Ok(())).unwrap();
                let optics = spec.optics(0.03).unwrap();
                let actual = render_from_field_at_bounds_with_check(
                    &source,
                    mapping,
                    LensBounds { origin, size },
                    &field,
                    0.03,
                    Grade::identity(),
                    &mut || Ok(()),
                )
                .unwrap();
                for py in 0..actual.height {
                    for px in 0..actual.width {
                        let index = (py * actual.width + px) * 4;
                        if actual.rgba[index + 3] == 0 {
                            continue;
                        }
                        let offset = optics.offset(
                            (px as f64 + 0.5) / spec.scale(),
                            (py as f64 + 0.5) / spec.scale(),
                        );
                        for ch in 0..3 {
                            let factor = [1.03, 1.0, 0.97][ch];
                            let x = origin.x
                                + (px as f64 + 0.5) / actual.width as f64 * size.x
                                + offset.x * factor * size.x / optics.width;
                            let y = origin.y
                                + (py as f64 + 0.5) / actual.height as f64 * size.y
                                + offset.y * factor * size.y / optics.height;
                            let expected =
                                (mapping.sample(&source, x, y, ch) * 255.0).round() as u8;
                            let difference = actual.rgba[index + ch].abs_diff(expected);
                            max_difference = max_difference.max(difference);
                            assert!(
                                difference <= 1,
                                "scale={scale}, size={size:?}, pixel=({px},{py}), channel={ch}"
                            );
                            compared_bytes += 1;
                        }
                    }
                }
            }
        }
        eprintln!(
            "actual bounds comparison: max_byte_difference={max_difference}, compared_bytes={compared_bytes}"
        );
    }

    #[test]
    fn field_fractional_scale_canonical_size_keeps_the_oracle_raster_dimensions() {
        let source = fixture(Fixture::ColorStripes, 61, 49);
        let cover = Cover::new(61.0, 49.0, 41.3, 37.7).unwrap();
        for (w, h) in [(13.37, 9.13), (120.3, 80.2), (30.1, 20.7)] {
            for scale in [0.73, 1.333333, 1.314159, 1.999999] {
                let spec = FieldSpec::new(w, h, 2.0, 0.6, scale).unwrap();
                let field = build_field_with_check(spec, &mut || Ok(())).unwrap();
                let origin = Vec2 { x: 3.375, y: 1.125 };
                let expected = render(
                    &source,
                    cover,
                    origin,
                    spec.optics(0.03).unwrap(),
                    spec.scale(),
                    Grade::identity(),
                )
                .unwrap();
                let actual = render_from_field_with_check(
                    &source,
                    SampleMap::cover(cover).unwrap(),
                    origin,
                    &field,
                    0.03,
                    Grade::identity(),
                    &mut || Ok(()),
                )
                .unwrap();
                assert_eq!(
                    (actual.width, actual.height),
                    (expected.width, expected.height),
                    "scale={scale}, size={w}x{h}"
                );
                assert!(
                    actual
                        .rgba
                        .iter()
                        .zip(&expected.rgba)
                        .all(|(a, b)| a.abs_diff(*b) <= 1)
                );
            }
        }
    }

    #[test]
    fn field_cache_counts_shared_arc_capacity_once() {
        let spec = FieldSpec::new(8.0, 8.0, 2.0, 0.6, 1.0).unwrap();
        let field = build_field_with_check(spec, &mut || Ok(())).unwrap();
        let mut cache = FieldCache::default();
        cache.insert(0, field.clone()).unwrap();
        cache.insert(1, field.clone()).unwrap();
        assert_eq!(cache.capacity_bytes(), field.capacity_bytes());
        cache.remove(0);
        assert_eq!(cache.capacity_bytes(), field.capacity_bytes());
    }

    #[test]
    fn range_dpi_radius_matrix_keeps_inward_bounded_offsets_and_monotone_coverage() {
        for range in [0.0, 0.6, 1.0] {
            for radius in [0.0, 14.0, 40.0] {
                let optics = Optics::new(120.0, 80.0, radius, range, 0.15).unwrap();
                let center = optics.offset(60.0, 40.0).len();
                if range == 0.0 {
                    assert_eq!(center, 0.0);
                } else {
                    assert!(center > 0.1, "range={range}, radius={radius}");
                }
                for (x, y, inward) in [
                    (0.5, 40.0, Vec2 { x: 1.0, y: 0.0 }),
                    (119.5, 40.0, Vec2 { x: -1.0, y: 0.0 }),
                    (60.0, 0.5, Vec2 { x: 0.0, y: 1.0 }),
                    (60.0, 79.5, Vec2 { x: 0.0, y: -1.0 }),
                ] {
                    let delta = optics.offset(x, y);
                    assert!(delta.x * inward.x + delta.y * inward.y > 0.0);
                }
                for y in (0..=80).step_by(2) {
                    for x in (0..=120).step_by(2) {
                        let delta = optics.offset(x as f64, y as f64);
                        assert!(delta.len().is_finite());
                        assert!(delta.len() <= 1.1 * optics.rim + 1e-8);
                    }
                }
                for scale in [1.0, 1.5, 2.0] {
                    let image = render_fixture(Fixture::Solid, optics, scale);
                    assert_eq!(image.width, (120.0 * scale) as usize);
                    assert_eq!(image.height, (80.0 * scale) as usize);
                    assert_eq!(pixel(&image, image.width / 2, image.height / 2)[3], 255);
                    let expected_corner = if radius == 0.0 { 255 } else { 0 };
                    for (x, y) in [
                        (0, 0),
                        (image.width - 1, 0),
                        (0, image.height - 1),
                        (image.width - 1, image.height - 1),
                    ] {
                        assert_eq!(pixel(&image, x, y)[3], expected_corner);
                    }
                    let edge = (0..=image.width / 2)
                        .map(|x| pixel(&image, x, 0)[3])
                        .collect::<Vec<_>>();
                    assert!(edge.windows(2).all(|pair| pair[0] <= pair[1]));
                    if radius > 0.0 {
                        assert!(edge.iter().any(|&alpha| alpha > 0 && alpha < 255));
                    }
                    for p in image.rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 0) {
                        assert_eq!(&p[..3], &[17, 83, 211], "straight coverage");
                    }
                }
            }
        }
    }

    #[test]
    fn two_by_two_surfaces_match_square_and_analytic_circle_coverage() {
        let source = fixture(Fixture::Solid, 2, 2);
        for range in [0.0, 0.6, 1.0] {
            for radius in [0.0, 1.0] {
                for scale in [1.0, 1.5, 2.0] {
                    let optics = Optics::new(2.0, 2.0, radius, range, 0.15).unwrap();
                    assert_eq!(optics.rim, 1.0);
                    let image = render(
                        &source,
                        Cover::new(2.0, 2.0, 2.0, 2.0).unwrap(),
                        Vec2 { x: 0.0, y: 0.0 },
                        optics,
                        scale,
                        Grade::identity(),
                    )
                    .unwrap();
                    assert_eq!(
                        (image.width, image.height),
                        ((2.0 * scale) as usize, (2.0 * scale) as usize)
                    );
                    for y in 0..image.height {
                        for x in 0..image.width {
                            let expected = if radius == 0.0 {
                                255
                            } else {
                                let dx = (x as f64 + 0.5) / scale - 1.0;
                                let dy = (y as f64 + 0.5) / scale - 1.0;
                                ((0.5 + (1.0 - dx.hypot(dy)) * scale).clamp(0.0, 1.0) * 255.0)
                                    .round() as u8
                            };
                            assert_eq!(pixel(&image, x, y), [17, 83, 211, expected]);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn grayscale_and_diagonals_have_no_false_color_without_dispersion() {
        for kind in [Fixture::Diagonal, Fixture::Grayscale] {
            let image =
                render_fixture(kind, Optics::new(120.0, 80.0, 14.0, 0.6, 0.0).unwrap(), 1.5);
            for p in image.rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 0) {
                assert_eq!(p[0], p[1], "{kind:?}");
                assert_eq!(p[1], p[2], "{kind:?}");
            }
        }
    }

    #[test]
    fn dispersion_separates_channels_on_displaced_diagonal_lines() {
        let optics = Optics::new(120.0, 80.0, 14.0, 0.6, 0.15).unwrap();
        let image = render_fixture(Fixture::Diagonal, optics, 1.5);
        let mut separated = 0;
        let mut largest_spread = 0;
        for y in 0..image.height {
            for x in 0..image.width {
                let p = pixel(&image, x, y);
                if p[3] == 255
                    && optics
                        .offset((x as f64 + 0.5) / 1.5, (y as f64 + 0.5) / 1.5)
                        .len()
                        > 0.5
                {
                    let spread = p[..3].iter().max().unwrap() - p[..3].iter().min().unwrap();
                    separated += usize::from(spread > 10);
                    largest_spread = largest_spread.max(spread);
                }
            }
        }
        assert!(separated > 50, "separated={separated}");
        assert!(largest_spread > 30, "largest_spread={largest_spread}");
    }

    #[test]
    fn single_pixel_color_stripes_verify_cover_origin_and_pixel_centers() {
        let source = fixture(Fixture::ColorStripes, 32, 16);
        let cover = Cover::new(32.0, 16.0, 16.0, 16.0).unwrap();
        assert_eq!((cover.scale, cover.crop_x, cover.crop_y), (1.0, 8.0, 0.0));
        let optics = Optics::new(16.0, 16.0, 0.0, 0.0, 0.0).unwrap();
        for (scale, p, expected) in [
            (1.0, 8, [0_u8, 255, 0, 255]),
            (1.5, 12, [43, 212, 0, 255]),
            (2.0, 16, [64, 191, 0, 255]),
        ] {
            let image = render(
                &source,
                cover,
                Vec2 { x: 3.0, y: 4.0 },
                optics,
                scale,
                Grade::identity(),
            )
            .unwrap();
            for (actual, expected) in pixel(&image, p, p).into_iter().zip(expected) {
                assert!(
                    actual.abs_diff(expected) <= 1,
                    "scale={scale}: {actual}/{expected}"
                );
            }
        }
        let checker = render_fixture(Fixture::Checker, optics, 1.0);
        assert_eq!(pixel(&checker, 8, 8), [240, 176, 64, 255]);
    }

    #[test]
    fn grade_order_is_saturation_brightness_tint_then_rim_light() {
        let source = Image {
            width: 1,
            height: 1,
            rgba: vec![64, 128, 192, 255],
        };
        let cover = Cover::new(1.0, 1.0, 120.0, 80.0).unwrap();
        let optics = Optics::new(120.0, 80.0, 14.0, 0.6, 0.0).unwrap();
        let origin = Vec2 { x: 0.0, y: 0.0 };
        let grade = Grade {
            tint: [1.0, 0.0, 0.5],
            alpha: 0.25,
            saturation: 0.0,
            brightness: 0.5,
            rim_light: 0.0,
        };
        let image = render(&source, cover, origin, optics, 1.0, grade).unwrap();
        assert_eq!(pixel(&image, 60, 40), [108, 45, 77, 255]);
        let grade = Grade {
            tint: [0.0; 3],
            alpha: 1.0,
            rim_light: 1.0,
            ..Grade::identity()
        };
        let image = render(&source, cover, origin, optics, 1.0, grade).unwrap();
        assert_eq!(pixel(&image, 60, 40), [0, 0, 0, 255]);
        let edge = pixel(&image, 60, 0);
        assert!(edge[0] > 0);
        assert_eq!(edge, [edge[0], edge[0], edge[0], 255]);
    }

    #[test]
    fn nonfinite_geometry_cover_grade_origin_and_scale_are_rejected() {
        let source = fixture(Fixture::Solid, 2, 2);
        let cover = Cover::new(2.0, 2.0, 2.0, 2.0).unwrap();
        let optics = Optics::new(2.0, 2.0, 1.0, 0.6, 0.15).unwrap();
        let origin = Vec2 { x: 0.0, y: 0.0 };
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for field in 0..5 {
                let mut args = [2.0, 2.0, 1.0, 0.6, 0.15];
                args[field] = bad;
                assert!(Optics::new(args[0], args[1], args[2], args[3], args[4]).is_err());
            }
            for field in 0..7 {
                let mut o = optics;
                match field {
                    0 => o.width = bad,
                    1 => o.height = bad,
                    2 => o.radius = bad,
                    3 => o.body_range = bad,
                    4 => o.dispersion = bad,
                    5 => o.rim = bad,
                    _ => o.gain = bad,
                }
                assert!(render(&source, cover, origin, o, 1.0, Grade::identity()).is_err());
            }
            for field in 0..4 {
                let mut args = [2.0; 4];
                args[field] = bad;
                assert!(Cover::new(args[0], args[1], args[2], args[3]).is_err());
            }
            for field in 0..3 {
                let mut c = cover;
                match field {
                    0 => c.scale = bad,
                    1 => c.crop_x = bad,
                    _ => c.crop_y = bad,
                }
                assert!(render(&source, c, origin, optics, 1.0, Grade::identity()).is_err());
            }
            for field in 0..7 {
                let mut grade = Grade::identity();
                match field {
                    0..=2 => grade.tint[field] = bad,
                    3 => grade.alpha = bad,
                    4 => grade.saturation = bad,
                    5 => grade.brightness = bad,
                    _ => grade.rim_light = bad,
                }
                assert!(render(&source, cover, origin, optics, 1.0, grade).is_err());
            }
            for p in [Vec2 { x: bad, y: 0.0 }, Vec2 { x: 0.0, y: bad }] {
                assert!(render(&source, cover, p, optics, 1.0, Grade::identity()).is_err());
            }
        }
        for scale in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, 0.24, 3.01] {
            assert!(render(&source, cover, origin, optics, scale, Grade::identity()).is_err());
        }
    }

    #[test]
    fn huge_outputs_and_image_size_overflow_fail_before_allocation() {
        let source = fixture(Fixture::Solid, 2, 2);
        let cover = Cover::new(2.0, 2.0, 2.0, 2.0).unwrap();
        for (width, height) in [(100_000.0, 100_000.0), (f64::MAX, 2.0), (2.0, f64::MAX)] {
            let optics = Optics::new(width, height, 0.0, 0.6, 0.15).unwrap();
            assert!(
                render(
                    &source,
                    cover,
                    Vec2 { x: 0.0, y: 0.0 },
                    optics,
                    2.0,
                    Grade::identity()
                )
                .is_err()
            );
        }
        assert_eq!(
            Image {
                width: usize::MAX,
                height: 2,
                rgba: vec![]
            }
            .validate(),
            Err("Image size overflow")
        );
        assert_eq!(
            Image {
                width: 0,
                height: 2,
                rgba: vec![]
            }
            .validate(),
            Err("Invalid image length")
        );
    }

    #[test]
    fn vector_smooth_and_luminance_helpers_cover_their_boundaries() {
        let v = Vec2 { x: 3.0, y: 4.0 };
        assert_eq!(v.len(), 5.0);
        assert_eq!(
            v.times(2.0).plus(Vec2 { x: -6.0, y: -8.0 }),
            Vec2 { x: 0.0, y: 0.0 }
        );
        assert_eq!((smooth(0.0), smooth(1.0)), (0.0, 1.0));
        assert!((0..100).all(|i| smooth(i as f64 / 100.0) <= smooth((i + 1) as f64 / 100.0)));
        assert_eq!(relative_luminance([0.0; 3]), 0.0);
        assert!((relative_luminance([1.0; 3]) - 1.0).abs() < 1e-12);
        assert!((relative_luminance([0.04045; 3]) - 0.04045 / 12.92).abs() < 1e-12);
        assert_eq!(contrast([0.2, 0.4, 0.6], [0.2, 0.4, 0.6]), 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn opt(t: f64, d: f64) -> Optics {
        Optics::new(120.0, 80.0, 18.0, t, d).unwrap()
    }
    fn fixture() -> Image {
        let mut rgba = Vec::new();
        for y in 0..160 {
            for x in 0..240 {
                rgba.extend_from_slice(&[
                    (x % 256) as u8,
                    (y % 256) as u8,
                    if (x / 5 + y / 5) % 2 == 0 { 255 } else { 0 },
                    255,
                ]);
            }
        }
        Image {
            width: 240,
            height: 160,
            rgba,
        }
    }
    #[test]
    fn invalid_geometry() {
        for v in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
            assert!(Optics::new(v, 20.0, 3.0, 1.0, 0.1).is_err());
        }
        assert!(Optics::new(20.0, 20.0, 3.0, 1.1, 0.1).is_err());
    }
    #[test]
    fn center_is_bent() {
        assert!(opt(1.0, 0.1).offset(60.0, 40.0).len() > 0.1);
    }
    #[test]
    fn zero_range_keeps_rim_but_not_body() {
        let o = opt(0.0, 0.0);
        assert_eq!(o.offset(60.0, 40.0).len(), 0.0);
        assert!(o.offset(1.0, 40.0).len() > 0.0);
    }
    #[test]
    fn offset_is_bounded_and_finite() {
        for t in [0.0, 0.35, 1.0] {
            let o = opt(t, 0.15);
            for y in 0..=80 {
                for x in 0..=120 {
                    let p = o.offset(x as f64, y as f64);
                    assert!(p.len().is_finite() && p.len() <= o.max_offset() + 1e-8);
                }
            }
        }
    }
    #[test]
    fn outside_has_no_displacement() {
        for p in [(0.0, 0.0), (-1.0, 40.0), (120.0, 80.0)] {
            assert_eq!(opt(1.0, 0.1).offset(p.0, p.1).len(), 0.0);
        }
    }
    #[test]
    fn rounded_gate_is_needed() {
        let r = 18.0;
        let x = r - r / 2.0_f64.sqrt();
        let p = Vec2 {
            x: x - 60.0,
            y: x - 40.0,
        };
        let (sd, _) = rounded_sdf(p, Vec2 { x: 60.0, y: 40.0 }, r);
        assert!(sd.abs() < 1e-9);
        let g = body_gradient(p.x / 60.0, p.y / 40.0);
        assert!(
            g.len() > 1e-5,
            "Rectangular window is non-zero on the rounded boundary"
        );
        assert!(smooth((-sd / 6.0).clamp(0.0, 1.0)) < 1e-12);
    }
    #[test]
    fn cover_crop_and_center() {
        let c = Cover::new(400.0, 200.0, 100.0, 100.0).unwrap();
        assert_eq!(c.source(50.0, 50.0), Vec2 { x: 200.0, y: 100.0 });
        assert_eq!(c.source(0.0, 0.0), Vec2 { x: 100.0, y: 0.0 });
    }
    #[test]
    fn invalid_cover() {
        assert!(Cover::new(0.0, 20.0, 20.0, 20.0).is_err());
    }
    #[test]
    fn bilinear_center_and_clamp() {
        let im = Image {
            width: 2,
            height: 1,
            rgba: vec![0, 0, 0, 255, 255, 0, 0, 255],
        };
        assert_eq!(im.sample(0.5, 0.0, 0), 0.5);
        assert_eq!(im.sample(-2.0, 0.0, 0), 0.0);
        assert_eq!(im.sample(6.0, 0.0, 0), 1.0);
    }
    #[test]
    fn png_length_is_validated() {
        let im = Image {
            width: 3,
            height: 2,
            rgba: vec![],
        };
        assert!(im.validate().is_err());
    }
    #[test]
    fn tint_full_alpha_is_solid() {
        let im = fixture();
        let mut g = Grade::identity();
        g.alpha = 1.0;
        g.tint = [0.0, 1.0, 0.0];
        let out = render(
            &im,
            Cover::new(240.0, 160.0, 240.0, 160.0).unwrap(),
            Vec2 { x: 0.0, y: 0.0 },
            opt(1.0, 0.1),
            1.0,
            g,
        )
        .unwrap();
        let i = (40 * out.width + 60) * 4;
        assert_eq!(&out.rgba[i..i + 4], &[0, 255, 0, 255]);
    }
    #[test]
    fn noninteger_scale_and_corners() {
        let im = fixture();
        let out = render(
            &im,
            Cover::new(240.0, 160.0, 240.0, 160.0).unwrap(),
            Vec2 { x: 20.0, y: 10.0 },
            opt(1.0, 0.1),
            1.5,
            Grade::identity(),
        )
        .unwrap();
        assert_eq!((out.width, out.height), (180, 120));
        assert_eq!(out.rgba[3], 0);
        assert_eq!(out.rgba[(60 * 180 + 90) * 4 + 3], 255);
    }
    #[test]
    fn bgra_conversion_preserves_alpha() {
        let mut a = vec![255, 128, 3, 127];
        rgba_to_bgra(&mut a);
        assert_eq!(a, vec![3, 128, 255, 127]);
    }
    #[test]
    fn black_white_wcag() {
        assert!((contrast([0.0; 3], [1.0; 3]) - 21.0).abs() < 1e-9);
    }
    #[test]
    fn invalid_grade() {
        let mut g = Grade::identity();
        g.alpha = f64::NAN;
        assert!(g.validate().is_err());
    }
    #[test]
    fn mutated_nonfinite_state_is_rejected_before_allocation() {
        let source = fixture();
        let cover = Cover::new(240.0, 160.0, 240.0, 160.0).unwrap();
        let mut optics = opt(1.0, 0.0);
        optics.width = f64::NAN;
        assert!(
            render(
                &source,
                cover,
                Vec2 { x: 0.0, y: 0.0 },
                optics,
                1.0,
                Grade::identity()
            )
            .is_err()
        );
        let mut bad_cover = cover;
        bad_cover.scale = 0.0;
        assert!(
            render(
                &source,
                bad_cover,
                Vec2 { x: 0.0, y: 0.0 },
                opt(1.0, 0.0),
                1.0,
                Grade::identity()
            )
            .is_err()
        );
    }
    #[test]
    fn oversized_output_is_rejected() {
        let source = fixture();
        assert!(
            render(
                &source,
                Cover::new(240.0, 160.0, 240.0, 160.0).unwrap(),
                Vec2 { x: 0.0, y: 0.0 },
                Optics::new(100_000.0, 100_000.0, 3.0, 1.0, 0.0).unwrap(),
                1.0,
                Grade::identity()
            )
            .is_err()
        );
    }
}
