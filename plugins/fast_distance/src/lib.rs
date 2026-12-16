//! FastDistance · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    distance::{Depth, Distance},
    math, noise,
};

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
    distance: Distance,
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let depth = Depth::new(params[0]);
        let step = (1.0 / math::scale(sample_rate)) as f32;
        for (l, r) in left.iter_mut().zip(right) {
            if self.distance.advance(step) {
                self.distance.push(self.noise.input(*l, *r), &depth);
            }
            [*l, *r] = self
                .noise
                .output_decorrelated(self.distance.frame(), precision);
        }
    }
}
