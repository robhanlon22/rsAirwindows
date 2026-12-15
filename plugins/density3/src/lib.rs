//! Density3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Density3",
    "rsden3",
    &[
        Parameter::new("Density", 0.0).linear(-1.0, 4.0),
        Parameter::new("Highpas", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bass: [f64; 2],
}

fn saturate(mut sample: f64, density: f64) -> f64 {
    let mut altered: f64 = sample;
    if density > 1.0 {
        altered = (sample * density * std::f64::consts::FRAC_PI_2)
            .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
        let x: f64 = altered * altered;
        let mut temp: f64 = altered * x;
        altered -= temp / 6.0;
        temp *= x;
        altered += temp / 120.0;
        temp *= x;
        altered -= temp / 5040.0;
        temp *= x;
        altered += temp / 362880.0;
        temp *= x;
        altered -= temp / 39916800.0;
    }
    if density < 1.0 {
        altered = sample.clamp(-1.0, 1.0);
        let polarity: f64 = altered;
        let x: f64 = sample * altered;
        let mut temp: f64 = x;
        altered = temp / 2.0;
        temp *= x;
        altered -= temp / 24.0;
        temp *= x;
        altered += temp / 720.0;
        temp *= x;
        altered -= temp / 40320.0;
        temp *= x;
        altered += temp / 3628800.0;
        altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
    }
    if density > 2.0 {
        sample = altered;
    } else {
        sample = sample * (1.0 - f64::abs(density - 1.0)) + altered * f64::abs(density - 1.0);
    }
    sample
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, cutoff, trim, wet] = params.map(f64::from);
        let amount = cutoff.powf(3.0) / math::scale(rate);
        let density = drive * 5.0;
        if amount == 0.0 {
            self.bass = [0.0; 2];
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bass = &mut self.bass;
            let processed: [f64; 2] = std::array::from_fn(|i| {
                let x = console::channel::highpass(input[i], &mut bass[i], amount);
                saturate(x, density) * trim
            });
            let output = std::array::from_fn(|i| input[i] * (1.0 - wet) + processed[i] * wet);
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
