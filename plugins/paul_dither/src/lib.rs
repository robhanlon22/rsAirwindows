//! PaulDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    dither::{Dither, Dithered, DrawHistory},
    noise::Stereo,
};

airwindows_dsp::plugin!(stereo, Dithered<Paul>, metadata::METADATA);

#[derive(Default)]
struct Paul(DrawHistory<1>);

impl Dither for Paul {
    #[inline]
    fn add(&mut self, samples: [f64; 2], rng: &mut Stereo) -> [f64; 2] {
        rng.advance();
        self.0.difference(samples, rng)
    }
}
