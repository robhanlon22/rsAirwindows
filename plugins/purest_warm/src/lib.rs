//! PurestWarm · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};
use metadata::MODES;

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
}

fn warm(sample: f64) -> f64 {
    (sample * 1.57079634).sin() / 1.57079634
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
        let sign = if MODES.index(params[0]) == 1 {
            -1.0
        } else {
            1.0
        };
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut output = input;
            // Each active half-wave dithers *both* channels before the next polarity test.
            for i in 0..2 {
                if output[i] * sign > 0.0 {
                    output[i] = warm(output[i] * sign) * sign;
                    output = self.noise.output(output, precision);
                }
            }
            [*l, *r] = output;
        }
    }
}
