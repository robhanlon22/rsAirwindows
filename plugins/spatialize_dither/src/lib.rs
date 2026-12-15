//! SpatializeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    dither::{Dither, Dithered},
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
    fraction: [f64; 2],
    positive: bool,
}

fn spatialize(input: f64, fraction: &mut f64, seed: &mut u32, positive: bool) -> f64 {
    const OMEGA: f64 = 0.5671432904097838;
    let x = if input > 0.0 {
        input + 0.383
    } else if input < 0.0 {
        input - 0.383
    } else {
        input
    };
    let mut random = f64::from(*seed) / noise::UINT_MAX;
    noise::xorshift(seed);
    random += f64::from(*seed) / noise::UINT_MAX - 1.0;
    random = random * 1.618033988749895 - *fraction * OMEGA;
    *fraction = x.abs().fract();
    let twice = *fraction * 2.0;
    let weight = if twice > 1.0 { 2.0 - twice } else { twice } * OMEGA + 0.06598803584531254;
    let offset = if positive { weight } else { -weight };
    x + (random * (1.0 - weight) + offset + 0.5) * weight
}
impl Dither for Spatialize {
    fn add(&mut self, [l, r]: [f64; 2], noise: &mut noise::Stereo) -> [f64; 2] {
        let left = spatialize(l, &mut self.fraction[0], &mut noise.left, self.positive);
        let right = spatialize(r, &mut self.fraction[1], &mut noise.right, self.positive);
        self.positive = !self.positive;
        noise.advance();
        [left, right]
    }
}
