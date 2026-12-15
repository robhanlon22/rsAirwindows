//! PurestWarm3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::{curve::bias, purest::Compensation};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestWarm3", "rspuwo", &[Parameter::new("Asym", 0.5)]);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    compensation: [Compensation; 2],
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
        let asymmetry = (f64::from(params[0]) - 0.5) * 8.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = if asymmetry == 0.0 {
                input
            } else {
                std::array::from_fn(|i| {
                    self.compensation[i].apply(input[i], bias(input[i], asymmetry))
                })
            };
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
