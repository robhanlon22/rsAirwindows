//! Slew4 · Airwindows (MIT)
//!
//! The detector sees two samples ahead of the signal entering the filters.
//! Each channel computes and applies its own fractional filter depth.
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, slew};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 1>, metadata::METADATA);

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
#[derive(Default)]
struct Channel {
    detector: slew::Curvature,
    windows: slew::Windows,
}
impl Channel {
    fn process(&mut self, input: f64, amount: f64, timing: &slew::Timing) -> f64 {
        let (mut sample, depth) = self.detector.push(input, amount, timing);
        let full = depth.floor() as usize;
        let fraction = depth - full as f64;
        let mut partial = 0.;
        for (stage, &gain) in GAINS.iter().enumerate() {
            // Warm every unused stage with the last fully filtered sample.
            if stage > full {
                self.windows.warm(stage, sample);
                continue;
            }
            let sum = self.windows.sum(stage, sample, timing);
            if stage < full {
                sample = sum * gain;
            } else {
                // The fractional 18-tap pass has its own rounding upstream.
                let weight = if stage == 8 { 0.0555555 } else { gain };
                partial = sum * weight;
            }
        }
        sample * (1.0 - fraction) + partial * fraction
    }
}

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    timing: slew::Timing,
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.windows.reset();
            channel.detector = Default::default();
        }
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // The original scales detector depth, never the tap spacing.
        // Unity spacing also keeps the detector two host samples ahead.
        self.timing.prepare(44_100.);
        let amount = slew::depth_scale(params[0]) * math::scale(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame =
                std::array::from_fn(|ch| self.channels[ch].process(dry[ch], amount, &self.timing));
            [*l, *r] = self.noise.output(frame, precision);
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
        let delay = 2;
        for rate in [44100., 48000., 96000., 192000.] {
            assert_eq!(desc.latency_at(rate), delay as u32);
            for precision in [
                airwindows_dsp::Precision::Double,
                airwindows_dsp::Precision::Single,
            ] {
                let mut effect = (desc.create)();
                let mut left = [0.; 16];
                left[1] = 0.75;
                let mut right = [0.; 16];
                right[2] = -0.25;
                for (l, r) in left.chunks_mut(2).zip(right.chunks_mut(2)) {
                    if precision.is_single() {
                        effect.process_f32(rate, &[0.0], l, r);
                    } else {
                        effect.process(rate, &[0.0], l, r);
                    }
                }
                for (i, (&l, &r)) in left.iter().zip(&right).enumerate() {
                    let expected_l = if i == 1 + delay { 0.75 } else { 0.0 };
                    let expected_r = if i == 2 + delay { -0.25 } else { 0.0 };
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
