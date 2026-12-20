//! Logical4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    linked::butter::release_target_gain,
    math, noise, sag,
    stages::{Depth, StereoSilence},
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 5, 0b01000>, metadata::METADATA);

// The longest supply window is floor(2.42 * 192000 / 44100).
const SPAN: usize = 10;

struct Response {
    retention: f64,
    max_gain: f64,
    rate: f64,
}

impl Response {
    fn stages(speed: f32, scale: f64) -> [Self; 3] {
        let attack = 10.0 / (f64::from(speed * speed) * 99.0 + 1.0).sqrt();
        let first = 0.000782 * attack / scale;
        let second = 0.000819 * attack / scale;
        let third = 0.000857 / scale;
        // The first two banks use the fourfold detector limit of
        // ButterComp. Stage three applies attack only to its new
        // contribution. Allow one unit above its maximum steady
        // gain of ten to preserve the overshoot on asymmetric pulses.
        [
            Response {
                retention: 1.0 - first,
                max_gain: 4.,
                rate: first,
            },
            Response {
                retention: 1.0 - second,
                max_gain: 4.,
                rate: second,
            },
            Response {
                retention: 1.0 - third,
                max_gain: 11.,
                rate: third * attack,
            },
        ]
    }
}

struct Detector {
    target: f64,
    previous: f64,
}
impl Default for Detector {
    fn default() -> Self {
        Self {
            target: 1.0,
            previous: 0.0,
        }
    }
}
impl Detector {
    fn follow(&mut self, x: f64, rate: f64) -> f64 {
        const GOLDEN: f64 = 0.6180339887498949;
        let input = (x * GOLDEN + self.previous * (1.0 - GOLDEN) + 1.0).max(0.001);
        self.previous = x;
        let square = input * input;
        let weight = (rate * (square + 1.0)).min(1.0);
        self.target = self.target * (1.0 - weight) + square * weight;
        (input / 2.0).min(1.0)
    }
}

struct Channel {
    missed: usize,
    supply: sag::Envelope<SPAN>,
    positive: Detector,
    negative: Detector,
    gains: [[f64; 2]; 2],
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            missed: 0,
            supply: sag::Envelope::default(),
            positive: Detector::default(),
            negative: Detector::default(),
            gains: [[1.0; 2]; 2],
        }
    }
}
impl Channel {
    // A single active frame restarts the bypass timer. Recover both
    // lanes for the quiet frames they missed between those visits.
    fn resume(&mut self) {
        let missed = std::mem::take(&mut self.missed);
        if missed == 0 {
            return;
        }
        // Depth already reset the entire channel for a longer gap.
        debug_assert!(missed < airwindows_dsp::stages::HISTORY_FRAMES);
        let retained = math::release(1.).powi(missed as i32);
        for detector in [&mut self.positive, &mut self.negative] {
            detector.previous = noise::flush_tiny(detector.previous * retained);
            detector.target = 1. + (detector.target - 1.) * retained;
        }
        for gain in self.gains.iter_mut().flatten() {
            *gain = 1. + (*gain - 1.) * retained;
        }
    }

    fn sag(&mut self, x: f64, delay: usize) -> f64 {
        let [[ap, an], [bp, bn]] = self.gains;
        let intensity = 0.0445556 - (ap + bp + an + bn) * 0.0033002236853241027;
        self.supply.saturate(x, delay, intensity)
    }
    fn compress(
        &mut self,
        x: f64,
        other: &mut Channel,
        lane: usize,
        response: &Response,
        past_hold: bool,
    ) -> f64 {
        let pos_mix = self.positive.follow(x, response.rate);
        let neg_mix = self.negative.follow(-x, response.rate);
        let polarity = usize::from(x <= 0.0);
        let targets = [self.positive.target, self.negative.target];
        let gain = &mut self.gains[lane][polarity];
        let linked = &mut other.gains[lane][polarity];
        // A sustained signal of one sign can drive the other target
        // to 1e-6. Bound the stored gain on reversal. Bounding the
        // target instead would change ordinary bass transients.
        let demand = (1.0 / targets[polarity]).powf(2.0);
        *gain = (*gain * response.retention + demand * response.rate).min(response.max_gain);
        if *linked > *gain {
            *linked = (*linked + *gain) * 0.5;
        }
        // The positive input guard otherwise leaves the other half
        // of the gain pair frozen during silence.
        if past_hold {
            let idle = polarity ^ 1;
            let release = release_target_gain(targets[idle]);
            let g = &mut self.gains[lane][idle];
            *g = *g * response.retention + release * (1. - response.retention);
        }
        let [pos, neg] = self.gains[lane];
        (x * (pos * pos_mix + neg * neg_mix)).clamp(-36.0, 36.0)
    }
}

