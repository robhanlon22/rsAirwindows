//! Hype · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("Hype", "rshype", &[]);

use crate::console8::{self, Curvature, Response};

#[derive(Default)]
struct State {
    channels: [Curvature; 2],
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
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
