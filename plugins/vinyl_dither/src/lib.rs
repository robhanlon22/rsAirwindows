//! VinylDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    dither::{self, Dither, Dithered},
    noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Vinyl>, _>(metadata::METADATA);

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
struct Channel {
    taps: [f64; 16],
    shaper: dither::Vinyl,
}

impl Channel {
    fn process(&mut self, x: f64, seed: &mut u32) -> f64 {
        self.shaper.shape(x, &mut self.taps, seed)
    }
}
#[derive(Default)]
struct Vinyl([Channel; 2]);
impl Dither for Vinyl {
    fn add(&mut self, [l, r]: [f64; 2], noise: &mut noise::Stereo) -> [f64; 2] {
        let frame = [
            self.0[0].process(l, &mut noise.left),
            self.0[1].process(r, &mut noise.right),
        ];
        noise.advance();
        frame
    }
}
