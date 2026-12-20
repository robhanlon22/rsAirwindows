//! VinylDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    dither::{self, Dither, Dithered},
    noise,
};

airwindows_dsp::plugin!(stereo, Dithered<Vinyl>, metadata::METADATA);

#[derive(Default)]
struct Vinyl([dither::Vinyl; 2]);
impl Dither for Vinyl {
    fn prepare(&mut self, rate: f64) {
        for ch in &mut self.0 {
            ch.prepare(rate);
        }
    }
    fn add(&mut self, [l, r]: [f64; 2], noise: &mut noise::Stereo) -> [f64; 2] {
        let frame = [
            self.0[0].shape(l, &mut noise.left),
            self.0[1].shape(r, &mut noise.right),
        ];
        noise.advance();
        frame
    }
}
