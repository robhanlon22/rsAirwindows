//! PurestConsoleBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::curve::arcsine;
use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestConsoleBuss", "rspcob", &[]);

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
            let output = input.map(arcsine);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
