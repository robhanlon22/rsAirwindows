//! PurestWarm2 · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, biquad, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestWarm2",
    "rspuwn",
    &[
        Parameter::new("Dry/Pos", 0.0),
        Parameter::new("Dry/Neg", 0.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

fn warm(sample: f64, amount: f64) -> f64 {
    (sample * 1.57079634 * amount).sin() / 1.57079634 + sample * (1.0 - amount)
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [positive, negative] = params.map(f64::from);
        // The original resets its ultrasonic filter at each block boundary.
        let mut lowpass = biquad::Stereo {
            freq: (25000.0 / rate).min(0.49),
            reso: 0.70710678,
            ..Default::default()
        };
        lowpass.tune_lowpass();

        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let filtered = [lowpass.left(input[0]), lowpass.right(input[1])];
            let output = filtered.map(|mut x| {
                if x > 0.0 {
                    x = warm(x, positive);
                }
                if x < 0.0 {
                    x = warm(x, negative);
                }
                x
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
