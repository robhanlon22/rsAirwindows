//! Console7Crunch · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Console7Crunch",
    "rscont",
    &[Parameter::new("Crunch", 0.39)],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    cascade: console::Cascade,
}

const RESONANCE: [f64; 5] = [0.50623256, 0.56116312, 0.70710678, 1.10134463, 3.19622661];

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.cascade.tune(rate, left.len(), params[0], RESONANCE);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = self.cascade.process(input);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
