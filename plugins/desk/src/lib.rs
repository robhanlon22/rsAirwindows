//! Desk · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::desk;
use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("Desk", "rsdesk", &[]);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    desks: [desk::Desk; 2],
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let response = desk::Response::new(scale, 0.135, 0.208, 0.333);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output =
                std::array::from_fn(|i| self.desks[i].process(input[i], input[i], &response));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
