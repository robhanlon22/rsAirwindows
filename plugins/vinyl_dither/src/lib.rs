//! VinylDither · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    dither::{Dither, Dithered},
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
    filters: [f64; 16],
    odd: f64,
    error: f64,
}
impl Channel {
    fn high_pass_noise(&mut self, seed: &mut u32) -> f64 {
        let mut signal = 0.0;
        for filter in &mut self.filters {
            signal += f64::from(*seed) / noise::UINT_MAX - 0.5;
            *filter = (*filter + signal) / 2.0;
            signal -= *filter;
            noise::xorshift(seed);
        }
        signal
    }
    fn shape(&mut self, x: f64, seed: &mut u32) -> f64 {
        let noisy = self.high_pass_noise(seed) + x;
        if self.odd > 0.0 {
            self.odd -= 0.97;
        }
        if self.odd < 0.0 {
            self.odd += 0.97;
        }
        self.odd -= self.odd * self.odd * self.odd * 0.475;
        self.odd += self.error;
        let shaped = noisy + self.odd * 0.475;
        self.error = shaped.floor() - x;
        shaped
    }
}
#[derive(Default)]
struct Vinyl([Channel; 2]);
impl Dither for Vinyl {
    fn add(&mut self, [l, r]: [f64; 2], noise: &mut noise::Stereo) -> [f64; 2] {
        [
            self.0[0].shape(l, &mut noise.left),
            self.0[1].shape(r, &mut noise.right),
        ]
    }
}
