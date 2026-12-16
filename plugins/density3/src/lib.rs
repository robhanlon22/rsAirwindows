//! Density3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bass: [f64; 2],
}

// Preserve the original series and evaluation order in both directions.
fn overdrive(sample: f64, density: f64) -> f64 {
    use std::f64::consts::FRAC_PI_2;
    let mut shaped = (sample * density * FRAC_PI_2).clamp(-FRAC_PI_2, FRAC_PI_2);
    let square = shaped * shaped;
    let mut power = shaped * square;
    shaped -= power / 6.0;
    power *= square;
    shaped += power / 120.0;
    power *= square;
    shaped -= power / 5040.0;
    power *= square;
    shaped += power / 362880.0;
    power *= square;
    shaped - power / 39916800.0
}

fn inverse_saturation(sample: f64) -> f64 {
    // Above unity the original uses |sample| as the squared argument.
    // Stop at the first maximum of 1 - cos(x). The polynomial alone
    // would eventually amplify the input to the fifth power.
    use std::f64::consts::PI;
    let square = (sample * sample.clamp(-1.0, 1.0)).min(PI * PI);
    let mut power = square;
    let mut shaped = power / 2.0;
    power *= square;
    shaped -= power / 24.0;
    power *= square;
    shaped += power / 720.0;
    power *= square;
    shaped -= power / 40320.0;
    power *= square;
    shaped += power / 3628800.0;
    if sample < 0.0 { -shaped } else { shaped }
}

fn saturate(sample: f64, density: f64) -> f64 {
    let shaped = if density > 1.0 {
        overdrive(sample, density)
    } else if density < 1.0 {
        inverse_saturation(sample)
    } else {
        return sample;
    };
    if density > 2.0 {
        return shaped;
    }
    let blend = (density - 1.0).abs();
    sample * (1.0 - blend) + shaped * blend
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
