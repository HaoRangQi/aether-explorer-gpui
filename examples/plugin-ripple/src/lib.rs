use aether_plugin_sdk::v03::Guest;
use std::f64::consts::TAU;

pub struct Ripple;

impl Guest for Ripple {
    fn activate() {}
    fn deactivate() {}

    fn field(
        width: f64,
        height: f64,
        _radius: f64,
        strength: f64,
        xs: Vec<f64>,
        ys: Vec<f64>,
    ) -> Vec<i16> {
        let mut samples = Vec::with_capacity(xs.len() * ys.len() * 3);
        for y in ys {
            for &x in &xs {
                let u = x / width;
                let v = y / height;
                let phase = TAU * (2.0 * u + 1.5 * v + 0.12 * (TAU * v).sin());
                let amplitude =
                    strength * (x.min(width - x).min(y.min(height - y)) / 16.).clamp(0., 1.);
                samples.extend([
                    (256. * 12. * amplitude * phase.sin()).round() as i16,
                    (256. * 6. * amplitude * phase.cos()).round() as i16,
                    (32767. * amplitude * phase.cos().max(0.).powi(4)).round() as i16,
                ]);
            }
        }
        samples
    }
}

aether_plugin_sdk::export_surface_plugin!(Ripple);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_node_has_three_channels_and_zero_strength_is_identity() {
        for strength in [0., 0.5, 1.] {
            let values =
                Ripple::field(200., 100., 0., strength, vec![0., 50., 200.], vec![0., 45.]);
            assert_eq!(values.len(), 18);
            assert_eq!(values.iter().all(|&v| v == 0), strength == 0.);
            assert_eq!(&values[15..], &[0, 0, 0]);
        }
    }
}
