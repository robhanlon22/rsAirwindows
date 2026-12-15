//! VinylDither · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    dither::{self, Dither, Dithered},
    noise,
    noise::RESOLUTIONS,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Dithered<Vinyl>, _>(
    "VinylDither",
    "rsvdth",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);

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
