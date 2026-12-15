//! PurestSaturation · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::purest;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestSaturation",
    "rspusa",
    &[Parameter::new("Input", 0.1), Parameter::new("Output", 1.0)],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

fn saturate(sample: f64) -> f64 {
    purest::series(
        sample.clamp(-2.032610446872596, 2.032610446872596),
        [
            -0.125,
            0.0078125,
            -0.000244140625,
            3.814697265625e-06,
            -2.9802322387695312e-08,
        ],
    )
}

// Unlike most effects, PurestSaturation applies dither at both precisions.
fn dither(x: &mut f64, seed: u32, precision: Precision) {
    let (sample, weight) = if precision.is_single() {
        (f64::from(*x as f32), 5.5e-36)
    } else {
        (*x, 1.1e-44)
    };
    let exponent = noise::exponent(sample);
    *x += (f64::from(seed) - 2147483647.0) * weight * 2_f64.powf(f64::from(exponent + 62));
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, trim] = params.map(f64::from);
        let drive = drive * 10.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut output = input.map(|x| saturate(x * drive) * trim);
            self.noise.advance();
            dither(&mut output[0], self.noise.left, precision);
            dither(&mut output[1], self.noise.right, precision);
            [*l, *r] = output;
        }
    }
}
