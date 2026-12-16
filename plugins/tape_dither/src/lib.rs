//! TapeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    dither::{Dither, Dithered, DrawHistory},
    noise::Stereo,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Tape>, _>(metadata::METADATA);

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
struct Tape(DrawHistory<4>);

impl Dither for Tape {
    #[inline]
    fn add(&mut self, samples: [f64; 2], rng: &mut Stereo) -> [f64; 2] {
        rng.advance();
        let output = self.0.difference(samples, rng);
        // TapeDither skips the next draw on both channels after every sample.
        rng.advance();
        output
    }
}
