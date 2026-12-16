//! WoodenBox · Airwindows (MIT)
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
    [17, 10, 23, 3, 8, 7, 41, 6, 3, 6, 59, 61, 4, 71, 5, 4],
    [12, 19, 89, 25, 92, 8, 41, 11, 80, 27, 6, 4, 3, 21, 7, 63],
    [35, 19, 5, 7, 15, 7, 41, 191, 177, 3, 6, 22, 23, 118, 4, 79],
    [
        17, 19, 105, 135, 31, 86, 41, 16, 3, 16, 6, 151, 147, 26, 3, 10,
    ],
    [
        134, 13, 26, 10, 34, 24, 4, 60, 88, 9, 155, 11, 3, 18, 9, 161,
    ],
    [
        17, 82, 23, 29, 133, 3, 41, 27, 10, 177, 6, 37, 14, 145, 4, 9,
    ],
    [
        31, 19, 3, 29, 196, 11, 10, 65, 21, 3, 148, 4, 26, 7, 161, 155,
    ],
    [
        17, 8, 3, 37, 3, 19, 41, 15, 7, 197, 178, 22, 26, 97, 16, 156,
    ],
    [
        17, 3, 8, 29, 39, 156, 7, 43, 101, 8, 15, 169, 67, 39, 154, 4,
    ],
    [
        18, 19, 23, 5, 176, 3, 41, 147, 7, 148, 5, 15, 10, 30, 119, 19,
    ],
    [
        173, 19, 23, 27, 8, 37, 7, 202, 8, 13, 3, 174, 67, 21, 73, 14,
    ],
    [
        17, 19, 23, 25, 19, 145, 9, 43, 47, 203, 18, 180, 226, 3, 73, 12,
    ],
    [
        17, 19, 23, 3, 3, 20, 203, 99, 207, 15, 10, 61, 20, 174, 33, 77,
    ],
    [
        17, 19, 23, 29, 3, 210, 183, 43, 13, 12, 26, 220, 67, 235, 11, 23,
    ],
    [
        17, 3, 21, 191, 31, 10, 41, 218, 15, 6, 111, 29, 129, 206, 4, 7,
    ],
    [
        17, 25, 240, 29, 4, 18, 41, 43, 29, 28, 250, 12, 261, 9, 5, 79,
    ],
    [5, 3, 23, 29, 3, 257, 199, 252, 132, 18, 11, 6, 30, 27, 7, 8],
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
            regen: (1.0 - (1.0 - f64::from(reso)).powf(2.0)) * 0.0336,
            rate,
            mix: f64::from(mix),
            gain: 0.125,
        };
        self.0.render::<false>(precision, settings, left, right);
    }
}
