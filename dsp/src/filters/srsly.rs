//! Srsly derives a stereo correction from three mid bands, two side
//! bands and two more bands per channel after subtracting the center.
use super::{Bandpass, Coefficients, Feedback};
use crate::biquad::TransposedState;

const DESIGN: f64 = 44_100.;

// Matching the width at the peak still leaves phase errors on its flanks.
// H/(1-H) for a bandpass is k*s / (Q*(s*s+k*k)), s = j*tan(pi*f/rate).
// Estimate the missing slope at 3/4 of the original Nyquist, beyond
// all five centers. The damping below keeps this correction bounded.
// Store the rate-only terms once, including the nonlinear input limit.
#[derive(Debug, Default, Clone, Copy)]
struct Geometry {
    k: f64,
    q_scale: f64,
    slope: f64,
    damping: f64,
    inverse_feed: f64,
}

impl Geometry {
    fn new(rate: f64, hz: f64) -> Self {
        use std::f64::consts::PI;
        const TARGET: f64 = DESIGN * 0.375;
        let k = (PI * (hz / rate)).tan();
        let reference = (PI * (hz / DESIGN)).tan();
        let q_scale = super::matched_q(hz, rate, 1.);
        let slope = if rate > DESIGN {
            let a = (PI * TARGET / rate).tan();
            let b = (PI * TARGET / DESIGN).tan();
            (k / ((a * a - k * k) * q_scale)
                - reference * b / (a * (b * b - reference * reference)))
                .max(0.)
        } else {
            0.
        };
        Self {
            k,
            q_scale,
            slope,
            damping: rate / (4. * PI * DESIGN),
            inverse_feed: (1. + reference * reference) / reference,
        }
    }

