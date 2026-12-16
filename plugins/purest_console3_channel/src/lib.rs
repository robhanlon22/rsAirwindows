//! PurestConsole3Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::curve::bit_shift_channel, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(bit_shift_channel);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
