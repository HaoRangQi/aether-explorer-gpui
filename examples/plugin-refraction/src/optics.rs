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
    #[cfg(test)]
    pub dispersion: f64,
    pub rim: f64,
    pub gain: f64,
}
impl Optics {
    #[cfg(test)]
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
            #[cfg(test)]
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
