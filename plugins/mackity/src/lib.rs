//! Mackity · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::mackity::Input;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Mackity",
    "rsmkty",
    &[
        Parameter::new("In Trim", 0.1),
        Parameter::new("Out Pad", 1.0),
    ],
);

#[derive(Default)]
struct State {
    input: Input,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let drive = self.input.tune(params[0], rate);
        let pad = f64::from(params[1]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = self.input.process(input, &drive).map(|x| x * pad);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
