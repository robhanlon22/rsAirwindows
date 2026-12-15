//! Hype · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("Hype", "rshype", &[]);

use airwindows_dsp::console8::{self, Curvature, Response};

#[derive(Default)]
struct State {
    channels: [Curvature; 2],
    noise: noise::Stereo,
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
        let stride = console8::stride(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame =
                std::array::from_fn(|i| self.channels[i].shape(input[i], stride, Response::Hype));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