#[derive(Default)]
struct State {
    stages: [[Channel; 2]; 3],
    lane: usize,
    depth: Depth<3>,
    window: usize,
    silence: StereoSilence,
    noise: noise::Stereo,
}
impl Kernel<5> for State {
    fn reset(&mut self) {
        for channel in self.stages.iter_mut().flatten() {
            *channel = Channel::default();
        }
        self.lane = 0;
        self.window = 0;
        self.depth = Depth::default();
        self.silence = StereoSilence::default();
        self.noise = noise::Stereo::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[threshold, ratio, speed, makeup, wet] = params;
        let scale = math::scale(rate);
        let drive = 10.0_f64.powf(-(f64::from(threshold) * 40.0 - 20.0) / 20.0);
        let output = 10.0_f64.powf((f64::from(makeup) * 40.0 - 20.0) / 20.0);
        let responses = Response::stages(speed, scale);
        let delay = ((2.42 * scale) as usize).clamp(1, SPAN);
        let depth = ((f64::from(ratio * ratio) * 15.0 + 1.0).sqrt() - 1.0).clamp(0.0, 2.99999);
        let last = depth as usize;
        let blend = depth.fract();
        if delay != self.window {
            // Only a rate change alters the supply window. Rebalance
            // the history before the next update, even during bypass.
            for channel in self.stages.iter_mut().flatten() {
                channel.supply.resize(self.window, delay);
            }
            self.window = delay;
        }
        let active = self.depth.active_count();
        self.depth.advance(last + 1, left.len(), |i| {
            self.stages[i] = Default::default();
        });
        if last + 1 > active {
            for channel in self.stages[active..=last].iter_mut().flatten() {
                channel.resume();
            }
        }
        self.silence.visit(left, right, |l, r, past_hold| {
            let mut frame = self.noise.input(*l, *r);
            let dry = frame.map(|v| f64::from(v as f32));
            let mut previous = dry;
            let mut current = dry;
            for (i, [left_channel, right_channel]) in self.stages[..=last].iter_mut().enumerate() {
                let gain = if i == 0 { drive } else { 1.0 };
                let left_input = left_channel.sag(frame[0], delay) * gain;
                let right_input = right_channel.sag(frame[1], delay) * gain;
                // Both sag calculations precede the cross-linked gain updates.
                frame = [
                    left_channel.compress(
                        left_input,
                        right_channel,
                        self.lane,
                        &responses[i],
                        past_hold[0],
                    ),
                    right_channel.compress(
                        right_input,
                        left_channel,
                        self.lane,
                        &responses[i],
                        past_hold[1],
                    ),
                ];
                previous = current;
                current = frame.map(|v| v / drive);
            }
            for stage in &mut self.stages[last + 1..] {
                for (channel, quiet) in stage.iter_mut().zip(past_hold) {
                    channel.supply.skip(delay);
                    channel.missed = channel.missed.saturating_add(usize::from(quiet));
                }
            }
            self.lane ^= 1;
            let processed = std::array::from_fn(|i| {
                (previous[i] * (1.0 - blend) + current[i] * blend) * output
            });
            [*l, *r] = self
                .noise
                .output(math::mix(dry, processed, f64::from(wet)), precision);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{Kernel, State};
    #[test]
    fn third_stage_tracks_both_positive_detectors() {
        let mut state = State::default();
        state.render(
            airwindows_dsp::Precision::Double,
            44100.0,
            &[0.5, 1.0, 0.2, 0.5, 1.0],
            &mut [-0.25; 32],
            &mut [0.75; 32],
        );
        assert!(state.stages[2][1].positive.target > 1.0);
        assert!(state.stages[2][0].positive.target < 1.0);
    }
}

#[cfg(test)]
mod recovery {
    use super::*;
    #[test]
    fn silence_after_either_polarity_cannot_charge_the_other_gain() {
        for precision in [Precision::Single, Precision::Double] {
            for ratio in [0.4, 0.7, 1.] {
                let mut state = State::default();
                let controls = [0.2, ratio, 0.2, 0.5, 1.];
                state.render(
                    precision,
                    44100.,
                    &controls,
                    &mut vec![-0.75; 4096],
                    &mut vec![0.75; 4096],
                );
                let mut l = vec![0.; 4096];
                let mut r = vec![0.; 4096];
                state.render(precision, 44100., &controls, &mut l, &mut r);
                assert!(l.into_iter().chain(r).all(|v| v.abs() < 1e-5));
                for (stage, limit) in state.stages.iter().zip([4., 4., 11.]) {
                    for ch in stage {
                        assert!(ch.gains.iter().flatten().all(|g| (0.0..=limit).contains(g)));
                    }
                }
            }
        }
    }
    #[test]
    fn a_shorter_supply_window_retires_the_expired_demand() {
        let controls = [0.5, 0.4, 0.2, 0.5, 1.];
        for precision in [Precision::Single, Precision::Double] {
            for input in [0.75, 256.] {
                let mut state = State::default();
                // Only the oldest eight samples of the ten-sample
                // window carry demand. The shorter window excludes all eight.
                state.render(
                    precision,
                    192000.,
                    &controls,
                    &mut [input; 8],
                    &mut [-input; 8],
                );
                state.render(
                    precision,
                    192000.,
                    &controls,
                    &mut [1e-20; 2],
                    &mut [1e-20; 2],
                );
                state.render(
                    precision,
                    44100.,
                    &controls,
                    &mut [1e-20; 2048],
                    &mut [1e-20; 2048],
                );
                // Read the supply curve without driving it. The gain
                // computer can still retain legitimate compression.
                for ch in &mut state.stages[0] {
                    assert_eq!(ch.supply.saturate(0.75, 2, 0.), 0.75f64.sin());
                }
            }
        }
    }
    #[test]
    fn the_fast_third_stage_keeps_the_overshoot_of_a_bass_pulse() {
        let mut state = State::default();
        let controls = [0.2, 1., 0., 0.5, 1.];
        let mut peak = 0_f64;
        for i in 0..16_384 {
            let phase = (f64::from(i) * 55. / 44_100.).fract();
            let pulse = if phase > 0.25 { -0.75 } else { 0.75 };
            state.render(
                Precision::Double,
                44_100.,
                &controls,
                &mut [pulse],
                &mut [pulse],
            );
            let gains = state.stages[2][0].gains;
            peak = gains.into_iter().flatten().fold(peak, f64::max);
        }
        // Measured with the original gain calculation, before recovery.
        assert!((peak - 10.03605072).abs() < 1e-6, "{peak}");
    }

    #[test]
    fn sparse_updates_release_the_unvisited_lane_in_the_quiet_channel() {
        let mut state = State::default();
        let on = [0.5, 0.7, 0.2, 0.5, 1.];
        let off = [0.5, 0.4, 0.2, 0.5, 1.];
        for _ in 0..4 {
            state.render(
                Precision::Double,
                44100.,
                &on,
                &mut [0.75; 1024],
                &mut [0.75; 1024],
            );
        }
        let held = state.stages[1][0].gains[0];
        let right = state.stages[1][1].gains[0];
        assert_ne!(held, [1.; 2]);
        for i in 0..64 {
            state.render(
                Precision::Double,
                44100.,
                &off,
                &mut [0.; 1023],
                &mut [0.75; 1023],
            );
            state.render(Precision::Double, 44100., &on, &mut [0.], &mut [0.75]);
            if i < 2 {
                assert_eq!(state.stages[1][0].gains[0], held);
            }
        }
        // The right lane is still live, so the test also exercises the
        // stereo link. The other lane never sees a live update.
        assert_eq!(state.stages[1][0].gains[0], [1.; 2]);
        assert_eq!(state.stages[1][1].gains[0], right);
    }

    #[test]
    fn disabled_stages_keep_short_pauses_and_release_long_ones() {
        let mut state = State::default();
        let active = [0.5, 1., 0.2, 0.5, 1.];
        let low = [0.5, 0.4, 0.2, 0.5, 1.];
        state.render(
            Precision::Double,
            44100.,
            &active,
            &mut vec![0.75; 4096],
            &mut vec![0.75; 4096],
        );
        let stored = state.stages[1][0].gains[1];
        assert_ne!(stored, [1.; 2]);
        state.render(
            Precision::Double,
            44100.,
            &low,
            &mut [0.; 32],
            &mut [0.; 32],
        );
        state.render(Precision::Double, 44100., &active, &mut [0.01], &mut [0.01]);
        assert_eq!(state.stages[1][0].gains[1], stored);
        state.render(
            Precision::Double,
            44100.,
            &low,
            &mut [0.; 2048],
            &mut [0.; 2048],
        );
        state.render(Precision::Double, 44100., &active, &mut [0.01], &mut [0.01]);
        assert_eq!(state.stages[1][0].gains[0], [1.; 2]);
    }
}
