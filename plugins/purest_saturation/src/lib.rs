//! PurestSaturation · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::purest, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 2>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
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
        let [drive, trim] = params.map(f64::from);
        let drive = drive * 10.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let output = input.map(|x| purest::saturate(x * drive) * trim);
            [*l, *r] = self.noise.dither_both(output, precision);
        }
    }
}
