//! WoodenChest · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math,
    reverb::four::{Resonance, Resonator},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

const PRESETS: [[usize; 16]; 17] = [
    [
        350, 10, 21, 76, 80, 72, 40, 108, 83, 7, 47, 33, 38, 65, 29, 5,
    ],
    [
        4, 134, 90, 29, 70, 71, 23, 22, 96, 135, 115, 23, 390, 59, 9, 26,
    ],
    [
        51, 131, 80, 6, 95, 414, 88, 40, 113, 19, 65, 47, 15, 131, 33, 7,
    ],
    [
        75, 44, 164, 95, 26, 123, 115, 69, 386, 57, 8, 90, 28, 32, 4, 37,
    ],
    [
        17, 269, 291, 29, 31, 37, 41, 47, 19, 28, 12, 5, 16, 33, 5, 244,
    ],
    [
        17, 19, 16, 29, 31, 37, 281, 3, 24, 53, 300, 5, 67, 49, 3, 265,
    ],
    [
        17, 19, 285, 16, 30, 37, 41, 5, 3, 53, 59, 11, 281, 9, 5, 254,
    ],
    [
        39, 30, 41, 256, 50, 15, 3, 19, 41, 64, 272, 300, 252, 27, 68, 297,
    ],
    [
        255, 235, 271, 94, 58, 21, 18, 36, 29, 251, 25, 32, 273, 19, 62, 47,
    ],
    [
        320, 39, 342, 29, 292, 306, 53, 13, 349, 354, 46, 8, 72, 78, 52, 41,
    ],
    [
        48, 323, 49, 358, 93, 39, 15, 7, 19, 341, 23, 59, 357, 353, 12, 345,
    ],
    [
        350, 343, 22, 384, 29, 42, 5, 44, 394, 400, 4, 380, 115, 30, 11, 172,
    ],
    [
        380, 15, 370, 349, 363, 61, 343, 26, 24, 35, 47, 38, 99, 101, 382, 19,
    ],
    [
        27, 339, 17, 44, 27, 332, 32, 29, 379, 356, 342, 63, 29, 111, 62, 28,
    ],
    [
        35, 34, 287, 65, 141, 368, 366, 318, 69, 356, 360, 48, 80, 64, 18, 13,
    ],
    [
        44, 41, 35, 52, 352, 53, 328, 378, 88, 15, 71, 384, 380, 27, 376, 87,
    ],
    [
        81, 34, 38, 69, 10, 35, 19, 22, 401, 372, 153, 382, 391, 352, 26, 55,
    ],
];

struct State(Resonator);
impl Default for State {
    fn default() -> Self {
        Self(Resonator::new(&PRESETS))
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[preset, reso, mix] = params;
        let rate = 1.0 / math::scale(sample_rate);
        let settings = Resonance {
            preset,
            regen: (1.0 - (1.0 - f64::from(reso)).powf(2.0)) * 0.04,
            rate,
            mix: f64::from(mix),
            gain: 0.25,
        };
        self.0.render::<true>(precision, settings, left, right);
    }
}
