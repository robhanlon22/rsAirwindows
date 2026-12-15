//! Balanced · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Balanced",
    "rsbala",
    &[Parameter::new("BitShift", 0.0).curve(shift).unit("bits")],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

fn shift(value: f64) -> f64 {
    (value * 8.0).trunc()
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
        let gain = 2.0_f64.powi(shift(f64::from(params[0])) as i32 - 1);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let side = (a - b) * gain;
            [*l, *r] = self.noise.output([side; 2], precision);
        }
    }
}
