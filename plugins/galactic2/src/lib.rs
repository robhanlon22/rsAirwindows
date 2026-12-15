//! Galactic2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    linked::curve::gain_delta,
    math, noise, ramp,
    resample::Interpolator,
    reverb::{self, Banks, four::diffuse},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Galactic2",
    "rsgalb",
    &[
        Parameter::new("Drive", 0.5),
        Parameter::new("Sustain", 0.5),
        Parameter::new("Darken", 0.5),
        Parameter::new("Wetness", 1.0),
    ],
);

type Frame = [f64; 2];

const DELAYS: [[usize; 4]; 4] = [
    [683, 2339, 2381, 887],
    [743, 1823, 1151, 2833],
    [521, 3331, 2851, 1747],
    [3389, 83, 443, 3221],
];
const INPUT: [f64; 5] = [0.858, 0.66, 0.462, 0.264, 0.066];
const OUTPUT: [f64; 5] = [0.924, 0.726, 0.528, 0.33, 0.132];
const INTERNAL: [f64; 4] = [0.792, 0.594, 0.396, 0.198];

/// Even a bypassed averaging stage tracks its input for the next sample.
fn average(sample: f64, previous: &mut f64, active: bool) -> f64 {
    let last = std::mem::replace(previous, sample);
    if active {
        (sample + last) * 0.5
    } else {
        sample
    }
}

#[derive(Debug, Default)]
struct Damping([Frame; 5]);

impl Damping {
    fn process(&mut self, mut frame: Frame, darken: f64, thresholds: [f64; 5]) -> Frame {
        for (previous, threshold) in self.0.iter_mut().zip(thresholds) {
            frame =
                std::array::from_fn(|ch| average(frame[ch], &mut previous[ch], darken > threshold));
        }
        frame
    }
}

#[derive(Debug)]
struct Feedback {
    taps: [f64; 4],
    low: [f64; 4],
    gains: [f64; 2],
}

impl Default for Feedback {
    fn default() -> Self {
        Self {
            taps: [0.0; 4],
            low: [0.0; 4],
            gains: [1.0; 2],
        }
    }
}

impl Feedback {
    fn sends(&mut self, input: f64, regen: f64) -> [f64; 4] {
        let mut taps = self.taps;
        // Only taps 2 and 3 drive the gain followers. Each follower controls
        // a high-pass on both its own tap and its companion two places back.
        for (i, gain) in self.gains.iter_mut().enumerate() {
            let driven = taps[i + 2] * 0.0625 * *gain;
            let updated = *gain + gain_delta(driven);
            *gain = updated.clamp(0.0078125, 1.0);
            taps[i + 2] = driven * 16.0;
            // The cutoff follows the raw detector update. Its fourth power
            // can push the low-pass weight above unity on an overload.
            let amount = ((updated - 1.0) * -7e-05 + 1e-05).min(1.0);
            for tap in [i, i + 2] {
                self.low[tap] = self.low[tap] * (1.0 - amount) + taps[tap] * amount;
                taps[tap] -= self.low[tap];
            }
        }
        taps.map(|sample| input + sample * regen)
    }
}

#[derive(Debug, Default)]
struct Tank {
    input: Damping,
    feedback: [Feedback; 2],
    internal: [Frame; 5],
    output: Damping,
}

impl Tank {
    fn tick(&mut self, banks: &mut Banks<4>, input: Frame, regen: f64, darken: f64) -> Frame {
        let frame = self.input.process(input, darken, INPUT);
        let mut output = [0.0; 2];
        for (ch, stages) in banks.iter_mut().enumerate() {
            let mut taps = self.feedback[ch].sends(frame[ch], regen);
            for (i, stage) in stages.iter_mut().enumerate() {
                if i != 0 {
                    taps = diffuse(taps);
                }
                for (delay, x) in stage.iter_mut().zip(&mut taps) {
                    *x = delay.process(*x);
                }
                taps[1] = average(taps[1], &mut self.internal[i][ch], darken > INTERNAL[i]);
                if i == 0 {
                    taps[2] = average(taps[2], &mut self.internal[4][ch], darken > 0.99);
                }
            }
            self.feedback[ch].taps = diffuse(taps);
            let [a, b, c, d] = taps;
            output[ch] = (a + b + c + d) / 8.0;
        }
        // Only the first return is shared between channels.
        let shared = (self.feedback[0].taps[0] + self.feedback[1].taps[0]) * 0.5;
        for feedback in &mut self.feedback {
            feedback.taps[0] = shared;
        }
        self.output.process(output, darken, OUTPUT)
    }
}

