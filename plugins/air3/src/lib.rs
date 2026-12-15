//! Air3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::air;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Air3",
    "rsaiyt",
    &[Parameter::new("Air", 0.5), Parameter::new("Gnd", 0.5)],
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
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let gains = air::Gains::new(params[0], params[1], scale);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| self.channels[i].process(input[i], &gains));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
