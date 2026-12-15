//! SpatializeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    dither::{Dither, Dithered, Phase, Spatial},
    noise,
    noise::RESOLUTIONS,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Spatialize>, _>(
    "SpatializeDither",
    "rssdtr",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);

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
