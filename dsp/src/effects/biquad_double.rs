//! BiquadDouble · Airwindows (MIT)
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<crate::filters::classic::Cascade<2>, _>(
        "BiquadDouble",
        "rsbqdb",
        &[
            Parameter::new("Type", 1.0).curve(crate::biquad::filter_type),
            Parameter::new("Freq", 0.5).curve(crate::biquad::frequency),
            Parameter::new("Q", 0.5).curve(crate::biquad::resonance),
            Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
        ],
    );
