//! Z2 cascades four resonant sections. The first runs continuously and its
//! mix controls the entire processed path. Short depth changes keep feedback.
use super::{Coefficients, Feedback, Response, UltrasonicPair};
use crate::{Kernel, Precision, biquad::TransposedState, math, noise, stages};

/// The first quarter of the squared pole control crossfades between
/// the direct signal and the entire clipped cascade. The remaining three
/// quarters engage additional stages inside the wet signal.
pub type Clocked<T> = crate::resample::Calibrated<T, 4, DepthMix>;
pub type Immediate<T> = crate::resample::SteppedWet<T, 4, 3, DepthMix, true>;

#[derive(Debug, Default)]
pub struct DepthMix;

impl crate::resample::Direct<4> for DepthMix {
    fn direct(input: [f64; 2], params: &[f32; 4]) -> [f64; 2] {
        let [wet, ..] = math::stage_mix::<4>(f64::from(params[3]).powf(2.));
        input.map(|x| x * (1. - wet))
    }
}

pub trait Tuning: Default + Send {
    type Response: Response;

    fn frequency(control: f64, rate: f64) -> f64;
    fn clip_factor(control: f64) -> f64;
    const RESONANCE: f64;
}

#[derive(Debug, Clone, Copy)]
struct Settings {
    input: f64,
    output: f64,
    depth: f64,
    coefficients: Coefficients,
}

impl Settings {
    fn new<R: Tuning>(frequency: f64, params: &[f32; 4]) -> Self {
        let [input, _, output, poles] = params.map(f64::from);
        let gain = input * 10.0;
        let squared = gain * gain;
        Self {
            input: squared * squared,
            output: output * 10.0,
            depth: poles.powf(2.0),
            coefficients: Coefficients::tune::<R::Response>(frequency, R::RESONANCE),
        }
    }
}

#[derive(Debug, Default)]
pub struct Filter<R> {
    stages: [[TransposedState; 2]; 4],
    // Slot zero covers the entire active cascade. The other slots keep
    // the exact poles that were active when a section was suspended.
    poles: [Feedback; 4],
    depth: stages::DampedDepth<4, 2>,
    silence: stages::StereoSilence,
    output: Output,
    noise: noise::Stereo,
    response: std::marker::PhantomData<R>,
}

fn soft_clip(sample: f64) -> f64 {
    let x = sample.clamp(-1.0, 1.0);
    x - x * x * x * x * x * 0.1768
}

impl<R> Filter<R> {
    // Only a depth change can bring a suspended stage back. Until then,
    // accumulate the same quiet time in one block and move the active
    // cascade's poles once, before the first sample at the new tuning.
    fn prepare(
        &mut self,
        coefficients: Coefficients,
        levels: [f64; 4],
        frames: usize,
        quiet: [usize; 2],
    ) -> usize {
        let count = 1 + stages::count(&levels[1..]);
        let previous = self.depth.active_count();
        if let Some((idle, missed)) = self.depth.advance(count, frames, quiet, |i| {
            self.stages[i] = Default::default();
            self.poles[i] = Feedback::default();
        }) {
            for i in idle {
                if let Some(radius) = self.poles[i].radius() {
                    for (z, frames) in self.stages[i].iter_mut().zip(missed) {
                        if frames > 0 {
                            z.decay(radius.powi(frames as i32));
                        }
                    }
                }
            }
        }
        if count < previous {
            let old = self.poles[0].clone();
            self.poles[count..previous].fill(old);
        }
        let common = count.min(previous.max(1));
        self.poles[0].retune(coefficients, self.stages[..common].as_flattened_mut());
        for i in common..count {
            self.poles[i].retune(coefficients, &mut self.stages[i]);
        }
        count
    }

    #[inline]
    fn cascade(
        &mut self,
        input: [f64; 2],
        coefficients: Coefficients,
        levels: [f64; 4],
        clip: f64,
        count: usize,
    ) -> [f64; 2] {
        let filter = |stage: &mut [TransposedState; 2], x: [f64; 2]| {
            std::array::from_fn(|i| {
                stage[i].filter_with(x[i] / clip, coefficients, |x| x.clamp(-1.0, 1.0))
            })
        };
        let mut signal = filter(&mut self.stages[0], input);
        for (stage, &wet) in self.stages[1..count].iter_mut().zip(&levels[1..]) {
            let filtered = filter(stage, signal);
            signal = std::array::from_fn(|i| filtered[i] * wet + signal[i] * (1.0 - wet));
        }
        signal.map(|x| x / clip)
    }
}

/// DC blocker and two fixed ultrasonic filters around the Z-series shaper.
/// This path uses transposed sections, unlike the original direct-form Z.
#[derive(Debug, Default)]
pub struct Output {
    dc: [f64; 2],
    ultrasonic: UltrasonicPair,
    amount: f64,
}
impl Output {
    pub fn tune(&mut self, rate: f64) {
        self.amount = 0.00069 / math::scale(rate);
        self.ultrasonic.tune(15500. / rate, 0.935);
    }

