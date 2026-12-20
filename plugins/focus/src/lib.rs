//! Focus · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    biquad::TransposedState,
    distortion::Shaper,
    filters::{Bandpass, Coefficients, Feedback},
    math, noise,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 5, airwindows_dsp::resample::Unity, 44100>,
        5,
        0b11011,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    band: [TransposedState; 2],
    mode: airwindows_dsp::ramp::Crossfade<Shaper>,
    rate: f64,
    feedback: [f64; 2],
    noise: noise::Stereo,
}

struct Settings {
    boost: f64,
    output: f64,
    coefficients: Coefficients,
    shaper: Shaper,
}

impl Settings {
    // Filter once. Only the memoryless transfer curves overlap during a
    // mode change, leaving both the passband and its residual continuous.
    #[inline(never)]
    fn render(
        &self,
        state: &mut State,
        precision: Precision,
        wet: f64,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let dry = state.noise.input(*l, *r);
            let band: [f64; 2] = std::array::from_fn(|i| {
                let x = state.band[i].bandpass(dry[i].sin(), self.coefficients);
                x.clamp(-1., 1.).asin()
            });
            let shaped = state.mode.render(self.shaper, state.rate, |mode| {
                band.map(|x| mode.apply(x * self.boost))
            });
            let output = std::array::from_fn(|i| shaped[i] * self.output + (dry[i] - band[i]));
            [*l, *r] = state.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[boost, focus, mode, output, wet] = params;
        let resonance = (f64::from(focus).powf(3.0) * 2.0).powf(2.0) + 0.0001;
        let settings = Settings {
            boost: 10.0_f64.powf(f64::from(boost) * 12.0 / 20.0),
            output: f64::from(output),
            coefficients: Coefficients::tune::<Bandpass>(3515.775 / rate, resonance),
            shaper: Shaper::new(mode, 1.6),
        };
        if self.rate != rate {
            Feedback::transfer(
                self.feedback,
                settings.coefficients.feedback,
                &mut self.band,
            );
            self.rate = rate;
        }
        self.feedback = settings.coefficients.feedback;
        settings.render(self, precision, f64::from(wet), left, right);
    }
}

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<State, _>(
        &[0., 1., 0., 0., 1.],
        [(44_100, 3), (192_000, 9)],
        1e-06,
    );
}
