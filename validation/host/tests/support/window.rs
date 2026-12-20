//! Direct continuous-window integration for cross-rate test expectations.
//! No phase tables or production converter state are used.
use std::f64::consts::PI;

pub(super) fn sample(recording: &[f64], center: f64, scale: f64) -> f64 {
    let radius = (24. * scale).ceil() as isize;
    let mut sum = 0.;
    let mut total = 0.;
    for k in -radius..=radius {
        let i = center.round() as isize + k;
        let t = (i as f64 - center) / scale;
        if t.abs() >= 24. {
            continue;
        }
        let x = PI * t;
        let w = if t == 0. {
            1.
        } else if t.fract() == 0. {
            0.
        } else {
            x.sin() / x * (0.42 + 0.5 * (x / 24.).cos() + 0.08 * (x / 12.).cos())
        };
        total += w;
        sum += recording.get(i as usize).copied().unwrap_or(0.) * w;
    }
    sum / total
}
