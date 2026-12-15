//! kGuitarHall · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter, reverb};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kGuitarHall",
    "rskgth",
    &[
        Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB"),
        Parameter::new("Regen", 0.5),
        Parameter::new("DeRez", 1.0),
        Parameter::new("Predlay", 0.0),
        Parameter::new("Wetness", 0.25),
    ],
);

type State = reverb::hall::Hall<GuitarHall>;
struct GuitarHall;
impl reverb::hall::Profile for GuitarHall {
    const LENGTHS: [[usize; 5]; 5] = [
        [543, 402, 793, 223, 849],
        [886, 480, 658, 389, 90],
        [745, 31, 62, 717, 874],
        [24, 846, 270, 911, 641],
        [11, 800, 840, 267, 870],
    ];
    const INPUT_BASS: f64 = 0.0019;
    const FEEDBACK_FILTER: f64 = 0.22;
    const OUTPUT_FILTER: f64 = 0.19;
    const EXTRA_FILTER: bool = false;
    const BOOST_BASS: bool = false;
}
