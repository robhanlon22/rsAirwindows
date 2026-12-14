//! Slew4 · Airwindows (MIT)
//!
//! The detector sees two samples ahead of the signal entering the filters.
//! Each channel computes and applies its own fractional filter depth.

use crate::{math, Descriptor, Kernel, Parameter};
use std::f64::consts::FRAC_PI_2;

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Slew4", "rsslw4", &[Parameter::new("Compres", 0.5)])
        .with_latency(2);

// Preserve Airwindows' rounded reciprocals for the 2, 4, …, 18 tap windows.
const GAINS: [f64; 9] = [
    0.5,
    0.25,
    0.1666666666,
    0.125,
    0.1,
    0.0833333333,
    0.0714285,
    0.0625,
    0.05555555,
];
const TAPS: usize = GAINS.len() * (GAINS.len() + 1);

struct Channel {
    recent: f64,
    delayed: f64,
    envelope: f64,
    history: [f64; TAPS],
    seed: u32,
}

impl Channel {
    fn new(seed: u32) -> Self {
        Self {
            recent: 0.0,
            delayed: 0.0,
            envelope: 0.0,
            history: [0.0; TAPS],
            seed,
        }
    }

    fn process(
        &mut self,
        input: f64,
        amount: f64,
        position: usize,
        precision: crate::Precision,
    ) -> f64 {
        let input = crate::noise::denormal(input, self.seed);

        let depth = self.track_curvature(input, amount);
        let mut output = self.filter(position, depth);
        self.delayed = self.recent;
        self.recent = input;

        crate::noise::xorshift(&mut self.seed);
        if precision.is_single() {
            crate::noise::dither(&mut output, self.seed, 5.5e-36);
        }
        output
    }

    fn track_curvature(&mut self, input: f64, amount: f64) -> f64 {
        let change = (input - self.recent) - (self.recent - self.delayed);
        self.envelope = (self.envelope + change.abs()) * 0.9;
        (self.envelope.min(FRAC_PI_2).sin() * amount).min(GAINS.len() as f64)
    }

    fn filter(&mut self, position: usize, depth: f64) -> f64 {
        let full = depth.floor() as usize;
        let fraction = depth - full as f64;
        let mut sample = self.delayed;
        let mut partial = 0.0;
        let mut remaining = self.history.as_mut_slice();

        for (stage, &gain) in GAINS.iter().enumerate() {
            let width = 2 * (stage + 1);
            let (window, tail) = remaining.split_at_mut(width);
            remaining = tail;
            // Warm every unused stage with the last fully filtered sample.
            window[position % width] = sample;
            if stage < full {
                sample = window_sum(window) * gain;
            } else if stage == full {
                // The fractional 18-tap pass has its own rounding upstream.
                let weight = if width == 18 { 0.0555555 } else { gain };
                partial = window_sum(window) * weight;
            }
        }
        sample * (1.0 - fraction) + partial * fraction
    }
}

fn window_sum(window: &[f64]) -> f64 {
    // Match the original summation order, including the two independent
    // half-window sums for windows of six samples or more.
    if window.len() <= 4 {
        return window.iter().sum();
    }
    let (a, b) = window.split_at(window.len() / 2);
    a.iter().sum::<f64>() + b.iter().sum::<f64>()
}

struct State {
    left: Channel,
    right: Channel,
    position: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            left: Channel::new(123456789),
            right: Channel::new(987654321),
            position: 0,
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let amount = (f64::from(params[0]) * 0.95).powi(2) * 8.0 * math::scale(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.left.process(*l, amount, self.position, precision);
            *r = self.right.process(*r, amount, self.position, precision);
            self.position += 1;
            if self.position > 619_315_200 {
                self.position = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_choose_depth_independently() {
        let tone: [f64; 512] = std::array::from_fn(|i| 0.05 * (i as f64 * 0.37).sin());
        let transients = std::array::from_fn(|i| if i % 5 == 0 { 0.9 } else { -0.6 });
        for precision in [crate::Precision::Double, crate::Precision::Single] {
            let render = |mut left: [f64; 512], mut right: [f64; 512]| {
                State::default().render(precision, 48000.0, &[0.81], &mut left, &mut right);
                (left, right)
            };
            let (l, r) = render(tone, tone);
            assert_eq!(l, render(tone, transients).0);
            assert_eq!(r, render(transients, tone).1);
        }
    }

    #[test]
    fn lookahead_matches_host_latency_across_buffers() {
        let desc = &DESCRIPTOR;
        for rate in [44100.0, 48000.0, 96000.0, 192000.0] {
            assert_eq!(desc.latency_at(rate), 2);
            for precision in [crate::Precision::Double, crate::Precision::Single] {
                let mut effect = (desc.create)();
                let mut left = [0.0, 0.75, 0.0, 0.0, 0.0, 0.0];
                let mut right = [0.0, 0.0, -0.25, 0.0, 0.0, 0.0];
                for (l, r) in left.chunks_mut(2).zip(right.chunks_mut(2)) {
                    if precision.is_single() {
                        effect.process_f32(rate, &[0.0], l, r);
                    } else {
                        effect.process(rate, &[0.0], l, r);
                    }
                }
                for (i, (&l, &r)) in left.iter().zip(&right).enumerate() {
                    let expected_l = if i == 3 { 0.75 } else { 0.0 };
                    let expected_r = if i == 4 { -0.25 } else { 0.0 };
                    assert!((l - expected_l).abs() < 1e-6 && (r - expected_r).abs() < 1e-6);
                }
            }
        }
    }
}
