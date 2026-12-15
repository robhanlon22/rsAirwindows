//! TapeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    dither::{Dither, Dithered, DrawHistory},
    noise::{RESOLUTIONS, Stereo},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Tape>, _>(
    "TapeDither",
    "rstdth",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);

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
