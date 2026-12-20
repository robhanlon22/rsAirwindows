//! Air3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, air, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 2, air::Foreground, 44100>,
        2,
    >,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [air::Predictor; 2],
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let gains = air::Gains::new(params[0], params[1], 1.);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let output = std::array::from_fn(|i| self.channels[i].process(input[i], &gains));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
