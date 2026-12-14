//! Slew · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Slew", "rsslew", &[Parameter::new("Clamping", 0.0)]);

use crate::slew;

#[derive(Default)]
struct State {
    last: [f64; 2],
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let threshold = slew::threshold(params[0], crate::math::scale(rate));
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
