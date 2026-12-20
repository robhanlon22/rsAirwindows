//! Z2 cascades four resonant sections. The first runs continuously and its
//! mix controls the entire processed path. Short depth changes keep feedback.
use super::{Coefficients, MovingSection, Response, tune_pair};
use crate::{Kernel, Precision, biquad::Stereo, math, noise, stages};

/// The first quarter of the squared pole control crossfades between
/// the direct signal and the entire clipped cascade. The remaining three
/// quarters engage additional stages inside the wet signal.
pub type Clocked<T> = crate::resample::Calibrated<T, 4, DepthMix>;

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
    stages: [MovingSection; 4],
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
    fn cascade(
        &mut self,
        input: [f64; 2],
        coefficients: Coefficients,
        levels: [f64; 4],
        clip: f64,
        quiet: [usize; 2],
    ) -> [f64; 2] {
        let count = 1 + stages::count(&levels[1..]);
        if let Some((idle, missed)) = self.depth.advance(count, 1, quiet, |i| {
            self.stages[i] = MovingSection::default();
        }) {
            for stage in &mut self.stages[idle] {
                stage.release(missed);
            }
        }
        let stages = &mut self.stages[..count];
        let mut signal = stages[0].filter_clipped(input.map(|x| x / clip), coefficients);
        for (stage, &wet) in stages[1..].iter_mut().zip(&levels[1..]) {
            let filtered = stage.filter_clipped(signal.map(|x| x / clip), coefficients);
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
    ultrasonic: [Stereo; 2],
    amount: f64,
}
impl Output {
    pub fn tune(&mut self, rate: f64) {
        self.amount = 0.00069 / math::scale(rate);
        tune_pair(&mut self.ultrasonic, 15500.0 / rate, 0.935);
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
        let [pre, post] = &mut self.ultrasonic;
        let shaped = pre.frame(input).map(soft_clip);
        post.frame(shaped)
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
        let monitor = self.silence.needs_scan([left, right]);
        for (l, r) in left.iter_mut().zip(right) {
            let quiet = if monitor {
                self.silence.count_frame([*l, *r])
            } else {
                [0; 2]
            };
            let dry = self.noise.high_gain_input(*l, *r);
            let levels = math::stage_mix(settings.depth);
            let input = dry.map(|x| (x * settings.input).clamp(-1.0, 1.0) * trim);
            let filtered = self.cascade(input, settings.coefficients, levels, clip, quiet);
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
    fn briefly_inactive_sections_keep_their_feedback_and_active_ones_clip_it() {
        let mut state = Filter::<()>::default();
        let coefficients = Coefficients {
            feedforward: [4.0, 0.0, 0.0],
            feedback: [-0.5, 0.0],
        };
        state.cascade([1.0, -1.0], coefficients, [1.0; 4], 1.0, [0; 2]);
        let tail = state.stages[3].state.history;
        assert_eq!(
            tail.map(|state| [state.z1, state.z2]),
            [[0.5, 0.0], [-0.5, 0.0]]
        );
        state.cascade([0.0; 2], coefficients, [0.0; 4], 1.0, [0; 2]);
        assert_eq!(state.stages[3].state.history, tail);
        assert_eq!(
            state.stages[0]
                .state
                .history
                .map(|state| [state.z1, state.z2]),
            [[0.25, 0.0], [-0.25, 0.0]]
        );
    }
}
