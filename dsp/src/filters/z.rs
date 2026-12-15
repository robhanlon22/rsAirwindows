//! Z2 cascades four resonant sections. The first runs continuously and its
//! mix controls the entire processed path. Unused later stages retain history.
use super::{Coefficients, Response, Section, lowpass, tune_pair};
use crate::{Kernel, Precision, biquad::Stereo, math, noise, ramp};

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

impl Default for Settings {
    fn default() -> Self {
        Self {
            input: 0.1,
            output: 1.0,
            depth: 0.5,
            coefficients: Coefficients::default(),
        }
    }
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

    fn interpolate(self, target: Self, ramp: ramp::Ramp) -> Self {
        Self {
            input: ramp.between(self.input, target.input),
            output: ramp.between(self.output, target.output),
            depth: ramp.between(self.depth, target.depth),
            coefficients: self.coefficients.interpolate(target.coefficients, ramp),
        }
    }
}

#[derive(Debug, Default)]
pub struct Filter<R> {
    stages: [Section; 4],
    previous: Settings,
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
    ) -> [f64; 2] {
        let mut signal = self.stages[0].filter_clipped(input.map(|x| x / clip), coefficients);
        for (stage, &wet) in self.stages[1..].iter_mut().zip(&levels[1..]) {
            if wet == 0.0 {
                break;
            }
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
        let shaped = lowpass(pre, input).map(soft_clip);
        lowpass(post, shaped)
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
        let control = f64::from(params[1]);
        let frequency = R::frequency(control, rate);
        let target = Settings::new::<R>(frequency, params);
        let clip = R::clip_factor(control);
        let trim = 0.1 + 3.712 * frequency;
        self.output.tune(rate);
        for (l, r, ramp) in ramp::frames(left, right) {
            let dry = self.noise.input(*l, *r);
            let settings = self.previous.interpolate(target, ramp);
            let levels = math::stage_mix(settings.depth);
            let input = dry.map(|x| (x * settings.input).clamp(-1.0, 1.0) * trim);
            let filtered = self.cascade(input, settings.coefficients, levels, clip);
            let output = self.output.process(filtered).map(|x| x * settings.output);
            [*l, *r] = self
                .noise
                .output(math::mix(dry, output, levels[0]), precision);
        }
        self.previous = target;
    }
}

#[cfg(test)]
mod tests {
    use super::{Coefficients, Filter};

    #[test]
    fn inactive_sections_keep_their_feedback_and_active_ones_clip_it() {
        let mut state = Filter::<()>::default();
        let coefficients = Coefficients {
            feedforward: [4.0, 0.0, 0.0],
            feedback: [-0.5, 0.0],
        };
        state.cascade([1.0, -1.0], coefficients, [1.0; 4], 1.0);
        let tail = state.stages[3].history;
        assert_eq!(
            tail.map(|state| [state.z1, state.z2]),
            [[0.5, 0.0], [-0.5, 0.0]]
        );
        state.cascade([0.0; 2], coefficients, [0.0; 4], 1.0);
        assert_eq!(state.stages[3].history, tail);
        assert_eq!(
            state.stages[0].history.map(|state| [state.z1, state.z2]),
            [[0.25, 0.0], [-0.25, 0.0]]
        );
    }
}
