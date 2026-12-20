//! TapeHack · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, trim, wet] = params.map(f64::from);
        let drive = gain * 10.0;
        let pad = trim * 0.9239;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output =
                input.map(|x| clip::soft_saturate(x * drive) * pad * wet + x * (1.0 - wet));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
