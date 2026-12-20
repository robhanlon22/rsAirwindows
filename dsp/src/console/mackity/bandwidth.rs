//! Match the 19.16 kHz sections around Madoggy's native oversampler.
//! Each one matters separately: the first controls how hard the drive
//! clips, the second shapes its harmonics. A fixed Q or matching their
//! product below the cutoff leaves several dB of error near 20 kHz.
use super::{HZ, Lowpass, Q};
use crate::filters::Coefficients;
use std::f64::consts::PI;

const REFERENCE: f64 = 44100.;

#[derive(Debug, Default)]
pub struct Bandwidth {
    first: Lowpass,
    second: Option<Lowpass>,
}

impl Bandwidth {
    pub fn pair(rate: f64) -> [Self; 2] {
        Q.map(|q| {
            let mut stage = Self::default();
            if rate == REFERENCE {
                stage.first.tune(HZ / rate, q);
            } else {
                let [a, b] = tune(rate, q);
                stage.first.coefficients = a;
                stage.second = Some(Lowpass {
                    coefficients: b,
                    ..Default::default()
                });
            }
            stage
        })
    }

    #[inline]
    pub fn filter(&mut self, frame: [f64; 2]) -> [f64; 2] {
        let frame = self.first.filter_flushed(frame);
        if let Some(second) = self.second.as_mut() {
            second.filter_flushed(frame)
        } else {
            frame
        }
    }
}

// In the squared, prewarped frequency u, the inverse power of a biquad
// is 1 + (1/Q²-2)u + u². Pin the zero at the reference Nyquist, then
// match this power at two passband points and both sides of the bend.
// This entire fit runs only on setup or sample-rate changes.
fn tune(rate: f64, q: f64) -> [Coefficients; 2] {
    let k = (PI * HZ / rate).tan();
    let d = (PI * HZ / REFERENCE).tan();
    let zero = (k / (PI * REFERENCE * 0.5 / rate).tan()).powi(2);
    let [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] = [0.5, 0.8, 0.99, 1.03].map(|ratio| {
        let x = ((PI * HZ * ratio / rate).tan() / k).powi(2);
        let u = ((PI * HZ * ratio / REFERENCE).tan() / d).powi(2);
        let y = (1. - zero * x).powi(2) * (1. + u * (1. / (q * q) - 2. + u));
        [x, (y - 1.) / x]
    });
    // Newton differences for (D(x)-1)/x. A negative leading term
    // cannot describe power. In that case the order-three fit through
    // the upper three points gives a real first-order trailing pole.
    let lo = (y1 - y0) / (x1 - x0);
    let mid = (y2 - y1) / (x2 - x1);
    let hi = (y3 - y2) / (x3 - x2);
    let left = (mid - lo) / (x2 - x0);
    let right = (hi - mid) / (x3 - x1);
    let d4 = ((right - left) / (x3 - x0)).max(0.);
    let d3 = right - d4 * (x1 + x2 + x3);
    let d2 = hi - right * (x2 + x3) + d4 * (x1 * x2 + x2 * x3 + x3 * x1);
    let d1 = y3 - hi * x3 + right * x2 * x3 - d4 * x1 * x2 * x3;
    let [[a, b], [c, d]] = factor([d1, d2, d3, d4]);
    [section(k, a, b, zero), section(k, c, d, 0.)]
}

// Spectral factorization. Split D into (1+a*x+b*x²)(1+c*x+d*x²).
// Eliminating a and c gives this cubic for b+d. The largest real
// root pairs complex conjugates. Choose positive damping in each
// corresponding transfer function to put both poles inside the disk.
fn factor([u, v, w, t]: [f64; 4]) -> [[f64; 2]; 2] {
    let offset = v / 3.;
    let p = (u * w - 4. * t) / 3. - offset * offset;
    let q = (4. * v * t - u * u * t - w * w) * 0.5 + offset * (1.5 * p + 0.5 * offset * offset);
    let disc = q * q + p * p * p;
    let sum = offset
        + if disc > 0. {
            let root = disc.sqrt();
            (-q + root).cbrt() + (-q - root).cbrt()
        } else {
            let radius = (-p).sqrt();
            2. * radius * ((-q / radius.powi(3)).clamp(-1., 1.).acos() / 3.).cos()
        };
    let b = 0.5 * (sum + (sum * sum - 4. * t).max(0.).sqrt());
    let d = t / b;
    let difference = (u * u + 4. * (sum - v))
        .max(0.)
        .sqrt()
        .copysign(u * sum - 2. * w);
    [[(u + difference) * 0.5, b], [(u - difference) * 0.5, d]]
}

fn section(k: f64, a: f64, b: f64, zero: f64) -> Coefficients {
    if b == 0. {
        // Within a few ulps of 44.1 kHz, subtraction in the last
        // factor can round its vanishing slope to either side of zero.
        // Cancel the common Nyquist zero and pole before the square root.
        if a <= 0. {
            return Coefficients {
                feedforward: [1., 0., 0.],
                feedback: [0.; 2],
            };
        }
        let pole = a.sqrt();
        let gain = k / (k + pole);
        return Coefficients {
            feedforward: [gain, gain, 0.],
            feedback: [(k - pole) / (k + pole), 0.],
        };
    }
    let radius = b.sqrt();
    let damping = k * (a + 2. * radius).sqrt();
    let x = k * k;
    let norm = 1. / (x + damping + radius);
    let edge = (x + zero) * norm;
    Coefficients {
        feedforward: [edge, 2. * (x - zero) * norm, edge],
        feedback: [2. * (x - radius) * norm, (x - damping + radius) * norm],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_has_unity_dc_and_both_poles_inside_the_unit_circle() {
        let near = (1..=64).map(|n| f64::from_bits(REFERENCE.to_bits() + n));
        let extra = [REFERENCE + 0.01, REFERENCE + 0.5];
        for rate in near.chain(extra).chain((44101..=192000).map(f64::from)) {
            for q in Q {
                for c in tune(rate, q) {
                    let [a, b] = c.feedback;
                    assert!(b.abs() < 1. && a.abs() < 1. + b, "{rate}, Q {q}, {c:?}");
                    let dc = c.feedforward.iter().sum::<f64>() / (1. + a + b);
                    assert!((dc - 1.).abs() < 1e-12, "{rate}, Q {q}, {dc}");
                }
            }
        }
    }

    #[test]
    fn both_sections_follow_the_design_through_twenty_kilohertz() {
        // Direct evaluation on the unit circle, independent of the fit.
        for rate in [
            44_101., 45_000., 48_000., 88_200., 96_000., 132_300., 176_400., 192_000.,
        ] {
            for q in Q {
                let pair = tune(rate, q);
                let source = Coefficients::tune::<crate::filters::Lowpass>(HZ / REFERENCE, q);
                for hz in (10..=20_000).step_by(10) {
                    let power = |c: Coefficients, rate: f64| {
                        let (s, k) = (2. * PI * f64::from(hz) / rate).sin_cos();
                        let gain = |a: f64, b: f64, d: f64| {
                            ((a + d) * k + b).powi(2) + ((a - d) * s).powi(2)
                        };
                        let [a, b, d] = c.feedforward;
                        let [p, r] = c.feedback;
                        gain(a, b, d) / gain(1., p, r)
                    };
                    let ratio =
                        power(pair[0], rate) * power(pair[1], rate) / power(source, REFERENCE);
                    let db = 10. * ratio.log10();
                    assert!(db.abs() < 0.42, "{rate}, Q {q}, {hz}, {db}");
                }
            }
        }
    }
}
