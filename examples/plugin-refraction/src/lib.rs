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

#[test]
fn validates_optics_and_rejects_invalid_geometry() {
    let lens = Optics::new(180., 34., 30., 0.75, 0.15).unwrap();
    assert_eq!(lens.radius, 17.);
    assert!(lens.validate().is_ok());
    assert!(
        Optics {
            dispersion: 0.16,
            ..lens
        }
        .validate()
        .is_err()
    );
    assert!(Refraction::field(0., 34., 12., 0.75, vec![0.5], vec![0.5]).is_empty());
    let sample = Refraction::field(180., 34., 12., 0.75, vec![90.], vec![0.5]);
    assert_eq!(sample.len(), 3);
    assert!(sample[2] > 0);
}