    fn remove_dc(&mut self, input: [f64; 2], amount: f64) -> [f64; 2] {
        std::array::from_fn(|i| {
            let average = &mut self.dc[i];
            if average.abs() < 1.18e-37 {
                *average = 0.0;
            }
            *average = *average * (1.0 - amount) + input[i] * amount;
            input[i] - *average
        })
    }

    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let input = self.remove_dc(input, self.amount);
        let shaped = self.ultrasonic.before(input).map(soft_clip);
        self.ultrasonic.after(shaped)
    }
}

impl<R: Tuning> Kernel<4> for Filter<R> {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // All four controls arrive on the same two-ms trajectory. This
        // keeps trim and clipping in step with the resonant sections,
        // including when an edit arrives at the end of a callback.
        let control = f64::from(params[1]);
        let design = R::frequency(control, 44100.);
        let frequency = design / math::scale(rate);
        let settings = Settings::new::<R>(frequency, params);
        let clip = R::clip_factor(control);
        let trim = 0.1 + 3.712 * design;
        self.output.tune(rate);
        if left.is_empty() {
            return;
        }
        let levels = math::stage_mix(settings.depth);
        let quiet = self.silence.count_block([left, right]);
        let count = self.prepare(settings.coefficients, levels, left.len(), quiet);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let input = dry.map(|x| (x * settings.input).clamp(-1.0, 1.0) * trim);
            let filtered = self.cascade(input, settings.coefficients, levels, clip, count);
            let output = self.output.process(filtered).map(|x| x * settings.output);
            [*l, *r] = self
                .noise
                .output(math::mix(dry, output, levels[0]), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Coefficients, Filter};

    #[test]
    fn grouped_poles_keep_the_tuning_of_each_suspended_section() {
        use crate::{
            biquad::TransposedState,
            filters::{Feedback, Lowpass},
            stages::{DampedDepth, StereoSilence},
        };
        let mut state = Filter::<()>::default();
        let mut poles: [Feedback; 4] = Default::default();
        let mut phases = [[TransposedState::default(); 2]; 4];
        let mut depth = DampedDepth::<4, 2>::default();
        let mut silence = StereoSilence::default();
        for (block, (cutoff, control, len)) in [
            (0.4, 1., 220),
            (0.02, 0.31, 67),
            (0.09, 0.65, 36),
            (0.21, 1., 127),
            (0.3, 0.49, 1),
            (0.04, 0.79, 2031),
            (0.018, 0.14, 158),
            (0.27, 1., 357),
            (0.01, 0., 2048),
            (0.007, 1., 393),
        ]
        .into_iter()
        .enumerate()
        {
            let coefficients = Coefficients::tune::<Lowpass>(cutoff, 0.91);
            let levels = crate::math::stage_mix(control);
            let clip = 0.78;
            let left: Vec<_> = (0..len)
                .map(|i| {
                    if block < 4 || block == 9 {
                        (f64::from(i) * 0.123).sin()
                    } else {
                        0.
                    }
                })
                .collect();
            let right: Vec<_> = (0..len)
                .map(|i| {
                    if block < 5 || block == 7 {
                        (f64::from(i) * 0.17).cos()
                    } else {
                        -0.
                    }
                })
                .collect();
            let quiet = state.silence.count_block([&left, &right]);
            let count = state.prepare(coefficients, levels, left.len(), quiet);
            for (l, r) in left.into_iter().zip(right) {
                let quiet = silence.count_frame([l, r]);
                if let Some((idle, missed)) = depth.advance(count, 1, quiet, |i| {
                    poles[i] = Default::default();
                    phases[i] = Default::default();
                }) {
                    for i in idle {
                        if let Some(radius) = poles[i].radius() {
                            for (phase, ticks) in phases[i].iter_mut().zip(missed) {
                                if ticks > 0 {
                                    phase.decay(radius.powi(ticks as i32));
                                }
                            }
                        }
                    }
                }
                let mut signal = [l, r];
                for i in 0..count {
                    poles[i].retune(coefficients, &mut phases[i]);
                    for (phase, x) in phases[i].iter_mut().zip(&mut signal) {
                        let y = phase.filter_with(*x / clip, coefficients, |x| x.clamp(-1., 1.));
                        *x = if i == 0 {
                            y
                        } else {
                            y * levels[i] + *x * (1. - levels[i])
                        };
                    }
                }
                let expected = signal.map(|x| x / clip);
                let actual = state.cascade([l, r], coefficients, levels, clip, count);
                assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
            }
        }
    }

    #[test]
    fn briefly_inactive_sections_keep_their_feedback_and_active_ones_clip_it() {
        let mut state = Filter::<()>::default();
        let coefficients = Coefficients {
            feedforward: [4.0, 0.0, 0.0],
            feedback: [-0.5, 0.0],
        };
        let count = state.prepare(coefficients, [1.; 4], 1, [0; 2]);
        state.cascade([1.0, -1.0], coefficients, [1.0; 4], 1.0, count);
        let tail = state.stages[3];
        assert_eq!(
            tail.map(|state| [state.z1, state.z2]),
            [[0.5, 0.0], [-0.5, 0.0]]
        );
        let count = state.prepare(coefficients, [0.; 4], 1, [0; 2]);
        state.cascade([0.0; 2], coefficients, [0.0; 4], 1.0, count);
        assert_eq!(state.stages[3], tail);
        assert_eq!(
            state.stages[0].map(|state| [state.z1, state.z2]),
            [[0.25, 0.0], [-0.25, 0.0]]
        );
    }
}
