//! PurestWarm2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, biquad, noise};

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
    filter: biquad::Ultrasonic,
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
        self.filter.configure(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let filtered = self.filter.process(input);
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
