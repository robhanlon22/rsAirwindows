//! TapeFat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, tape};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    taps: tape::Fatness,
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
        let [tone, depth] = params.map(f64::from);
        let balance = tone * 2.0 - 1.0;
        let taps = (depth * 29.0 + 3.0).floor() as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = self.taps.process(input, balance, taps);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