    fn tune(self, q: f64) -> Band {
        let peak = Coefficients::from_warped::<Bandpass>(self.k, self.q_scale * q);
        if self.slope == 0. {
            return Band {
                peak,
                limit: 1. + self.inverse_feed * q,
                ..Band::default()
            };
        }
        // Add slope*s/(1+tau*s)^2. This has zero response at both
        // ends of the host band, repeated stable poles and gain <= 1/4.
        let slope = self.slope / q;
        let tau = (2. * slope).max(self.damping);
        let edge = (1. - tau) / (1. + tau);
        let gain = slope / ((1. + tau) * (1. + tau));
        let tail = Coefficients {
            feedforward: [gain, 0., -gain],
            feedback: [2. * edge, edge * edge],
        };
        Band {
            peak,
            tail,
            norm: 1. / (1. + gain * (1. - peak.feedforward[0])),
            limit: 1. + self.inverse_feed * q,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Band {
    peak: Coefficients,
    tail: Coefficients,
    norm: f64,
    limit: f64,
}

#[derive(Debug, Default)]
struct Lane {
    peak: TransposedState,
    tail: TransposedState,
}

impl Lane {
    fn filter<const EXTENDED: bool>(&mut self, input: f64, band: &Band, drive: f64) -> f64 {
        if !EXTENDED {
            let c = if drive == 0. {
                band.peak
            } else {
                band.peak.driven_bandpass(input, drive)
            };
            return self.peak.bandpass(input, c);
        }
        let a = band.peak.feedforward[0];
        let x = if drive == 0. {
            input
        } else {
            input * (1. + input * drive).abs().min(band.limit)
        };
        // Filter the residual with a second section. Solve the
        // current frame directly: y = c + H(x-c), c = tail(x-y).
        let c =
            (self.tail.z1 + band.tail.feedforward[0] * ((1. - a) * x - self.peak.z1)) * band.norm;
        let y = c + self.peak.bandpass(x - c, band.peak);
        self.tail.z1 = self.tail.z2 - band.tail.feedback[0] * c;
        self.tail.z2 = band.tail.feedforward[0] * (y - x) - band.tail.feedback[1] * c;
        self.tail.settle();
        y
    }
}

#[derive(Debug)]
pub struct Tuning {
    mid: [Band; 3],
    side: [Band; 2],
    isolated: [Band; 2],
    mid_depth: f64,
    side_depth: f64,
    nonlinearity: f64,
}

impl Tuning {
    fn new(
        [k2, k3, k5, k7, k10]: &[Geometry; 5],
        center: f64,
        space: f64,
        q: f64,
        nonlinearity: f64,
    ) -> Self {
        let q = q + 0.25;
        let center_q = (15.0 - center * 10.0) * q;
        let space_q = (21.0 - space * 15.0) * q;
        Self {
            mid: [
                k2.tune(center_q * 0.25),
                k7.tune(center_q),
                k10.tune(center_q),
            ],
            // These side bands follow Center. Space sets the isolated pair's Q.
            side: [k3.tune(center_q), k5.tune(center_q)],
            isolated: [k3.tune(space_q), k7.tune(space_q)],
            mid_depth: center.powf(2.0) * 2.0,
            side_depth: space.powf(2.0) * 2.0,
            nonlinearity,
        }
    }

    fn filter<const N: usize, const EXTENDED: bool>(
        &self,
        history: &mut [Lane; N],
        coefficients: &[Band; N],
        x: f64,
    ) -> [f64; N] {
        std::array::from_fn(|index| {
            history[index].filter::<EXTENDED>(x, &coefficients[index], self.nonlinearity)
        })
    }
}

#[derive(Debug, Default)]
pub struct Spatial {
    mid: [Lane; 3],
    side: [Lane; 2],
    isolated: [[Lane; 2]; 2],
    previous: Option<[f64; 4]>,
    geometry: [Geometry; 5],
}

impl Spatial {
    pub fn prepare(
        &mut self,
        rate: f64,
        center: f64,
        space: f64,
        q: f64,
        nonlinearity: f64,
    ) -> Tuning {
        let rate = rate.max(22000.);
        let prior = self.previous.replace([rate, center, space, q]);
        if prior.is_some_and(|p| p[0] == rate) {
            return Tuning::new(&self.geometry, center, space, q, nonlinearity);
        }
        let old = prior.map(|[_, c, s, q]| Tuning::new(&self.geometry, c, s, q, 0.));
        self.geometry = [2000., 3000., 5000., 7000., 10000.].map(|hz| Geometry::new(rate, hz));
        let next = Tuning::new(&self.geometry, center, space, q, nonlinearity);
        if let Some(old) = old {
            self.change_rate(&old, &next);
        }
        next
    }

    #[cold]
    fn change_rate(&mut self, old: &Tuning, next: &Tuning) {
        // Nonlinearity moves the numerator only.
        transfer(&mut self.mid, &old.mid, &next.mid);
        transfer(&mut self.side, &old.side, &next.side);
        for channel in &mut self.isolated {
            transfer(channel, &old.isolated, &next.isolated);
        }
    }

    pub fn correction(&mut self, input: [f64; 2], tuning: &Tuning) -> [f64; 2] {
        if self.previous.is_none_or(|p| p[0] <= DESIGN) {
            self.correction_at::<false>(input, tuning)
        } else {
            self.correction_at::<true>(input, tuning)
        }
    }

    fn correction_at<const EXTENDED: bool>(
        &mut self,
        input: [f64; 2],
        tuning: &Tuning,
    ) -> [f64; 2] {
        let mid = input[0] + input[1];
        let side = input[0] - input[1];
        let [m2, m7, m10] = tuning.filter::<_, EXTENDED>(&mut self.mid, &tuning.mid, mid);
        let [s3, s5] = tuning.filter::<_, EXTENDED>(&mut self.side, &tuning.side, side);
        let center = (m2 - m7 * 2.0 - m10 * 2.0) * tuning.mid_depth;
        let spread = (s3 * 2.0 - s5 * 5.0 + side * tuning.side_depth) * tuning.side_depth;
        let correction = [(center + spread) / 2.0, (center - spread) / 2.0];
        std::array::from_fn(|ch| {
            let isolated = input[ch] - mid * 0.5;
            let [low, high] =
                tuning.filter::<_, EXTENDED>(&mut self.isolated[ch], &tuning.isolated, isolated);
            correction[ch] + (low + high * 3.0) * tuning.side_depth
        })
    }
}

fn transfer<const N: usize>(states: &mut [Lane; N], old: &[Band; N], next: &[Band; N]) {
    for i in 0..N {
        Feedback::transfer(
            old[i].peak.feedback,
            next[i].peak.feedback,
            std::slice::from_mut(&mut states[i].peak),
        );
        if next[i].tail.feedforward[0] == 0. {
            states[i].tail = TransposedState::default();
        } else {
            Feedback::transfer(
                old[i].tail.feedback,
                next[i].tail.feedback,
                std::slice::from_mut(&mut states[i].tail),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rounding_change_to_the_host_rate_keeps_the_filter_history() {
        let mut held = Spatial::default();
        let mut edited = Spatial::default();
        for rate in [48_000_f64, 96_000., 192_000.] {
            let same = held.prepare(rate, 1., 1., 0., 1.);
            for i in 0..1024 {
                let host = if i % 2 == 0 { rate } else { rate.next_down() };
                let varying = edited.prepare(host, 1., 1., 0., 1.);
                let input = [(f64::from(i) * 0.35).cos(), (f64::from(i) * 0.71).sin()];
                let a = held.correction(input, &same);
                let b = edited.correction(input, &varying);
                for ch in 0..2 {
                    assert!((a[ch] - b[ch]).abs() < 1e-10);
                }
            }
        }
    }

    #[test]
    fn isolated_filters_cancel_for_equal_inputs_even_when_driven() {
        let mut spatial = Spatial::default();
        let settings = spatial.prepare(44100.0, 0.0, 1.0, 0.5, 1.0);
        for value in [0.1, 0.5, -0.5, 0.0] {
            assert_eq!(spatial.correction([value; 2], &settings), [0.0; 2]);
        }
    }

    #[test]
    fn linear_correction_preserves_anti_phase() {
        let mut spatial = Spatial::default();
        let settings = spatial.prepare(96000.0, 0.55, 0.65, 0.5, 0.0);
        for value in [0.75, -0.2, 0.0, 0.0] {
            let [l, r] = spatial.correction([value, -value], &settings);
            assert_eq!(l, -r);
        }
    }
}
