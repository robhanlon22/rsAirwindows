//! Pafnuty · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, harmonics, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 13>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<13> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 13],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let harmonics = harmonics::Harmonics::<12>::new(params);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(|x| harmonics.process(x));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
