//! kPlateA · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    plate::{Classic, ClassicTuning, Drive},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Classic<Tuning>, _>(
    "kPlateA",
    "rskpla",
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
    const EARLY: [[usize; 3]; 3] = [[61, 499, 107], [127, 607, 313], [563, 47, 409]];
    const TAIL: [[usize; 5]; 5] = [
        [631, 281, 97, 709, 307],
        [149, 313, 37, 659, 701],
        [13, 733, 773, 23, 61],
        [787, 83, 691, 5, 587],
        [829, 449, 53, 503, 181],
    ];
    const DAMPING_SCALE: f64 = 0.415;
    const DAMPING_OFFSET: f64 = 0.16;
    const BAND_EDGES: [f64; 2] = [46.0, 22.0];
    const RESONANCE: [f64; 4] = [0.0061504, 0.0045802, 0.0030101, 0.00144];
    const DRIVE: Drive = Drive::Parabolic;
    const INPUT_SMOOTHING: usize = 1;
    const OUTPUT_SMOOTHING: usize = 1;
    const FIRST_DAMPED_STAGE: usize = 0;
    const CROSSED_LANES: usize = 3;
}

#[test]
fn maximum_predelay_retains_half_a_second_at_the_rate_boundary() {
    // Just below 88.2 kHz the tank still runs every frame, but its f32 rate
    // rounds up. At and above the boundary, account for interpolation too.
    let mut plate = (DESCRIPTOR.create)();
    for (rate, half_second, period) in [
        (64_000.0, 32_000, 1),
        (88_199.999, 44_100, 1),
        (88_200.0, 44_100, 2),
        (192_000.0, 96_000, 4),
    ] {
        plate.reset();
        let mut left = vec![0.0; half_second + 1024];
        left[period - 1] = 1.0;
        let mut right = left.clone();
        plate.process(rate, &[1.0, 0.5, 1.0, 1.0, 1.0], &mut left, &mut right);

        // kPlateA's shortest paths sum to 205 samples on the left and 199 on
        // the right. The first interpolation step follows the previous frame.
        let start = half_second + if period > 1 { period } else { 0 };
        for (samples, path) in [(&left, 205), (&right, 199)] {
            let first = samples.iter().position(|x| x.abs() > 1e-12);
            assert_eq!(first, Some(start + period * path), "{rate} Hz");
        }
    }
}
