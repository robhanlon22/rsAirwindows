//! Kalman · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::kalman::Predictor, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 2, State, 44100>,
        2,
    >,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    filter: [Predictor; 2],
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Direct<2> for State {
    fn direct(input: [f64; 2], params: &[f32; 2]) -> [f64; 2] {
        let gain = (2. - 2. * f64::from(params[1])).min(1.);
        input.map(|x| x * gain)
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [amount, mix] = params.map(f64::from);
        let coefficient = 1.0 - amount.powf(2.0);
        let wet = mix * 2.0 - 1.0;
        let dry = (2.0 - mix * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                let estimate = self.filter[ch].process(input[ch], coefficient);
                input[ch] * dry + estimate * wet * 0.777
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
