//! SpatializeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    dither::{Dither, Dithered, Phase, Spatial},
    noise,
};

airwindows_dsp::plugin!(stereo, Dithered<Spatialize>, metadata::METADATA);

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
