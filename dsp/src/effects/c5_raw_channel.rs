//! C5RawChannel · Airwindows (MIT)
use crate::console;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("C5RawChannel", "rsconn", &[Parameter::new("Center", 0.0)]);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    delta: [console::Difference; 2],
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
        let centering = 1.0 - (f64::from(params[0]) * 0.5).powf(5.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                crate::clip::sine(self.delta[i].raw(input[i], centering, console::curve::arcsine))
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
