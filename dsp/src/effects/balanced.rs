//! Balanced · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Balanced",
    "rsbala",
    &[Parameter::new("BitShift", 0.0)
        .curve(|x| (x * 8.0).trunc())
        .unit("bits")],
);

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
        let gain = 2.0_f64.powi((params[0] * 8.0) as i32 - 1);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let side = (a - b) * gain;
            [*l, *r] = self.noise.output([side; 2], precision);
        }
    }
}
