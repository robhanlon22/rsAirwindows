//! kPlateB · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor,
    plate::{Classic, ClassicTuning, Drive},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Classic<Tuning>, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

struct Tuning;

impl ClassicTuning for Tuning {
    const EARLY: [[usize; 3]; 3] = [[97, 1123, 379], [619, 1187, 757], [1151, 13, 1093]];
    const TAIL: [[usize; 5]; 5] = [
        [631, 251, 137, 673, 293],
        [163, 389, 37, 641, 661],
        [17, 719, 787, 31, 83],
        [823, 127, 653, 3, 613],
        [857, 431, 53, 607, 193],
    ];
    const DAMPING_SCALE: f64 = 0.415;
    const DAMPING_OFFSET: f64 = 0.1;
    const BAND_EDGES: [f64; 2] = [12.0, 26.0];
    const RESONANCE: [f64; 4] = [0.0015625, 0.0011425, 0.0007225, 0.0003025];
    const DRIVE: Drive = Drive::HalfLevel;
    const INPUT_SMOOTHING: usize = 2;
    const OUTPUT_SMOOTHING: usize = 3;
    const FIRST_DAMPED_STAGE: usize = 1;
    const CROSSED_LANES: usize = 3;
}
