//! The listening bandpasses are intentionally wide. Matching only
//! the frequency of the peak loses the speaker's upper rolloff.
use super::Frame;
use crate::{
    biquad::TransposedState,
    filters::{Bandpass, Coefficients, power},
};
use std::f64::consts::PI;

#[derive(Debug, Default)]
pub(super) struct Speaker {
    peak: Coefficients,
    edge: Option<Coefficients>,
    memory: [[TransposedState; 2]; 2],
}

impl Speaker {
    pub(super) fn new(mode: usize, scale: f64) -> Self {
        let (frequency, q) = match mode {
            7 => (0.0385, 0.0825), // vinyl
            11 => (0.1245, 0.46),  // telephone
            _ => (0.0375, 0.1575), // small speakers
        };
        let (peak, edge) = if scale == 1. {
            (Coefficients::tune::<Bandpass>(frequency, q), None)
        } else {
            let [first, last] = match_band(scale, frequency, q);
            (first, Some(last))
        };
        Self {
            peak,
            edge,
            ..Default::default()
        }
    }

    #[inline]
    pub(super) fn filter(&mut self, mut frame: Frame) -> Frame {
        for (x, [first, last]) in frame.iter_mut().zip(&mut self.memory) {
            let silent = x.abs() < crate::noise::DENORMAL_THRESHOLD;
            *x = first.bandpass(*x, self.peak);
            if let Some(c) = self.edge {
                *x = last.filter(*x, c);
            }
            // A positive residual arbitrarily close to zero can make
            // the digit scorer emit a full code. Retire only a silent
            // speaker whose output and *both* sections have all fallen
            // below half a code. Preserve quiet program and zero crossings.
            if silent
                && [*x, first.z1, first.z2, last.z1, last.z2]
                    .into_iter()
                    .all(|v| v.abs() < 0.5 / crate::quantize::HD)
            {
                *x = 0.;
                *first = TransposedState::default();
                *last = TransposedState::default();
            }
        }
        frame
    }
}

// Let x be the squared prewarped host frequency in units of k.
// The original bandpass has inverse power 1+Q²(u-1/u)² at normalized
// design frequency u. Keep both its slope at DC and zero at 22.05 kHz.
// Fit D(x) Q² / (x (1-zx)²) through the body and two points on the
// upper shoulder. The fourth coefficient limits the ultrasonic lobe.
fn match_band(scale: f64, frequency: f64, q: f64) -> [Coefficients; 2] {
    let design = (PI * frequency).tan();
    let k = design / scale;
    let z = (k / (0.5 * PI / scale).tan()).powi(2);
    let fourth = z.powi(3) / (q * q);
    let [[x0, y0], [x1, y1], [x2, y2]] = [0.085, 0.32, 0.445].map(|f| {
        let u = (PI * f).tan() / design;
        let x = ((PI * f / scale).tan() / k).powi(2);
        let inverse = 1. + (q * (u - 1. / u)).powi(2);
        [
            x,
            inverse * ((1. - z * x) / q).powi(2) - 1. / x - fourth * x.powi(3),
        ]
    });
    let lo = (y1 - y0) / (x1 - x0);
    let hi = (y2 - y1) / (x2 - x1);
    let third = (hi - lo) / (x2 - x0);
    let second = lo - third * (x0 + x1);
    let first = y0 - x0 * (second + x0 * third);
    let [[a, b], [c, d]] = power::factor([first, second, third, fourth]);
    let radius = b.sqrt();
    let damping = k * (a + 2. * radius).sqrt();
    let norm = 1. / (k * k + damping + radius);
    let gain = k / q * norm;
    let body = Coefficients {
        feedforward: [gain, 0., -gain],
        feedback: [
            2. * (k * k - radius) * norm,
            (k * k - damping + radius) * norm,
        ],
    };
    // As the two sample rates converge, the outer pole and zero
    // approach host Nyquist. Cancel the common factor while their
    // separation from -1 is below double-precision resolution.
    let edge = if d.sqrt() < k * k * f64::EPSILON.sqrt() {
        power::section(k, c, 0., 0.)
    } else {
        power::section(k, c, d, z)
    };
    [body, edge]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn speaker_filters_are_stable_at_all_host_rates() {
        let reference = 44100_f64;
        let successive = (0..=128).map(|i| f64::from_bits(reference.to_bits() + i));
        let near = (1..=14).map(|n| reference + 10_f64.powi(-n));
        for rate in successive
            .chain(near)
            .chain((44101..=192000).map(f64::from))
        {
            for mode in [7, 8, 11] {
                let s = Speaker::new(mode, rate / reference);
                for c in [Some(s.peak), s.edge].into_iter().flatten() {
                    let [a, b] = c.feedback;
                    assert!(
                        b.abs() < 1. && a.abs() < 1. + b,
                        "{rate} mode {mode}: {c:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn quiet_program_still_reaches_the_speaker() {
        for mode in [7, 8, 9, 10, 11] {
            for scale in [1., 48000. / 44100., 2., 192000. / 44100.] {
                let mut s = Speaker::new(mode, scale);
                let small = 1e-12;
                let tick = s.filter([small, -small]);
                assert!(tick[0] > 0. && tick[1] < 0.);
                assert_eq!(s.filter([0., 0.]), [0., 0.]);
            }
        }
    }

    #[test]
    fn listening_bands_keep_their_shape_through_twenty_kilohertz() {
        let response = |s: &Speaker, w: f64| {
            let (sin, cos) = w.sin_cos();
            let power = |[a, b, c]: [f64; 3]| (b + (a + c) * cos).powi(2) + ((a - c) * sin).powi(2);
            let db = |c: Coefficients| {
                let [a, b] = c.feedback;
                10. * (power(c.feedforward) / power([1., a, b])).log10()
            };
            db(s.peak) + s.edge.map_or(0., db)
        };
        for mode in [7, 8, 11] {
            let original = Speaker::new(mode, 1.);
            for rate in [
                44101., 45400., 48000., 57100., 88200., 96000., 176400., 192000.,
            ] {
                let s = Speaker::new(mode, rate / 44100.);
                for hz in (10..=20000).step_by(10).map(f64::from) {
                    let d = response(&s, 2. * PI * hz / rate)
                        - response(&original, 2. * PI * hz / 44100.);
                    assert!(d.abs() < 0.14, "mode {mode}, {rate} Hz at {hz}: {d} dB");
                }
            }
        }
    }
}
