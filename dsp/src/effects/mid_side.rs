//! MidSide · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("MidSide", "rsmdsd", &[Parameter::new("Mid/Side", 0.5)]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let amount = f64::from(params[0]) * 2.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let [mid, side] = crate::routing::sum_difference(input);
            let output = [mid * (2.0 - amount), side * amount];
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
