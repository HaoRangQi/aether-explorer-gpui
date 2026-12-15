use aether_plugin_sdk::v03::Guest;

mod optics;
use optics::{Optics, Vec2, rounded_sdf};

pub struct Refraction;

impl Guest for Refraction {
    fn activate() {}
    fn deactivate() {}

    fn field(
        width: f64,
        height: f64,
        radius: f64,
        strength: f64,
        xs: Vec<f64>,
        ys: Vec<f64>,
    ) -> Vec<i16> {
        let Ok(lens) = Optics::new(width, height, radius, strength, 0.0) else {
            return vec![];
        };
        let half = Vec2 {
            x: width * 0.5,
            y: height * 0.5,
        };
        let mut values = Vec::with_capacity(xs.len() * ys.len() * 3);
        for y in ys {
            for &x in &xs {
                let (sd, normal) = rounded_sdf(
                    Vec2 {
                        x: x - half.x,
                        y: y - half.y,
                    },
                    half,
                    lens.radius,
                );
                let delta = lens.offset(x, y);
                let facing = (-(normal.x + normal.y) * std::f64::consts::FRAC_1_SQRT_2)
                    .max(0.0)
                    .powf(1.6);
                let light = (-((-sd - 0.8) / 0.9).powi(2)).exp() * facing;
                values.extend([
                    (delta.x * 256.0).round() as i16,
                    (delta.y * 256.0).round() as i16,
                    (light * 32767.0).round() as i16,
                ]);
            }
        }
        values
    }
}

aether_plugin_sdk::export_surface_plugin!(Refraction);
