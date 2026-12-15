//! DitherFloat · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DitherFloat",
    "rsdthf",
    &[
        Parameter::new("Offset", 0.0).curve(|x| (x * 32.0).trunc()),
        Parameter::new("Dither", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_offset, control_dither] = params;
        let offset = 2.0_f64.powi((control_offset * 32.0) as i32) - 1.0;
        let blend = f64::from(control_dither);
        for (l, r) in left.iter_mut().zip(right) {
            self.noise.advance();
            *l = round_at_offset(*l, offset, blend, self.noise.left);
            *r = round_at_offset(*r, offset, blend, self.noise.right);
        }
    }
}

fn round_at_offset(input: f64, offset: f64, blend: f64, seed: u32) -> f64 {
    let shifted = input + offset;
    let exponent = noise::exponent(f64::from(shifted as f32));
    let dither = f64::from(seed) * 3.4e-36 * 2.0_f64.powi(exponent + 62) * blend;
    f64::from((shifted + dither) as f32) - offset
}
