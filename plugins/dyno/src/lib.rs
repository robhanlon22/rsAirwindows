//! Dyno · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, distortion::dyno, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 1>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let gain = 10_f64.powf((f64::from(params[0]) * 24.0 - 12.0) / 20.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(|x| dyno(x * gain));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
