//! BiquadOneHalf · Airwindows (MIT)
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<crate::filters::classic::Interleaved, _>(
        "BiquadOneHalf",
        "rsbiqf",
        &[
            Parameter::new("Type", 0.0).curve(crate::biquad::filter_type),
            Parameter::new("Freq", 0.0).curve(crate::biquad::frequency),
            Parameter::new("Q", 0.0).curve(crate::biquad::resonance),
            Parameter::new("Inv/Wet", 0.0).linear(-1.0, 1.0),
        ],
    );
