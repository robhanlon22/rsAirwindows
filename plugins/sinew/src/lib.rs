//! Sinew · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Sinew", "rssinw", &[Parameter::new("Sinew", 0.5)]);

use airwindows_dsp::slew;

#[derive(Default)]
struct State {
    last: [f64; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let threshold = (1.0 - f64::from(params[0])).powf(4.0) / math::scale(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let previous = self.last[i];
                let output = slew::sinew(input[i], previous, threshold, input[i]);
                self.last[i] = output.clamp(-1.0, 1.0);
                output
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
