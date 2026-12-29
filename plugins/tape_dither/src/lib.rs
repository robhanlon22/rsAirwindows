//! TapeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    dither::{Dither, Dithered, DrawDifference},
    noise::Stereo,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Dithered<Tape>, 2, 0b10>,
    metadata::METADATA
);

#[derive(Default)]
struct Tape(DrawDifference<4>);

impl Dither for Tape {
    #[inline]
    fn add(&mut self, samples: [f64; 2], rng: &mut Stereo) -> [f64; 2] {
        rng.advance();
        let output = self.0.add(samples, rng);
        // TapeDither skips the next draw on both channels after every sample.
        rng.advance();
        output
    }
}
