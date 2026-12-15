//! kCathedral3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter, reverb};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kCathedral3",
    "rskctj",
    &[
        Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB"),
        Parameter::new("Regen", 0.5),
        Parameter::new("DeRez", 1.0),
        Parameter::new("Predlay", 0.0),
        Parameter::new("Wetness", 0.25),
    ],
);

type State = reverb::hall::Hall<Cathedral>;
struct Cathedral;
impl reverb::hall::Profile for Cathedral {
    const LENGTHS: [[usize; 5]; 5] = [
        [824, 982, 753, 402, 1206],
        [1235, 1396, 1330, 248, 62],
        [1407, 40, 245, 1088, 775],
        [13, 1299, 127, 1497, 386],
        [11, 971, 1403, 81, 1480],
    ];
    const INPUT_BASS: f64 = 0.00187;
    const FEEDBACK_FILTER: f64 = 0.2;
    const OUTPUT_FILTER: f64 = 0.15;
    const EXTRA_FILTER: bool = true;
    const BOOST_BASS: bool = true;
}
