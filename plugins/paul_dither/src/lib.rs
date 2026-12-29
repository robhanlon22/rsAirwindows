//! PaulDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    dither::{Dither, Dithered, DrawDifference},
    noise::Stereo,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Dithered<Paul>, 2, 0b10>,
    metadata::METADATA
);

#[derive(Default)]
struct Paul(DrawDifference<1>);

impl Dither for Paul {
    #[inline]
    fn add(&mut self, samples: [f64; 2], rng: &mut Stereo) -> [f64; 2] {
        rng.advance();
        self.0.add(samples, rng)
    }
}
