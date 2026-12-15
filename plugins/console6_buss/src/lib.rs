//! Console6Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Console6Buss", "rsconp", &[Parameter::new("Input", 1.0)]);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

// Rationalized inverse of Console6Channel, stable close to silence.
fn decode(x: f64) -> f64 {
    let limited = x.clamp(-1.0, 1.0);
    limited / (1.0 + (1.0 - limited.abs()).sqrt())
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
        let gain = f64::from(params[0]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(|x| decode(x * gain));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
