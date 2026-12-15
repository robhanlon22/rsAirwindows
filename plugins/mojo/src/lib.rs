//! Mojo · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Mojo",
    "rsmojo",
    &[Parameter::new("Input", 0.5).linear(-12.0, 12.0).unit("dB")],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

fn saturate(sample: f64) -> f64 {
    let drive = sample.abs().powf(0.25);
    if drive > 0.0 {
        (sample * drive * std::f64::consts::PI * 0.5).sin() / drive * 0.987654321
    } else {
        sample
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let gain = 10_f64.powf((f64::from(params[0]) * 24.0 - 12.0) / 20.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(|x| saturate(x * gain));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
