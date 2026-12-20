//! Y filters compress the signal before the resonant section and expand
//! it afterward. Both families glide the frequency and resonance controls
//! together before computing a stable pair of poles. The Y series still
//! interpolates gain and exponent after their curves. The YNot series
//! smooths all six normalized controls before their curves.
use super::{Coefficients, MovingSection, Response, UltrasonicPair};
use crate::{Kernel, Precision, math, noise, ramp};

/// The fixed pair of 20 kHz filters, compander and resonant feedback are
/// one network. A host-rate dry path avoids filtering the parallel signal.
pub type Smoothed<R> = ramp::Retraced<crate::resample::Wet<Filter<R, 3>, 6, 5>, 6, 0b100110>;
pub type Immediate<R> = ramp::Continuous<crate::resample::Wet<Filter<R, 0>, 6, 5>, 6>;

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

    fn smooth(self, controls: &mut [ramp::Level], rate: f64) -> Self {
        if controls.is_empty() {
            return self;
        }
        let mut settings = self;
        for (param, state) in [
            &mut settings.input,
            &mut settings.output,
            &mut settings.power,
        ]
        .into_iter()
        .zip(controls)
        {
            *param = state.follow(*param, rate);
        }
        settings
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

#[derive(Debug)]
pub struct Filter<R, const N: usize> {
    controls: [ramp::Level; N],
    ultrasonic: UltrasonicPair,
    resonant: MovingSection,
    noise: noise::Stereo,
    response: std::marker::PhantomData<R>,
}

impl<R, const N: usize> Default for Filter<R, N> {
    fn default() -> Self {
        const {
            assert!(N == 3 || N == 0);
        }
        Self {
            controls: std::array::from_fn(|_| ramp::Level::default()),
            ultrasonic: Default::default(),
            resonant: Default::default(),
            noise: Default::default(),
            response: std::marker::PhantomData,
        }
    }
}

impl<R, const N: usize> Filter<R, N> {
    fn process(&mut self, dry: [f64; 2], settings: Settings) -> [f64; 2] {
        let input = self.ultrasonic.before(dry.map(|x| x * settings.input));
        let encoded = input.map(|x| shape(x, settings.power));
        let filtered = self.resonant.state.filter(encoded, settings.coefficients);
        self.resonant.state.bound::<4096>();
        let decoded = filtered.map(|x| shape(x, 1.0 / settings.power) * settings.output);
        self.ultrasonic.after(decoded)
    }
}

impl<R: YResponse, const N: usize> Kernel<6> for Filter<R, N> {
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
        // All gain and exponent motion occurs outside the resonator.
        // A block with no samples must not project a ringing section.
        if !left.is_empty() {
            self.resonant.retune(target.coefficients);
        }
        let wet = f64::from(params[5]);
        self.ultrasonic.tune(20000.0 / rate, 0.7071);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let settings = target.smooth(&mut self.controls, rate);
            let processed = self.process(dry, settings);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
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
