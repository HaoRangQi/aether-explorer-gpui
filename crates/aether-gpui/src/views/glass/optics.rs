//! 液态玻璃的纯几何、采样与调色；仅依赖 std。
//! 所有几何坐标均为窗口左上角起算的逻辑像素；输出像素中心先除以 scale。
//! 这是有限位移的艺术模型，使用圆角 SDF 渐隐修正参考 demo 的矩形窗边界。
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Vec2 {
    pub x: f64,
    pub y: f64,
}
impl Vec2 {
    pub fn len(self) -> f64 {
        self.x.hypot(self.y)
    }
    pub fn times(self, k: f64) -> Self {
        Self {
            x: self.x * k,
            y: self.y * k,
        }
    }
    pub fn plus(self, b: Self) -> Self {
        Self {
            x: self.x + b.x,
            y: self.y + b.y,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Optics {
    pub width: f64,
    pub height: f64,
    pub radius: f64,
    pub body_range: f64,
    pub dispersion: f64,
    pub rim: f64,
    pub gain: f64,
}
impl Optics {
    pub fn validate(self) -> Result<(), &'static str> {
        let short = self.width.min(self.height);
        if ![
            self.width,
            self.height,
            self.radius,
            self.body_range,
            self.dispersion,
            self.rim,
            self.gain,
        ]
        .iter()
        .all(|x| x.is_finite())
            || self.width < 2.0
            || self.height < 2.0
            || !(0.0..=short * 0.5).contains(&self.radius)
            || !(0.0..=1.0).contains(&self.body_range)
            || !(0.0..=0.15).contains(&self.dispersion)
            || self.rim <= 0.0
            || self.rim > short * 0.5
            || self.gain < 0.0
        {
            return Err("Invalid optics state");
        }
        Ok(())
    }
    pub fn new(
        w: f64,
        h: f64,
        r: f64,
        body_range: f64,
        dispersion: f64,
    ) -> Result<Self, &'static str> {
        if ![w, h, r, body_range, dispersion]
            .iter()
            .all(|x| x.is_finite())
            || w < 2.0
            || h < 2.0
        {
            return Err("Invalid lens geometry");
        }
        if !(0.0..=1.0).contains(&body_range) || !(0.0..=0.15).contains(&dispersion) || r < 0.0 {
            return Err("Invalid lens parameter");
        }
        let short = w.min(h);
        let rim = (44.0_f64.min(short * 0.14)).max(4.0).min(short * 0.5);
        let body_max = 18.0_f64.min(1.1 * rim * 0.36);
        let mut peak = 1e-9_f64;
        for iy in 0..=24 {
            for ix in 0..=24 {
                peak =
                    peak.max(body_gradient(-1.0 + ix as f64 / 12.0, -1.0 + iy as f64 / 12.0).len());
            }
        }
        Ok(Self {
            width: w,
            height: h,
            radius: r.min(short * 0.5),
            body_range,
            dispersion,
            rim,
            gain: body_max / peak,
        })
    }
    pub fn max_offset(self) -> f64 {
        1.1 * self.rim
    }
    pub fn offset(self, x: f64, y: f64) -> Vec2 {
        let zero = Vec2 { x: 0.0, y: 0.0 };
        let p = Vec2 {
            x: x - self.width * 0.5,
            y: y - self.height * 0.5,
        };
        let half = Vec2 {
            x: self.width * 0.5,
            y: self.height * 0.5,
        };
        let (sd, _) = rounded_sdf(p, half, self.radius);
        let depth = -sd;
        if depth <= 0.0 || !depth.is_finite() {
            return zero;
        }
        let (_, normal) = rounded_sdf(p, half, self.radius.max(self.rim).min(half.x.min(half.y)));
        let t = (depth / self.rim).clamp(0.0, 1.0);
        let bevel = normal.times(-self.max_offset() * (1.0 - t).powf(2.6));
        let normalized_depth = (depth / half.x.min(half.y)).clamp(0.0, 1.0);
        let range = self.body_range * (1.0 - (1.0 - self.body_range) * smooth(normalized_depth));
        let corner_gate = smooth((depth / self.rim.min(6.0)).clamp(0.0, 1.0));
        let body = body_gradient(p.x / half.x, p.y / half.y).times(self.gain * range * corner_gate);
        let v = bevel.plus(body);
        if v.len() > self.max_offset() {
            v.times(self.max_offset() / v.len())
        } else {
            v
        }
    }
}

pub(crate) fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}
pub(crate) fn body_gradient(u: f64, v: f64) -> Vec2 {
    let wu = (1.0 - u * u).max(0.0);
    let wv = (1.0 - v * v).max(0.0);
    let window = wu * wu * wv * wv;
    let a = u - 0.16;
    let b = v + 0.09;
    let radial = 1.0 + 0.85 * (a * a + b * b);
    let wave = 1.6 * u - 1.2 * v + 0.9;
    let q = 1.0 / radial + 0.09 * wave.sin();
    let qu = -1.7 * a / (radial * radial) + 0.144 * wave.cos();
    let qv = -1.7 * b / (radial * radial) - 0.108 * wave.cos();
    Vec2 {
        x: -4.0 * u * wu * wv * wv * q + window * qu,
        y: -4.0 * v * wv * wu * wu * q + window * qv,
    }
}

/// 返回有符号距离（外正内负）和向外单位法线。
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
            for ch in 0..3 {
                let graded =
                    ((l + (c[ch] - l) * grade.saturation) * grade.brightness).clamp(0.0, 1.0);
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

pub(crate) fn relative_luminance(rgb: [f64; 3]) -> f64 {
    let f = |x: f64| {
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(rgb[0]) + 0.7152 * f(rgb[1]) + 0.0722 * f(rgb[2])
}
pub(crate) fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let a = relative_luminance(a);
    let b = relative_luminance(b);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
pub(crate) fn rgba_to_bgra(bytes: &mut [u8]) {
    for p in bytes.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
}

#[cfg(test)]
mod extended_tests {
    use super::*;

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
                    for p in image.rgba.chunks_exact(4).filter(|p| p[3] > 0) {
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
            for p in image.rgba.chunks_exact(4).filter(|p| p[3] > 0) {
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
