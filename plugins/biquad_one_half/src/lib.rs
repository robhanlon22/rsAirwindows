//! BiquadOneHalf · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Parameter, biquad, filters};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<filters::classic::Interleaved, _>(
    "BiquadOneHalf",
    "rsbiqf",
    &[
        Parameter::new("Type", 0.0).curve(biquad::filter_type),
        Parameter::new("Freq", 0.0).curve(biquad::frequency),
        Parameter::new("Q", 0.0).curve(biquad::resonance),
        Parameter::new("Inv/Wet", 0.0).linear(-1.0, 1.0),
    ],
);
