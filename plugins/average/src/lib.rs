//! Average · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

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

use airwindows_dsp::vinyl::{MovingAverage, weights};
#[derive(Debug, Default)]
struct State {
    channels: [MovingAverage<10>; 2],
    noise: noise::Stereo,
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
        let [length, wet] = params.map(f64::from);
        let taps = weights(length * 9.0 + 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let average = std::array::from_fn(|ch| {
                // Subtracting the residual retains the original rounding.
                let correction = dry[ch] - self.channels[ch].push(dry[ch], &taps);
                dry[ch] - correction
            });
            [*l, *r] = self.noise.output(math::mix(dry, average, wet), precision);
        }
    }
}
