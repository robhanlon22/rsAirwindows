//! Spiral3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::purest;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Spiral3",
    "rsspi3",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    drive: purest::Fader,
    trim: purest::Fader,
    compensation: [purest::Compensation; 2],
}

fn spiral(x: f64) -> f64 {
    if x == 0.0 {
        return x;
    }
    let x = x.clamp(-1.0, 1.0) * 1.0795;
    purest::channel(x * x.abs()) / x.abs()
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[drive, smooth, trim] = params;
        let timing = purest::timing(rate, smooth);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let drive = self.drive.gain(&timing, f64::from(drive) * 10.0) * 0.5;
            let trim = self.trim.gain(&timing, f64::from(trim)) * 0.5;
            let output = std::array::from_fn(|i| {
                let x = input[i] * drive;
                self.compensation[i].apply(x, spiral(x)) * trim
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
