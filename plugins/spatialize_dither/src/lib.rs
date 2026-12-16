//! SpatializeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    dither::{Dither, Dithered, Phase, Spatial},
    noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Dithered<Spatialize>, _>(metadata::METADATA);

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
struct Spatialize {
    channels: [Spatial; 2],
    phase: Phase,
}

impl Dither for Spatialize {
    fn add(&mut self, [l, r]: [f64; 2], noise: &mut noise::Stereo) -> [f64; 2] {
        let left = self.channels[0].add(l, &mut noise.left, self.phase);
        let right = self.channels[1].add(r, &mut noise.right, self.phase);
        self.phase.advance();
        noise.advance();
        [left, right]
    }
}
