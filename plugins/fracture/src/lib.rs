//! Fracture · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Fracture",
    "rsfrct",
    &[
        Parameter::new("Drive", 0.25).linear(0.0, 4.0),
        Parameter::new("Fracture", 0.5).curve(|x| (x * 2.999).floor() + 1.0),
        Parameter::new("Out Lvl", 1.0).decibels(),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

fn fold_back(x: f64, angle: f64) -> f64 {
    let folded = (x.abs() * angle).min(angle).sin();
    if x > 0.0 { folded } else { -folded }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[drive, fold, pad, wet] = params;
        let gain = f64::from(drive * 4.0);
        let density = gain * gain.abs();
        let angle = (f64::from(fold) * 2.999 + 1.0) * 3.14159265358979;
        let trim = f64::from(pad);
        let wet = f64::from(wet);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output =
                input.map(|x| x * (1.0 - wet) + fold_back(x * density, angle) * trim * wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
