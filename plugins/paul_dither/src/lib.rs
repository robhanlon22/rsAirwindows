//! PaulDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    dither::{Dither, Dithered, DrawHistory},
    noise::Stereo,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Dithered<Paul>, 2, 0b10>,
    metadata::METADATA
);

#[derive(Default)]
struct Paul(DrawHistory<[f64; 2], 8>);

impl Dither for Paul {
    fn prepare(&mut self, rate: f64) {
        self.0.prepare(rate);
    }
    #[inline]
    fn add(&mut self, samples: [f64; 2], rng: &mut Stereo) -> [f64; 2] {
        rng.advance();
        self.0.difference(samples, rng, 1)
    }
}
