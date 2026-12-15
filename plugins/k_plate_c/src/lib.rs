//! kPlateC · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    plate::{Classic, ClassicTuning, Drive},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Classic<Tuning>, _>(
    "kPlateC",
    "rskplc",
    &[
        Parameter::new("InputPad", 1.0),
        Parameter::new("Damping", 0.5).linear(0.0, 10.0),
        Parameter::new("Low Cut", 1.0).linear(0.0, 3.0),
        Parameter::new("Predelay", 0.0)
            .curve(|x| x.powi(2) * 0.5)
            .unit("sec"),
        Parameter::new("Wetness", 0.25),
    ],
);

struct Tuning;

impl ClassicTuning for Tuning {
    const EARLY: [[usize; 3]; 3] = [[31, 661, 73], [137, 811, 269], [701, 7, 449]];
    const TAIL: [[usize; 5]; 5] = [
        [547, 149, 67, 619, 241],
        [79, 359, 19, 557, 601],
        [7, 769, 809, 17, 41],
        [829, 47, 569, 3, 509],
        [857, 433, 29, 449, 137],
    ];
    const DAMPING_SCALE: f64 = 0.415;
    const DAMPING_OFFSET: f64 = 0.1;
    const BAND_EDGES: [f64; 2] = [21.0, 25.0];
    const RESONANCE: [f64; 4] = [0.0020736, 0.0019285, 0.0017834, 0.0016384];
    const DRIVE: Drive = Drive::HalfLevel;
    const INPUT_SMOOTHING: usize = 1;
    const OUTPUT_SMOOTHING: usize = 2;
    const FIRST_DAMPED_STAGE: usize = 3;
    const CROSSED_LANES: usize = 2;
}
