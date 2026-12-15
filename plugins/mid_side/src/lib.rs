//! MidSide · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, routing};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("MidSide", "rsmdsd", &[Parameter::new("Mid/Side", 0.5)]);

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
            let [mid, side] = routing::sum_difference(input);
            let output = [mid * (2.0 - amount), side * amount];
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