fn decode(x: f64) -> f64 {
    let x = (x * 0.5).clamp(-2.0, 2.0);
    x * 2.0 / (2.8274333882308 - x.abs())
}

#[derive(Debug)]
struct State {
    delays: Banks<4>,
    tank: Tank,
    interpolation: Interpolator,
    final_output: Damping,
    drive: f64,
    wet: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            delays: reverb::delay_banks(DELAYS),
            tank: Tank::default(),
            interpolation: Interpolator::default(),
            final_output: Damping::default(),
            drive: 1.0,
            wet: 0.25,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        reverb::reset_banks(&mut self.delays);
        self.tank = Tank::default();
        self.interpolation = Interpolator::default();
        self.final_output = Damping::default();
        self.drive = 1.0;
        self.wet = 0.25;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, sustain, darken, wetness] = params.map(f64::from);
        self.interpolation.configure(math::scale(sample_rate));
        let drive = drive.powf(4.0);
        let regen = (1.0 - (1.0 - sustain).powf(4.0)) * 0.063;
        let wet = 1.0 - (1.0 - wetness).powf(4.0);
        for (l, r, ramp) in ramp::frames(left, right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let gain = ramp.between(self.drive, drive);
                let input = if gain < 1.0 {
                    dry.map(|x| x * gain)
                } else {
                    dry
                };
                let tail = self.tank.tick(&mut self.delays, input, regen, darken);
                self.interpolation.push(tail);
            }
            let decoded = self.interpolation.frame().map(decode);
            let effect = self.final_output.process(decoded, darken, OUTPUT);
            let mix = ramp.between(self.wet, wet);
            let output = std::array::from_fn(|ch| {
                (effect[ch] * mix + dry[ch] * (1.0 - mix)).clamp(-2.0, 2.0)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
        self.drive = drive;
        self.wet = wet;
    }
}

#[cfg(test)]
mod tests {
    use super::{Feedback, Kernel, Precision, State, average};

    #[test]
    fn overloaded_follower_keeps_both_low_pass_histories_bounded() {
        let taps = [1024.0, -768.0, 1024.0, -768.0];
        let mut feedback = Feedback {
            taps,
            ..Feedback::default()
        };
        feedback.sends(0.0, 0.063);
        for (low, tap) in feedback.low.into_iter().zip(taps) {
            assert!(low.abs() <= tap.abs(), "history {low} from tap {tap}");
        }
    }

    #[test]
    fn overload_leaves_a_finite_reverb_tail() {
        for rate in [44_100.0, 192_000.0] {
            for precision in [Precision::Double, Precision::Single] {
                let mut state = State::default();
                let mut tail_peak = 0.0_f64;
                for block in 0..300 {
                    let (level, params) = if block < 100 {
                        (4096.0, [1.0; 4])
                    } else {
                        (0.0, [0.5, 0.5, 0.5, 1.0])
                    };
                    let mut left = [level; 251];
                    let mut right = [-0.75 * level; 251];
                    state.render(precision, rate, &params, &mut left, &mut right);
                    for sample in left.into_iter().chain(right) {
                        assert!(sample.is_finite(), "{rate} {precision:?} block {block}");
                        if block >= 100 {
                            tail_peak = tail_peak.max(sample.abs());
                        }
                    }
                }
                assert!(tail_peak > 1e-3, "{rate} {precision:?} lost its tail");
            }
        }
    }

    #[test]
    fn bypassed_damping_tracks_the_last_sample() {
        let mut history = 0.0;
        assert_eq!(average(0.25, &mut history, false), 0.25);
        assert_eq!(average(0.75, &mut history, true), 0.5);
    }
}
