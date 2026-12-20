//! SpatializeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    dither::{Dither, Dithered, PhaseClock, Spatial},
    noise,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Dithered<Spatialize>, 2, 0b10>,
    metadata::METADATA
);

#[derive(Default)]
struct Spatialize {
    channels: [Spatial; 2],
    phase: PhaseClock,
    rate: f64,
}

impl Dither for Spatialize {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate;
        for ch in &mut self.channels {
            ch.prepare(rate);
        }
    }
    fn add(&mut self, [l, r]: [f64; 2], noise: &mut noise::Stereo) -> [f64; 2] {
        let (phase, _) = self.phase.tick(self.rate);
        let left = self.channels[0].add(l, &mut noise.left, phase);
        let right = self.channels[1].add(r, &mut noise.right, phase);
        noise.advance();
        [left, right]
    }
}
