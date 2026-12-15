//! Console4Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Console4Channel", "rsconh", &[Parameter::new("Trim", 1.0)]);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    gain: console::Chase,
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
        self.gain.set(f64::from(params[0]));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let output = input.map(|x| {
                let driven = x * gain;
                driven - console::curve::cubic(driven)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
