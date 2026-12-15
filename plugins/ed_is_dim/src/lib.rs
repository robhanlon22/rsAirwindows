//! EdIsDim · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, routing};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("EdIsDim", "rseddm", &[Parameter::new("ediS/diM", 0.5)]);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let amount = f64::from(params[0]) * 2.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = routing::decode(input[0] * amount, input[1] * (2.0 - amount));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
