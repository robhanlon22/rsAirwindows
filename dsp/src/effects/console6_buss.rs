//! Console6Buss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Console6Buss", "rsconp", &[Parameter::new("Input", 1.0)]);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
}

// Rationalized inverse of Console6Channel, stable close to silence.
fn decode(x: f64) -> f64 {
    let limited = x.clamp(-1.0, 1.0);
    limited / (1.0 + (1.0 - limited.abs()).sqrt())
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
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
