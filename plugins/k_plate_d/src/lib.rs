//! kPlateD · Airwindows (MIT)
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
    const EARLY: [[usize; 3]; 3] = [[103, 709, 151], [263, 1433, 593], [1361, 31, 691]];
    const TAIL: [[usize; 5]; 5] = [
        [619, 181, 101, 677, 401],
        [151, 409, 31, 641, 661],
        [11, 691, 719, 17, 61],
        [743, 89, 659, 5, 547],
        [769, 421, 47, 521, 163],
    ];
    const DAMPING_SCALE: f64 = 0.425;
    const DAMPING_OFFSET: f64 = 0.16;
    const BAND_EDGES: [f64; 2] = [20.0, 14.0];
    const RESONANCE: [f64; 4] = [0.0018769, 0.0020834, 0.0022899, 0.0024964];
    const DRIVE: Drive = Drive::Sine;
    const INPUT_SMOOTHING: usize = 1;
    const OUTPUT_SMOOTHING: usize = 2;
    const FIRST_DAMPED_STAGE: usize = 1;
    const CROSSED_LANES: usize = 5;
}
