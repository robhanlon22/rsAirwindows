//! Holt2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::holt::Cascade, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 5, State, 44100>,
        5,
        0b11111,
        airwindows_dsp::filters::drive::Cutoff<0, true>,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    forecast: Cascade<8>,
}

impl airwindows_dsp::resample::Direct<5> for State {
    fn direct(input: [f64; 2], params: &[f32; 5]) -> [f64; 2] {
        let gain = 1.
            - f64::from(params[4])
                * (1. - f64::from(params[3]) * (1. - 8. * f64::from(params[2])).max(0.));
        input.map(|x| x * gain)
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, resonance, poles, output, wet] = params.map(f64::from);
        self.forecast.tune(
            frequency,
            resonance * 0.15 + 0.12,
            poles,
            0.0,
            [left, right],
        );
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = self.forecast.process(dry).map(|x| x * output);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
