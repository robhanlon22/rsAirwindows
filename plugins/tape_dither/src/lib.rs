//! TapeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    dither::{Dither, Dithered, DrawHistory},
    noise::Stereo,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Dithered<Tape>, 2, 0b10>,
    metadata::METADATA
);

#[derive(Default)]
struct Tape(DrawHistory<[f64; 2], 32>);

impl Dither for Tape {
    fn prepare(&mut self, rate: f64) {
        self.0.prepare(rate);
    }
    #[inline]
    fn add(&mut self, samples: [f64; 2], rng: &mut Stereo) -> [f64; 2] {
        rng.advance();
        let output = self.0.difference(samples, rng, 4);
        // TapeDither skips the next draw on both channels after every sample.
        rng.advance();
        output
    }
}
