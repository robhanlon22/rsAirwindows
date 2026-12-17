//! Slew4 · Airwindows (MIT)
//!
//! The detector sees two samples ahead of the signal entering the filters.
//! Each channel computes and applies its own fractional filter depth.
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, slew};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// Preserve Airwindows' rounded reciprocals for the 2, 4, …, 18 tap windows.
const GAINS: [f64; slew::MAX_DEPTH] = [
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
    detector: slew::Curvature,
    history: [f64; TAPS],
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            detector: slew::Curvature::default(),
            history: [0.0; TAPS],
        }
    }
}

impl Channel {
    fn process(&mut self, input: f64, amount: f64, slots: &[usize; slew::MAX_DEPTH]) -> f64 {
        let (sample, depth) = self.detector.push(input, amount);
        self.filter(sample, slots, depth)
    }

    fn filter(&mut self, mut sample: f64, slots: &[usize; slew::MAX_DEPTH], depth: f64) -> f64 {
        let full = depth.floor() as usize;
        let fraction = depth - full as f64;
        let mut partial = 0.0;
        let mut remaining = self.history.as_mut_slice();

        for (stage, &gain) in GAINS.iter().enumerate() {
            let width = 2 * (stage + 1);
            let (window, tail) = remaining.split_at_mut(width);
            remaining = tail;
            // Warm every unused stage with the last fully filtered sample.
            window[slots[stage]] = sample;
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

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    cursors: [usize; slew::MAX_DEPTH],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.history.fill(0.);
            channel.detector = slew::Curvature::default();
        }
        self.noise = noise::Stereo::default();
        self.cursors.fill(0);
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let amount = slew::depth_scale(params[0], sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame =
                std::array::from_fn(|ch| self.channels[ch].process(dry[ch], amount, &self.cursors));
            [*l, *r] = self.noise.output(frame, precision);
            slew::advance_windows(&mut self.cursors);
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
        for precision in [
            airwindows_dsp::Precision::Double,
            airwindows_dsp::Precision::Single,
        ] {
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
            for precision in [
                airwindows_dsp::Precision::Double,
                airwindows_dsp::Precision::Single,
            ] {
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

    #[test]
    fn alternating_samples_cancel_across_complete_window_cycles() {
        let mut state = State::default();
        let wave: [f64; 1008] = std::array::from_fn(|i| if i % 2 == 0 { 0.125 } else { -0.125 });
        // Five blocks span the common period of all nine windows.
        for block in 0..11 {
            let mut left = wave;
            let mut right = wave.map(|x| -x);
            state.render(Precision::Double, 44_100., &[0.375], &mut left, &mut right);
            if block > 0 {
                assert!(left.iter().chain(&right).all(|&x| x == 0.));
            }
        }
    }
}
