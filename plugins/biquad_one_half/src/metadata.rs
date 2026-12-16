use airwindows_dsp::{Metadata, Parameter, biquad};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadOneHalf",
    "rsbiqf",
    &[
        Parameter::new("Type", 0.0).curve(biquad::filter_type),
        Parameter::new("Freq", 0.0).curve(biquad::frequency),
        Parameter::new("Q", 0.0).curve(biquad::resonance),
        Parameter::new("Inv/Wet", 0.0).linear(-1.0, 1.0),
    ],
);
