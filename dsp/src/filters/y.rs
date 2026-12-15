//! Y filters compress the signal before the resonant section and expand
//! it afterward. YNot switches settings immediately at a block boundary.
use super::{Coefficients, Response, Section, lowpass, tune_pair};
use crate::{Kernel, Precision, biquad::Stereo, math, noise, ramp};

trait YResponse: Response {
    const RESONANCE_FLOOR: f64 = 0.5571;
}

impl YResponse for super::Lowpass {}
impl YResponse for super::Highpass {}
impl YResponse for super::Bandpass {}
impl YResponse for super::Notch {
    const RESONANCE_FLOOR: f64 = 0.0001;
}

#[derive(Debug, Clone, Copy)]
struct Settings {
    input: f64,
    output: f64,
    power: f64,
    coefficients: Coefficients,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            input: 0.1,
            output: 1.0,
            power: 1.0,
            coefficients: Coefficients::default(),
        }
    }
}

impl Settings {
    fn new<R: YResponse>(rate: f64, params: &[f32; 6]) -> Self {
        let [gain, frequency, resonance, edge, output, _] = params.map(f64::from);
        let cutoff = (frequency.powf(3.0) * 20000.0).max(15.0) / rate;
        Self {
            input: gain * 10.0,
            output,
            power: (edge + 0.9).powf(4.0),
            coefficients: Coefficients::tune::<R>(
                cutoff,
                resonance.powf(2.0) * 15.0 + R::RESONANCE_FLOOR,
            ),
        }
    }

    fn interpolate(self, target: Self, ramp: ramp::Ramp) -> Self {
        Self {
            input: ramp.between(self.input, target.input),
            output: ramp.between(self.output, target.output),
            power: ramp.between(self.power, target.power),
            coefficients: self.coefficients.interpolate(target.coefficients, ramp),
        }
    }
}

fn shape(sample: f64, power: f64) -> f64 {
    if sample.abs() > 1.0 {
        sample.signum()
    } else if sample > 0.0 {
        1.0 - (1.0 - sample).powf(power)
    } else if sample < 0.0 {
        -1.0 + (1.0 + sample).powf(power)
    } else {
        sample
    }
}

#[derive(Debug, Default)]
pub struct Filter<R, const SMOOTH: bool> {
    previous: Settings,
    ultrasonic: [Stereo; 2],
    resonant: Section,
    noise: noise::Stereo,
    response: std::marker::PhantomData<R>,
}

impl<R, const SMOOTH: bool> Filter<R, SMOOTH> {
    fn process(&mut self, dry: [f64; 2], settings: Settings) -> [f64; 2] {
        let [pre, post] = &mut self.ultrasonic;
        let input = lowpass(pre, dry.map(|x| x * settings.input));
        let encoded = input.map(|x| shape(x, settings.power));
        let filtered = self
            .resonant
            .filter::<false>(encoded, settings.coefficients);
        self.resonant.bound::<4096>();
        let decoded = filtered.map(|x| shape(x, 1.0 / settings.power) * settings.output);
        lowpass(post, decoded)
    }
}

impl<R: YResponse, const SMOOTH: bool> Kernel<6> for Filter<R, SMOOTH> {
    #[expect(
        clippy::approx_constant,
        reason = "Preserve the original rounded filter resonance"
    )]
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let target = Settings::new::<R>(rate, params);
        let wet = f64::from(params[5]);
        tune_pair(&mut self.ultrasonic, 20000.0 / rate, 0.7071);
        for (l, r, ramp) in ramp::frames(left, right) {
            let dry = self.noise.input(*l, *r);
            let settings = if SMOOTH {
                self.previous.interpolate(target, ramp)
            } else {
                target
            };
            let processed = self.process(dry, settings);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
        self.previous = target;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::{Lowpass, Notch};

    #[test]
    fn notch_opens_a_wider_stop_band_at_zero_resonance() {
        let params = [0.1, 0.5, 0.0, 0.1, 1.0, 1.0];
        let notch = Settings::new::<Notch>(44100.0, &params);
        let low = Settings::new::<Lowpass>(44100.0, &params);
        let k = (std::f64::consts::PI * (2500.0 / 44100.0)).tan();
        let expected = (1.0 + k * k) / (1.0 + k / 0.0001 + k * k);
        assert!((notch.coefficients.feedforward[0] - expected).abs() < 1e-15);
        assert!(notch.coefficients.feedforward[0] < low.coefficients.feedforward[0]);
    }
}
