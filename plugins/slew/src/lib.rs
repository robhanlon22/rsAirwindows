//! Slew · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Slew", "rsslew", &[Parameter::new("Clamping", 0.0)]);

use airwindows_dsp::slew;

#[derive(Default)]
struct State {
    last: [f64; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let threshold = slew::threshold(params[0], math::scale(rate));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            self.last = std::array::from_fn(|i| {
                slew::limit(input[i], self.last[i], input[i] - self.last[i], threshold)
            });
            let frame = self.last;
            [*l, *r] = frame;
        }
    }
}
