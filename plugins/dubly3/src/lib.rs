//! Dubly3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::tape::{Emphasis, Tilt};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dubly3",
    "rsdblx",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Tilt", 0.5),
        Parameter::new("Shape", 0.5),
        Parameter::new("Output", 0.5),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    encoders: [Emphasis; 2],
    decoders: [Emphasis; 2],
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[drive, tilt, shape, pad] = params;
        let eq = Tilt::new(drive, tilt, shape, pad, math::scale(rate));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                let encoded = eq.encode(input[i], &mut self.encoders[i]);
                eq.decode(clip::sine(encoded), &mut self.decoders[i])
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
